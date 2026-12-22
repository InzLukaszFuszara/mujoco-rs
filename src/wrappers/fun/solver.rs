//! Safe wrappers around sparse and banded matrix conversions, Cholesky decompositions and
//! quadratic program solvers.
use crate::wrappers::mj_primitive::MjtNum;
use crate::util::checked_c_len;
use crate::error::MjQpError;
use crate::mujoco_c;

use std::ptr;

/// Returns the pointer of an optional slice after a check of its length, null for [`None`].
///
/// # Panics
/// Panics if the slice does not have `len` elements.
fn input_ptr<T>(slice: Option<&[T]>, len: usize) -> *const T {
    slice.map_or(ptr::null(), |slice| {
        assert!(slice.len() == len);
        slice.as_ptr()
    })
}

/// Mutable counterpart of [`input_ptr`].
///
/// # Panics
/// Panics if the slice does not have `len` elements.
fn output_ptr<T>(slice: Option<&mut [T]>, len: usize) -> *mut T {
    slice.map_or(ptr::null_mut(), |slice| {
        assert!(slice.len() == len);
        slice.as_mut_ptr()
    })
}

/// Shape of a symmetric band-dense matrix.
///
/// The first `ntotal - ndense` rows store `nband` elements each, left of the diagonal and
/// inclusive. The last `ndense` rows store all `ntotal` elements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MjBandShape {
    ntotal: usize,
    nband: usize,
    ndense: usize,
}

impl MjBandShape {
    /// Creates the shape of an `ntotal x ntotal` matrix.
    ///
    /// # Panics
    /// - Panics if `nband` or `ndense` is above `ntotal`.
    /// - Panics if `nband` is zero while the matrix has band rows.
    /// - Panics if `ntotal * ntotal` is above [`i32::MAX`].
    pub fn new(ntotal: usize, nband: usize, ndense: usize) -> Self {
        assert!(nband <= ntotal && ndense <= ntotal);
        assert!(nband > 0 || ndense == ntotal);
        checked_c_len::<i32, _>(ntotal.strict_mul(ntotal));
        Self { ntotal, nband, ndense }
    }

    /// Number of elements that the band-dense representation stores.
    pub fn storage_len(&self) -> usize {
        (self.ntotal - self.ndense) * self.nband + self.ndense * self.ntotal
    }

    /// Returns `(ntotal, nband, ndense)` as C integers, which `new` bounds.
    fn as_c(&self) -> (i32, i32, i32) {
        (self.ntotal as i32, self.nband as i32, self.ndense as i32)
    }
}

/// Converts the dense row-major matrix `mat` to the CSR format. Row `i` occupies
/// `rowadr[i] .. rowadr[i] + rownnz[i]` of `res` and `colind`.
/// Wraps [`mju_dense2sparse`](mujoco_c::mju_dense2sparse).
///
/// # Panics
/// - Panics if `rownnz` and `rowadr` have different lengths, or `res` and `colind` do.
/// - Panics if `mat` does not have `rownnz.len() * nc` elements.
/// - Panics if `res` is too small for the non-zero elements.
/// - Panics if a length is above [`i32::MAX`].
pub fn mju_dense2sparse(
    res: &mut [MjtNum], mat: &[MjtNum], nc: usize,
    rownnz: &mut [i32], rowadr: &mut [i32], colind: &mut [i32]
) {
    let nr = rownnz.len();
    assert!(rowadr.len() == nr);
    assert!(colind.len() == res.len());
    assert!(mat.len() == nr.strict_mul(nc));
    checked_c_len::<i32, _>(mat.len());
    // SAFETY: the lengths are checked above, and C stops when res and colind are full.
    let too_small = unsafe { mujoco_c::mju_dense2sparse(
        res.as_mut_ptr(), mat.as_ptr(), checked_c_len(nr), checked_c_len(nc),
        rownnz.as_mut_ptr(), rowadr.as_mut_ptr(), colind.as_mut_ptr(), checked_c_len(res.len())
    ) };
    assert!(too_small == 0, "res is too small for the non-zero elements");
}

/// Converts the CSR matrix `mat` to the dense row-major matrix `res`.
/// Wraps [`mju_sparse2dense`](mujoco_c::mju_sparse2dense).
///
/// # Panics
/// - Panics if `rownnz` and `rowadr` have different lengths, or `mat` and `colind` do.
/// - Panics if `res` does not have `rownnz.len() * nc` elements.
/// - Panics if `res` has more than [`i32::MAX`] elements.
///
/// # Safety
/// For every row `i`, `rowadr[i]` and `rownnz[i]` must not be negative, their sum must be at most
/// `mat.len()`, and every column index of the row must lie in `0..nc`.
pub unsafe fn mju_sparse2dense(
    res: &mut [MjtNum], mat: &[MjtNum], nc: usize, rownnz: &[i32], rowadr: &[i32], colind: &[i32]
) {
    let nr = rownnz.len();
    assert!(rowadr.len() == nr);
    assert!(colind.len() == mat.len());
    assert!(res.len() == nr.strict_mul(nc));
    checked_c_len::<i32, _>(res.len());
    // SAFETY: the lengths are checked above, and the caller upholds the sparse structure.
    unsafe { mujoco_c::mju_sparse2dense(
        res.as_mut_ptr(), mat.as_ptr(), checked_c_len(nr), checked_c_len(nc),
        rownnz.as_ptr(), rowadr.as_ptr(), colind.as_ptr()
    ) }
}

/// Computes the Cholesky factor `L` of the `n x n` matrix `mat = L * L'` in place and returns its
/// rank. A diagonal element below `mindiag` counts as rank-deficient.
/// Wraps [`mju_cholFactor`](mujoco_c::mju_cholFactor).
///
/// # Panics
/// Panics if `mat` does not have `n * n` elements, or has more than [`i32::MAX`] elements.
pub fn mju_chol_factor(mat: &mut [MjtNum], n: usize, mindiag: MjtNum) -> usize {
    assert!(mat.len() == n.strict_mul(n));
    checked_c_len::<i32, _>(mat.len());
    // SAFETY: mat holds n * n elements.
    unsafe { mujoco_c::mju_cholFactor(mat.as_mut_ptr(), checked_c_len(n), mindiag) as usize }
}

/// Solves `(mat * mat') * res = vec`, where `mat` is a Cholesky factor.
/// Wraps [`mju_cholSolve`](mujoco_c::mju_cholSolve).
///
/// # Panics
/// - Panics if `res` and `vec` have different lengths.
/// - Panics if `mat` does not have `vec.len()` squared elements, or has more than [`i32::MAX`]
///   elements.
pub fn mju_chol_solve(res: &mut [MjtNum], mat: &[MjtNum], vec: &[MjtNum]) {
    let n = vec.len();
    assert!(res.len() == n);
    assert!(mat.len() == n.strict_mul(n));
    checked_c_len::<i32, _>(mat.len());
    // SAFETY: the lengths are checked above.
    unsafe { mujoco_c::mju_cholSolve(res.as_mut_ptr(), mat.as_ptr(), vec.as_ptr(), checked_c_len(n)) }
}

/// Updates the Cholesky factor `mat` to the factor of `L * L' + x * x'`, or of `L * L' - x * x'`
/// when `plus` is `false`. Returns the rank and overwrites `x`.
/// Wraps [`mju_cholUpdate`](mujoco_c::mju_cholUpdate).
///
/// # Panics
/// Panics if `mat` does not have `x.len()` squared elements, or has more than [`i32::MAX`]
/// elements.
pub fn mju_chol_update(mat: &mut [MjtNum], x: &mut [MjtNum], plus: bool) -> usize {
    let n = x.len();
    assert!(mat.len() == n.strict_mul(n));
    checked_c_len::<i32, _>(mat.len());
    // SAFETY: the lengths are checked above.
    unsafe {
        mujoco_c::mju_cholUpdate(mat.as_mut_ptr(), x.as_mut_ptr(), checked_c_len(n), i32::from(plus)) as usize
    }
}

/// Computes the Cholesky factor of a band-dense matrix in place, after `diagadd + diagmul * mat_ii`
/// is added to each diagonal element. Returns the smallest diagonal element of the factor, or 0
/// when the matrix is rank-deficient.
/// Wraps [`mju_cholFactorBand`](mujoco_c::mju_cholFactorBand).
///
/// # Panics
/// Panics if `mat` does not have [`MjBandShape::storage_len`] elements.
pub fn mju_chol_factor_band(mat: &mut [MjtNum], shape: MjBandShape, diagadd: MjtNum, diagmul: MjtNum) -> MjtNum {
    assert!(mat.len() == shape.storage_len());
    let (ntotal, nband, ndense) = shape.as_c();
    // SAFETY: mat holds the elements of the shape.
    unsafe { mujoco_c::mju_cholFactorBand(mat.as_mut_ptr(), ntotal, nband, ndense, diagadd, diagmul) }
}

/// Solves `(mat * mat') * res = vec`, where `mat` is a band-dense Cholesky factor.
/// Wraps [`mju_cholSolveBand`](mujoco_c::mju_cholSolveBand).
///
/// # Panics
/// Panics if `mat` does not have [`MjBandShape::storage_len`] elements, or if `res` or `vec` does
/// not have `ntotal` elements.
pub fn mju_chol_solve_band(res: &mut [MjtNum], mat: &[MjtNum], vec: &[MjtNum], shape: MjBandShape) {
    assert!(mat.len() == shape.storage_len());
    assert!(res.len() == shape.ntotal && vec.len() == shape.ntotal);
    let (ntotal, nband, ndense) = shape.as_c();
    // SAFETY: the lengths are checked above.
    unsafe { mujoco_c::mju_cholSolveBand(res.as_mut_ptr(), mat.as_ptr(), vec.as_ptr(), ntotal, nband, ndense) }
}

/// Converts a band-dense matrix to a dense row-major matrix. The upper triangle is filled when
/// `symmetric` is `true`. Wraps [`mju_band2Dense`](mujoco_c::mju_band2Dense).
///
/// # Panics
/// Panics if `mat` does not have [`MjBandShape::storage_len`] elements, or if `res` does not have
/// `ntotal * ntotal` elements.
pub fn mju_band_2_dense(res: &mut [MjtNum], mat: &[MjtNum], shape: MjBandShape, symmetric: bool) {
    assert!(mat.len() == shape.storage_len());
    assert!(res.len() == shape.ntotal * shape.ntotal);
    let (ntotal, nband, ndense) = shape.as_c();
    // SAFETY: the lengths are checked above.
    unsafe { mujoco_c::mju_band2Dense(res.as_mut_ptr(), mat.as_ptr(), ntotal, nband, ndense, symmetric) }
}

/// Converts a dense row-major matrix to a band-dense matrix.
/// Wraps [`mju_dense2Band`](mujoco_c::mju_dense2Band).
///
/// # Panics
/// Panics if `res` does not have [`MjBandShape::storage_len`] elements, or if `mat` does not have
/// `ntotal * ntotal` elements.
pub fn mju_dense_2_band(res: &mut [MjtNum], mat: &[MjtNum], shape: MjBandShape) {
    assert!(res.len() == shape.storage_len());
    assert!(mat.len() == shape.ntotal * shape.ntotal);
    let (ntotal, nband, ndense) = shape.as_c();
    // SAFETY: the lengths are checked above.
    unsafe { mujoco_c::mju_dense2Band(res.as_mut_ptr(), mat.as_ptr(), ntotal, nband, ndense) }
}

/// Multiplies a band-dense matrix with each `ntotal`-long row of `vec`. The upper triangle takes
/// part when `symmetric` is `true`. Wraps [`mju_bandMulMatVec`](mujoco_c::mju_bandMulMatVec).
///
/// # Panics
/// - Panics if `mat` does not have [`MjBandShape::storage_len`] elements.
/// - Panics if `res` and `vec` have different lengths, or a length that is not a multiple of
///   `ntotal`.
pub fn mju_band_mul_mat_vec(res: &mut [MjtNum], mat: &[MjtNum], vec: &[MjtNum], shape: MjBandShape, symmetric: bool) {
    assert!(mat.len() == shape.storage_len());
    assert!(res.len() == vec.len());
    assert!(vec.len().is_multiple_of(shape.ntotal));
    checked_c_len::<i32, _>(vec.len());
    let nvec = checked_c_len(vec.len().checked_div(shape.ntotal).unwrap_or(0));
    let (ntotal, nband, ndense) = shape.as_c();
    // SAFETY: the lengths are checked above.
    unsafe { mujoco_c::mju_bandMulMatVec(
        res.as_mut_ptr(), mat.as_ptr(), vec.as_ptr(), ntotal, nband, ndense, nvec, symmetric
    ) }
}

/// Minimizes `0.5 * x' * H * x + x' * g` subject to `lower <= x <= upper`. `res` holds the initial
/// guess and receives the solution. Returns the number of free dimensions, or [`None`] when the
/// solver fails. Wraps [`mju_boxQP`](mujoco_c::mju_boxQP).
///
/// `r` receives the Cholesky factor of the free subspace, and `index` the free dimensions.
///
/// # Panics
/// - Panics if `g`, `index`, `lower` or `upper` does not have `n = res.len()` elements.
/// - Panics if `h` does not have `n * n` elements, or `r` does not have `n * (n + 7)` elements.
/// - Panics if `r` has more than [`i32::MAX`] elements.
pub fn mju_box_qp(
    res: &mut [MjtNum], r: &mut [MjtNum], index: Option<&mut [i32]>, h: &[MjtNum], g: &[MjtNum],
    lower: Option<&[MjtNum]>, upper: Option<&[MjtNum]>
) -> Option<usize> {
    let n = res.len();
    assert!(g.len() == n);
    assert!(h.len() == n.strict_mul(n));
    assert!(r.len() == n.strict_mul(n.strict_add(7)));
    checked_c_len::<i32, _>(r.len());
    // SAFETY: the lengths are checked above and in the pointer helpers.
    let rank = unsafe { mujoco_c::mju_boxQP(
        res.as_mut_ptr(), r.as_mut_ptr(), output_ptr(index, n), h.as_ptr(), g.as_ptr(),
        checked_c_len(n), input_ptr(lower, n), input_ptr(upper, n)
    ) };
    usize::try_from(rank).ok()
}

/// Quadratic program: minimize `0.5 * x' * H * x + x' * g` subject to `lower <= x <= upper` and
/// `alower <= A * x <= aupper`.
///
/// `n` is the number of variables and `m` the number of rows of `A`. An absent bound is not
/// applied.
///
/// # Example
/// ```
/// # use mujoco_rs::wrappers::fun::MjQp;
/// // Minimize (x - 2)^2 subject to x <= 1.
/// let problem = MjQp { h: &[2.0], g: &[-4.0], upper: Some(&[1.0]), ..Default::default() };
/// let mut x = [0.0];
/// problem.solve(&mut x, None, None).unwrap();
/// assert!((x[0] - 1.0).abs() < 1e-9);
/// ```
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct MjQp<'a> {
    /// Positive semidefinite matrix `H`, `n x n`. Only the lower triangle is read.
    pub h: &'a [MjtNum],
    /// Bias vector, `n` elements.
    pub g: &'a [MjtNum],
    /// Lower bounds on `x`, `n` elements.
    pub lower: Option<&'a [MjtNum]>,
    /// Upper bounds on `x`, `n` elements.
    pub upper: Option<&'a [MjtNum]>,
    /// Constraint matrix `A`, `m x n`.
    pub a: Option<&'a [MjtNum]>,
    /// Lower bounds on `A * x`, `m` elements.
    pub alower: Option<&'a [MjtNum]>,
    /// Upper bounds on `A * x`, `m` elements.
    pub aupper: Option<&'a [MjtNum]>,
    /// Multiplier thresholds of soft constraints, `n + m` elements.
    pub threshold: Option<&'a [MjtNum]>,
    /// Constraint compliances, `n + m` elements. A positive value makes the constraint soft.
    pub compliance: Option<&'a [MjtNum]>,
}

impl MjQp<'_> {
    /// Solves the program, writes the solution to `res` and returns the number of active
    /// constraints. Wraps [`mju_QP`](mujoco_c::mju_QP).
    ///
    /// `dual` receives the constraint multipliers. `active` holds the initial active set and
    /// receives the constraint states: 0 inactive, +-1 holds at the upper or lower bound, +-2
    /// yields. Both list the `n` bounds on `x` first and then the `m` rows of `A`.
    ///
    /// # Errors
    /// Returns [`MjQpError`] when the program has no solution or the solver does not converge.
    ///
    /// # Panics
    /// - Panics if a slice does not have the length that the problem requires.
    /// - Panics if `alower` or `aupper` is present without `a`, or `a` is present with `n == 0`.
    /// - Panics if an entry of `active` lies outside `-2..=2`.
    /// - Panics if the size of the solver workspace is above [`i32::MAX`].
    pub fn solve(&self, res: &mut [MjtNum], dual: Option<&mut [MjtNum]>, active: Option<&mut [i32]>)
        -> Result<usize, MjQpError>
    {
        let n = self.g.len();
        assert!(res.len() == n);
        assert!(self.h.len() == n.strict_mul(n));
        let m = self.a.map_or(0, |a| {
            assert!(n > 0 && a.len().is_multiple_of(n));
            a.len() / n
        });
        let total = n.strict_add(m);
        // The workspace size that C computes in int.
        let work = total.strict_mul((2 * n).strict_add(m + 13)).strict_add(n * n);
        checked_c_len::<i32, _>(work);
        assert!(active.as_ref().is_none_or(|active| active.iter().all(|state| (-2..=2).contains(state))));

        // SAFETY: every slice has the length that C accesses, and a null work makes C allocate it.
        let status = unsafe { mujoco_c::mju_QP(
            res.as_mut_ptr(), output_ptr(dual, total), output_ptr(active, total), ptr::null_mut(),
            self.h.as_ptr(), self.g.as_ptr(), checked_c_len(n),
            input_ptr(self.lower, n), input_ptr(self.upper, n), input_ptr(self.a, m * n),
            input_ptr(self.alower, m), input_ptr(self.aupper, m), checked_c_len(m),
            input_ptr(self.threshold, total), input_ptr(self.compliance, total)
        ) };
        match status {
            -1 => Err(MjQpError::NotPositiveSemidefinite),
            -2 => Err(MjQpError::Infeasible),
            -3 => Err(MjQpError::Unbounded),
            count => usize::try_from(count).map_err(|_| MjQpError::IterationLimit),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::wrappers::fun::utility::mju_mul_mat_vec;
    use crate::assert_relative_eq;
    use super::*;

    /// A symmetric positive definite matrix with half-bandwidth 1 and one dense row.
    const SPD: [MjtNum; 16] = [
        4.0, 1.0, 0.0, 0.5,
        1.0, 5.0, 2.0, 0.6,
        0.0, 2.0, 6.0, 0.7,
        0.5, 0.6, 0.7, 7.0,
    ];
    const VEC: [MjtNum; 4] = [1.0, -2.0, 3.0, -4.0];

    fn assert_close(got: &[MjtNum], expected: &[MjtNum]) {
        assert_eq!(got.len(), expected.len());
        for (a, b) in got.iter().zip(expected) {
            assert_relative_eq!(*a, *b, epsilon = 1e-9);
        }
    }

    #[test]
    fn test_sparse_round_trip() {
        const DENSE: [MjtNum; 6] = [0.0, 1.0, 0.0, 2.0, 0.0, 3.0];
        let (mut res, mut colind) = ([0.0; 3], [0; 3]);
        let (mut rownnz, mut rowadr) = ([0; 2], [0; 2]);
        mju_dense2sparse(&mut res, &DENSE, 3, &mut rownnz, &mut rowadr, &mut colind);
        assert_eq!((res, rownnz, rowadr, colind), ([1.0, 2.0, 3.0], [1, 2], [0, 1], [1, 0, 2]));

        let mut dense = [9.0; 6];
        // SAFETY: the structure comes from mju_dense2sparse.
        unsafe { mju_sparse2dense(&mut dense, &res, 3, &rownnz, &rowadr, &colind) };
        assert_eq!(dense, DENSE);
    }

    #[test]
    #[should_panic(expected = "too small")]
    fn test_dense2sparse_rejects_a_small_buffer() {
        mju_dense2sparse(&mut [0.0; 1], &[1.0, 2.0], 2, &mut [0], &mut [0], &mut [0; 1]);
    }

    #[test]
    fn test_cholesky_solve_and_update() {
        let (mut rhs, mut solved) = ([0.0; 4], [0.0; 4]);
        mju_mul_mat_vec(&mut rhs, &SPD, &VEC);
        let mut factor = SPD;
        assert_eq!(mju_chol_factor(&mut factor, 4, 1e-12), 4);
        mju_chol_solve(&mut solved, &factor, &rhs);
        assert_close(&solved, &VEC);

        // (A + x x') v = A v + x (x . v), here with x . v = 1.
        let mut x = [1.0, 0.0, 0.0, 0.0];
        assert_eq!(mju_chol_update(&mut factor, &mut x, true), 4);
        rhs[0] += VEC[0];
        mju_chol_solve(&mut solved, &factor, &rhs);
        assert_close(&solved, &VEC);

        assert!(mju_chol_factor(&mut [1.0, 1.0, 1.0, 1.0], 2, 1e-9) < 2);
    }

    #[test]
    fn test_band_functions_match_dense() {
        let shape = MjBandShape::new(4, 2, 1);
        let mut band = vec![0.0; shape.storage_len()];
        mju_dense_2_band(&mut band, &SPD, shape);
        let mut dense = [9.0; 16];
        mju_band_2_dense(&mut dense, &band, shape, true);
        assert_eq!(dense, SPD);

        let (mut expected, mut product) = ([0.0; 4], [0.0; 4]);
        mju_mul_mat_vec(&mut expected, &SPD, &VEC);
        mju_band_mul_mat_vec(&mut product, &band, &VEC, shape, true);
        assert_close(&product, &expected);

        assert!(mju_chol_factor_band(&mut band, shape, 0.0, 0.0) > 0.0);
        let mut solved = [0.0; 4];
        mju_chol_solve_band(&mut solved, &band, &expected, shape);
        assert_close(&solved, &VEC);
    }

    #[test]
    #[should_panic]
    fn test_band_shape_rejects_an_empty_band() {
        MjBandShape::new(4, 0, 1);
    }

    #[test]
    fn test_box_qp_clamps_one_dimension() {
        // The free optimum is (3, 1), and the first coordinate is limited to 2.
        let (mut x, mut r, mut index) = ([0.0; 2], [0.0; 18], [-1; 2]);
        let rank = mju_box_qp(
            &mut x, &mut r, Some(&mut index), &[1.0, 0.0, 0.0, 1.0], &[-3.0, -1.0],
            Some(&[-2.0; 2]), Some(&[2.0; 2])
        );
        assert_eq!((rank, index[0]), (Some(1), 1));
        assert_close(&x, &[2.0, 1.0]);
    }

    #[test]
    fn test_qp_with_an_equality_row() {
        // Minimize x^2 + y^2 subject to x + y = 2; the multiplier is -2.
        let problem = MjQp {
            h: &[2.0, 0.0, 0.0, 2.0], g: &[0.0; 2],
            a: Some(&[1.0, 1.0]), alower: Some(&[2.0]), aupper: Some(&[2.0]), ..Default::default()
        };
        let (mut x, mut dual, mut active) = ([0.0; 2], [9.0; 3], [0; 3]);
        assert_eq!(problem.solve(&mut x, Some(&mut dual), Some(&mut active)), Ok(1));
        assert_close(&x, &[1.0, 1.0]);
        assert_close(&dual, &[0.0, 0.0, -2.0]);
        assert_eq!(active[..2], [0, 0]);
        assert_eq!(active[2].abs(), 1);
    }

    #[test]
    fn test_qp_failures_are_typed() {
        let unbounded = MjQp { h: &[0.0], g: &[1.0], ..Default::default() };
        assert_eq!(unbounded.solve(&mut [0.0], None, None), Err(MjQpError::Unbounded));
        let infeasible = MjQp {
            h: &[1.0], g: &[0.0], upper: Some(&[0.0]),
            a: Some(&[1.0]), alower: Some(&[1.0]), ..Default::default()
        };
        assert_eq!(infeasible.solve(&mut [0.0], None, None), Err(MjQpError::Infeasible));
        let indefinite = MjQp { h: &[-1.0], g: &[0.0], ..Default::default() };
        assert_eq!(indefinite.solve(&mut [0.0], None, None), Err(MjQpError::NotPositiveSemidefinite));
    }

    #[test]
    #[should_panic]
    fn test_qp_rejects_row_bounds_without_a_matrix() {
        let problem = MjQp { h: &[1.0], g: &[0.0], alower: Some(&[1.0]), ..Default::default() };
        let _ = problem.solve(&mut [0.0], None, None);
    }
}
