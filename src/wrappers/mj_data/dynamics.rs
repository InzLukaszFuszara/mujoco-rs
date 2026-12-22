//! Methods of [`MjData`] for inertia and Jacobian products, finite-difference derivatives and
//! actuator length ranges.
use crate::wrappers::mj_model::traits::{ModelTypeMut, ModelType};
use crate::util::{checked_c_len, string_from_c, ERROR_BUF_LEN};
use crate::wrappers::mj_auxiliary::MjLROpt;
use crate::wrappers::mj_primitive::MjtNum;
use crate::error::MjDataError;
use crate::mujoco_c::*;

use super::MjData;

use std::ptr;

/// Output buffers of [`MjData::transition_fd`]. A buffer that is [`None`] is not computed.
///
/// All matrices are row-major, with `ndx = 2 * nv + na`.
#[derive(Debug, Default)]
pub struct MjTransitionFdOutput<'a> {
    /// State transition matrix, `ndx x ndx`.
    pub a: Option<&'a mut [MjtNum]>,
    /// Control transition matrix, `ndx x nu`.
    pub b: Option<&'a mut [MjtNum]>,
    /// Sensor matrix with respect to the state, `nsensordata x ndx`.
    pub c: Option<&'a mut [MjtNum]>,
    /// Sensor matrix with respect to the control, `nsensordata x nu`.
    pub d: Option<&'a mut [MjtNum]>,
}

/// Output buffers of [`MjData::inverse_fd`]. A buffer that is [`None`] is not computed.
///
/// All matrices are row-major with one row per differentiated input. The names join the output
/// (`f`: `qfrc_inverse`, `s`: `sensordata`, `m`: `M`) and the input (`q`: `qpos`, `v`: `qvel`,
/// `a`: `qacc`).
#[derive(Debug, Default)]
pub struct MjInverseFdOutput<'a> {
    /// Force with respect to position, `nv x nv`.
    pub df_dq: Option<&'a mut [MjtNum]>,
    /// Force with respect to velocity, `nv x nv`.
    pub df_dv: Option<&'a mut [MjtNum]>,
    /// Force with respect to acceleration, `nv x nv`.
    pub df_da: Option<&'a mut [MjtNum]>,
    /// Sensor data with respect to position, `nv x nsensordata`.
    pub ds_dq: Option<&'a mut [MjtNum]>,
    /// Sensor data with respect to velocity, `nv x nsensordata`.
    pub ds_dv: Option<&'a mut [MjtNum]>,
    /// Sensor data with respect to acceleration, `nv x nsensordata`.
    pub ds_da: Option<&'a mut [MjtNum]>,
    /// Sparse inertia matrix with respect to position, `nv x nC`.
    pub dm_dq: Option<&'a mut [MjtNum]>,
}

/// Returns [`MjDataError::LengthMismatch`] unless `got == expected`.
fn check_len(name: &'static str, got: usize, expected: usize) -> Result<(), MjDataError> {
    if got == expected { Ok(()) } else { Err(MjDataError::LengthMismatch { name, expected, got }) }
}

/// Checks the length of an optional output buffer and returns its pointer, null for [`None`].
fn output_ptr(name: &'static str, buffer: Option<&mut [MjtNum]>, expected: usize)
    -> Result<*mut MjtNum, MjDataError>
{
    buffer.map_or(Ok(ptr::null_mut()), |slice| {
        check_len(name, slice.len(), expected).map(|()| slice.as_mut_ptr())
    })
}

/// Inertia matrix products.
impl<M: ModelType> MjData<M> {
    /// Multiplies `vec` by the inertia matrix: `res = M * vec`. Wraps [`mj_mulM`].
    /// # Errors
    /// Returns [`MjDataError::LengthMismatch`] unless both slices have `nv` elements.
    pub fn mul_m(&self, res: &mut [MjtNum], vec: &[MjtNum]) -> Result<(), MjDataError> {
        let nv = self.model.ffi().nv as usize;
        check_len("res", res.len(), nv)?;
        check_len("vec", vec.len(), nv)?;
        // SAFETY: both slices hold the nv elements that C accesses.
        unsafe { mj_mulM(self.model.ffi(), self.ffi(), res.as_mut_ptr(), vec.as_ptr()) };
        Ok(())
    }

    /// Multiplies `vec` by the square root of the inertia matrix: `res = M^(1/2) * vec`.
    /// Wraps [`mj_mulM2`].
    /// # Errors
    /// Returns [`MjDataError::LengthMismatch`] unless both slices have `nv` elements.
    pub fn mul_m2(&self, res: &mut [MjtNum], vec: &[MjtNum]) -> Result<(), MjDataError> {
        let nv = self.model.ffi().nv as usize;
        check_len("res", res.len(), nv)?;
        check_len("vec", vec.len(), nv)?;
        // SAFETY: both slices hold the nv elements that C accesses.
        unsafe { mj_mulM2(self.model.ffi(), self.ffi(), res.as_mut_ptr(), vec.as_ptr()) };
        Ok(())
    }

    /// Adds the lower triangle of the inertia matrix to the dense row-major matrix `dst`.
    /// Wraps [`mj_addM`].
    /// # Errors
    /// Returns [`MjDataError::LengthMismatch`] unless `dst` has `nv * nv` elements.
    pub fn add_m(&mut self, dst: &mut [MjtNum]) -> Result<(), MjDataError> {
        let nv = self.model.ffi().nv as usize;
        check_len("dst", dst.len(), nv * nv)?;
        // SAFETY: dst holds nv * nv elements, and the null index arrays select the dense format.
        unsafe { mj_addM(
            self.model.ffi(), self.ffi_mut(), dst.as_mut_ptr(),
            ptr::null_mut(), ptr::null_mut(), ptr::null_mut()
        ) };
        Ok(())
    }

    /// Solves `M * x = y` for each row of `y`, using the factorization of the inertia matrix.
    /// Wraps [`mj_solveM`].
    /// # Errors
    /// Returns [`MjDataError::LengthMismatch`] unless `x` and `y` have the same length, a
    /// multiple of `nv`.
    pub fn solve_m(&mut self, x: &mut [MjtNum], y: &[MjtNum]) -> Result<(), MjDataError> {
        let n = self.count_rows(x, y)?;
        // SAFETY: both slices hold the n * nv elements that C accesses.
        unsafe { mj_solveM(self.model.ffi(), self.ffi_mut(), x.as_mut_ptr(), y.as_ptr(), n) };
        Ok(())
    }

    /// Computes one half of the linear solve, `x = D^(-1/2) * L'^(-1) * y`, for each row of `y`.
    /// `sqrt_inv_d` holds the square roots of `1 / diag(D)`. Wraps [`mj_solveM2`].
    /// # Errors
    /// Returns [`MjDataError::LengthMismatch`] unless `x` and `y` have the same length, a
    /// multiple of `nv`, and `sqrt_inv_d` has `nv` elements.
    pub fn solve_m2(&mut self, x: &mut [MjtNum], y: &[MjtNum], sqrt_inv_d: &[MjtNum])
        -> Result<(), MjDataError>
    {
        let n = self.count_rows(x, y)?;
        check_len("sqrt_inv_d", sqrt_inv_d.len(), self.model.ffi().nv as usize)?;
        // SAFETY: x and y hold n * nv elements, and sqrt_inv_d holds nv elements.
        unsafe { mj_solveM2(
            self.model.ffi(), self.ffi_mut(), x.as_mut_ptr(), y.as_ptr(), sqrt_inv_d.as_ptr(), n
        ) };
        Ok(())
    }

    /// Returns the number of `nv`-long rows that `x` and `y` both hold.
    fn count_rows(&self, x: &[MjtNum], y: &[MjtNum]) -> Result<i32, MjDataError> {
        let nv = self.model.ffi().nv as usize;
        let rows = y.len().checked_div(nv).unwrap_or(0);
        check_len("y", y.len(), rows * nv)?;
        check_len("x", x.len(), y.len())?;
        Ok(checked_c_len(rows))
    }
}

/// Jacobian products and derivatives.
impl<M: ModelType> MjData<M> {
    /// Multiplies `vec` by the constraint Jacobian: `res = J * vec`. Wraps [`mj_mulJacVec`].
    /// # Errors
    /// Returns [`MjDataError::LengthMismatch`] unless `res` has `nefc` and `vec` has `nv` elements.
    /// # Safety
    /// `opt.jacobian` of the model must not have changed since the constraints were computed,
    /// because C uses it to select the storage format of the Jacobian.
    pub unsafe fn mul_jac_vec(&self, res: &mut [MjtNum], vec: &[MjtNum]) -> Result<(), MjDataError> {
        check_len("res", res.len(), self.ffi().nefc as usize)?;
        check_len("vec", vec.len(), self.model.ffi().nv as usize)?;
        // SAFETY: the lengths are checked above, and the caller upholds the storage format.
        unsafe { mj_mulJacVec(self.model.ffi(), self.ffi(), res.as_mut_ptr(), vec.as_ptr()) };
        Ok(())
    }

    /// Multiplies `vec` by the transposed constraint Jacobian: `res = J' * vec`.
    /// Wraps [`mj_mulJacTVec`].
    /// # Errors
    /// Returns [`MjDataError::LengthMismatch`] unless `res` has `nv` and `vec` has `nefc` elements.
    /// # Safety
    /// The same requirement as for [`MjData::mul_jac_vec`].
    pub unsafe fn mul_jac_t_vec(&self, res: &mut [MjtNum], vec: &[MjtNum]) -> Result<(), MjDataError> {
        check_len("res", res.len(), self.model.ffi().nv as usize)?;
        check_len("vec", vec.len(), self.ffi().nefc as usize)?;
        // SAFETY: the lengths are checked above, and the caller upholds the storage format.
        unsafe { mj_mulJacTVec(self.model.ffi(), self.ffi(), res.as_mut_ptr(), vec.as_ptr()) };
        Ok(())
    }

    /// Computes the time derivative of the `3 x nv` Jacobians of a global `point` attached to a
    /// body. Set `jacp` and `jacr` to select the translational and the rotational Jacobian; an
    /// empty [`Vec`] marks one that is not computed.
    /// # Panics
    /// Panics when `body_id >= nbody`. Use [`MjData::try_jac_dot`] for a fallible alternative.
    pub fn jac_dot(&self, jacp: bool, jacr: bool, point: &[MjtNum; 3], body_id: usize) -> (Vec<MjtNum>, Vec<MjtNum>) {
        self.try_jac_dot(jacp, jacr, point, body_id).unwrap()
    }

    /// Fallible version of [`MjData::jac_dot`]. Wraps [`mj_jacDot`].
    /// # Errors
    /// Returns [`MjDataError::IndexOutOfBounds`] when `body_id >= nbody`.
    pub fn try_jac_dot(&self, jacp: bool, jacr: bool, point: &[MjtNum; 3], body_id: usize)
        -> Result<(Vec<MjtNum>, Vec<MjtNum>), MjDataError>
    {
        self.check_body(body_id)?;
        let len = 3 * self.model.ffi().nv as usize;
        let mut translation = vec![0.0; if jacp { len } else { 0 }];
        let mut rotation = vec![0.0; if jacr { len } else { 0 }];
        // SAFETY: each pointer is null or refers to 3 * nv elements, and body_id is in bounds.
        unsafe { mj_jacDot(
            self.model.ffi(), self.ffi(),
            if jacp { translation.as_mut_ptr() } else { ptr::null_mut() },
            if jacr { rotation.as_mut_ptr() } else { ptr::null_mut() },
            point, body_id as i32
        ) };
        Ok((translation, rotation))
    }

    /// Computes the `3 x nv` translational Jacobian of a global `point` and the `3 x nv`
    /// rotational Jacobian of a global `axis`, both attached to a body.
    /// # Panics
    /// Panics when `body_id >= nbody`. Use [`MjData::try_jac_point_axis`] for a fallible
    /// alternative.
    pub fn jac_point_axis(&mut self, point: &[MjtNum; 3], axis: &[MjtNum; 3], body_id: usize) -> (Vec<MjtNum>, Vec<MjtNum>) {
        self.try_jac_point_axis(point, axis, body_id).unwrap()
    }

    /// Fallible version of [`MjData::jac_point_axis`]. Wraps [`mj_jacPointAxis`].
    /// # Errors
    /// Returns [`MjDataError::IndexOutOfBounds`] when `body_id >= nbody`.
    pub fn try_jac_point_axis(&mut self, point: &[MjtNum; 3], axis: &[MjtNum; 3], body_id: usize)
        -> Result<(Vec<MjtNum>, Vec<MjtNum>), MjDataError>
    {
        self.check_body(body_id)?;
        let len = 3 * self.model.ffi().nv as usize;
        let (mut jac_point, mut jac_axis) = (vec![0.0; len], vec![0.0; len]);
        // SAFETY: both buffers hold 3 * nv elements, and body_id is in bounds.
        unsafe { mj_jacPointAxis(
            self.model.ffi(), self.ffi_mut(), jac_point.as_mut_ptr(), jac_axis.as_mut_ptr(),
            point, axis, body_id as i32
        ) };
        Ok((jac_point, jac_axis))
    }

    /// Returns [`MjDataError::IndexOutOfBounds`] when `body_id >= nbody`.
    fn check_body(&self, body_id: usize) -> Result<(), MjDataError> {
        let upper = self.model.ffi().nbody as usize;
        if body_id < upper {
            Ok(())
        } else {
            Err(MjDataError::IndexOutOfBounds { kind: "body_id", id: body_id, upper })
        }
    }

    /// Computes finite-difference transition matrices: `dx_next = A * dx + B * du` and
    /// `dsensor = C * dx + D * du`. `eps` is the step, and `centered` selects centered instead of
    /// forward differences. Wraps [`mjd_transitionFD`].
    /// # Note
    /// MuJoCo reports an error and stops the process when the integrator is RK4.
    /// # Errors
    /// Returns [`MjDataError::LengthMismatch`] when a buffer of `output` has the wrong length.
    pub fn transition_fd(&mut self, eps: MjtNum, centered: bool, output: MjTransitionFdOutput)
        -> Result<(), MjDataError>
    {
        let ffi = self.model.ffi();
        let (nu, nsensordata) = (ffi.nu as usize, ffi.nsensordata as usize);
        let ndx = 2 * ffi.nv as usize + ffi.na as usize;
        let a = output_ptr("a", output.a, ndx * ndx)?;
        let b = output_ptr("b", output.b, ndx * nu)?;
        let c = output_ptr("c", output.c, nsensordata * ndx)?;
        let d = output_ptr("d", output.d, nsensordata * nu)?;
        // SAFETY: each pointer is null or refers to a buffer of the size that C writes.
        unsafe { mjd_transitionFD(self.model.ffi(), self.ffi_mut(), eps, centered, a, b, c, d) };
        Ok(())
    }

    /// Computes finite-difference Jacobians of the inverse dynamics. `eps` is the step, and
    /// `actuation` subtracts `qfrc_actuator` from the inverse force. Wraps [`mjd_inverseFD`].
    /// # Errors
    /// Returns [`MjDataError::LengthMismatch`] when a buffer of `output` has the wrong length.
    pub fn inverse_fd(&mut self, eps: MjtNum, actuation: bool, output: MjInverseFdOutput)
        -> Result<(), MjDataError>
    {
        let ffi = self.model.ffi();
        let nv = ffi.nv as usize;
        let (force, sensor, inertia) = (nv * nv, nv * ffi.nsensordata as usize, nv * ffi.nC as usize);
        let df_dq = output_ptr("df_dq", output.df_dq, force)?;
        let df_dv = output_ptr("df_dv", output.df_dv, force)?;
        let df_da = output_ptr("df_da", output.df_da, force)?;
        let ds_dq = output_ptr("ds_dq", output.ds_dq, sensor)?;
        let ds_dv = output_ptr("ds_dv", output.ds_dv, sensor)?;
        let ds_da = output_ptr("ds_da", output.ds_da, sensor)?;
        let dm_dq = output_ptr("dm_dq", output.dm_dq, inertia)?;
        // SAFETY: each pointer is null or refers to a buffer of the size that C writes.
        unsafe { mjd_inverseFD(
            self.model.ffi(), self.ffi_mut(), eps, actuation,
            df_dq, df_dv, df_da, ds_dq, ds_dv, ds_da, dm_dq
        ) };
        Ok(())
    }

    /// Resets `ctrl` to neutral values: zero, or the identity for a quaternion input.
    /// Wraps [`mj_resetCtrl`].
    pub fn reset_ctrl(&mut self) {
        // SAFETY: the model and the data belong together.
        unsafe { mj_resetCtrl(self.model.ffi(), self.ffi_mut()) }
    }
}

impl<M: ModelTypeMut> MjData<M> {
    /// Computes the length range of actuator `id` and writes it into the owned model. The range
    /// stays unchanged when `options.mode` excludes the type of the actuator.
    /// Wraps [`mj_setLengthRange`].
    /// # Errors
    /// - [`MjDataError::IndexOutOfBounds`] when `id >= nactuator`.
    /// - [`MjDataError::LengthRangeFailed`] when the computation does not converge.
    pub fn set_length_range(&mut self, id: usize, options: &MjLROpt) -> Result<(), MjDataError> {
        let upper = self.model.ffi().nactuator as usize;
        if id >= upper {
            return Err(MjDataError::IndexOutOfBounds { kind: "actuator_id", id, upper });
        }
        let mut error = [0; ERROR_BUF_LEN];
        // SAFETY: id is in bounds, and error holds ERROR_BUF_LEN elements.
        let ok = unsafe { mj_setLengthRange(
            self.model.ffi_mut(), self.ffi_mut(), id as i32, options,
            error.as_mut_ptr(), checked_c_len(error.len())
        ) };
        if ok == 1 {
            Ok(())
        } else {
            // SAFETY: C terminates the message with a zero inside the buffer.
            Err(MjDataError::LengthRangeFailed { id, message: unsafe { string_from_c(error.as_ptr()) } })
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;
    use super::*;

    /// A double pendulum with a motor on each joint, a contact and a velocity sensor.
    const MODEL: &str = "<mujoco><worldbody><geom type='plane' size='5 5 .1'/>
        <body pos='0 0 1'><joint name='a' axis='0 1 0'/><geom type='capsule' fromto='0 0 0 .5 0 0' size='.05'/>
            <body pos='.5 0 0'><joint name='b' axis='0 1 0'/><geom type='capsule' fromto='0 0 0 .5 0 0' size='.05'/></body>
        </body>
        <body pos='0 2 .09'><freejoint/><geom size='.1'/></body>
        </worldbody><actuator><motor joint='a'/><motor joint='b'/></actuator>
        <sensor><jointvel joint='b'/></sensor></mujoco>";

    fn model() -> MjModel {
        MjModel::from_xml_string(MODEL).unwrap()
    }

    fn assert_close(got: &[MjtNum], expected: &[MjtNum], epsilon: MjtNum) {
        assert_eq!(got.len(), expected.len());
        for (a, b) in got.iter().zip(expected) {
            assert!((a - b).abs() < epsilon, "{got:?} != {expected:?}");
        }
    }

    /// The product, the solve and the dense matrix must describe the same inertia matrix.
    #[test]
    fn test_inertia_products_agree() {
        let model = model();
        let mut data = MjData::new(&model);
        data.qpos_mut()[1] = 0.7;
        data.forward();
        let nv = model.nv() as usize;
        let mut dense = vec![0.0; nv * nv];
        data.full_m(&mut dense).unwrap();
        let vec = (0..nv).map(|i| i as MjtNum - 2.5).collect::<Vec<_>>();
        let expected = dense.chunks(nv).map(|row| row.iter().zip(&vec).map(|(a, b)| a * b).sum())
            .collect::<Vec<MjtNum>>();

        let mut product = vec![0.0; nv];
        data.mul_m(&mut product, &vec).unwrap();
        assert_close(&product, &expected, 1e-9);

        let mut solved = vec![0.0; nv];
        data.solve_m(&mut solved, &product).unwrap();
        assert_close(&solved, &vec, 1e-9);

        // |M^(1/2) v|^2 == v' M v, and |D^(-1/2) L'^(-1) y|^2 == y' M^(-1) y.
        let energy = vec.iter().zip(&product).map(|(a, b)| a * b).sum::<MjtNum>();
        let mut half = vec![0.0; nv];
        data.mul_m2(&mut half, &vec).unwrap();
        assert_close(&[half.iter().map(|x| x * x).sum()], &[energy], 1e-9);
        let sqrt_inv_d = data.q_ldiag_inv().iter().map(|x| x.sqrt()).collect::<Vec<_>>();
        data.solve_m2(&mut half, &product, &sqrt_inv_d).unwrap();
        assert_close(&[half.iter().map(|x| x * x).sum()], &[energy], 1e-9);

        let mut lower = vec![0.0; nv * nv];
        data.add_m(&mut lower).unwrap();
        assert_close(&[lower[0], lower[nv], lower[nv + 1]], &[dense[0], dense[nv], dense[nv + 1]], 1e-12);
    }

    #[test]
    fn test_wrong_lengths_are_rejected() {
        let model = model();
        let mut data = MjData::new(&model);
        let nv = model.nv() as usize;
        let mut res = vec![0.0; nv];
        assert!(data.mul_m(&mut res, &vec![0.0; nv - 1]).is_err());
        assert!(data.solve_m(&mut res, &vec![0.0; nv + 1]).is_err());
        assert!(data.solve_m(&mut res, &vec![0.0; 2 * nv]).is_err());
        assert!(data.try_jac_dot(true, true, &[0.0; 3], model.nbody() as usize).is_err());
        let output = MjTransitionFdOutput { a: Some(&mut res), ..Default::default() };
        assert!(data.transition_fd(1e-6, true, output).is_err());
    }

    /// `(J v) . w == v . (J' w)` for the constraint Jacobian of an active contact.
    #[test]
    fn test_constraint_jacobian_products_are_adjoint() {
        let model = model();
        let mut data = MjData::new(&model);
        data.forward();
        let (nv, nefc) = (model.nv() as usize, data.nefc() as usize);
        assert!(nefc > 0, "the sphere must touch the plane");
        let vec = (0..nv).map(|i| 1.0 + i as MjtNum).collect::<Vec<_>>();
        let dual = (0..nefc).map(|i| 0.5 - i as MjtNum).collect::<Vec<_>>();
        let (mut jv, mut jtw) = (vec![0.0; nefc], vec![0.0; nv]);
        // SAFETY: opt.jacobian did not change since forward().
        unsafe {
            data.mul_jac_vec(&mut jv, &vec).unwrap();
            data.mul_jac_t_vec(&mut jtw, &dual).unwrap();
        }
        let left = jv.iter().zip(&dual).map(|(a, b)| a * b).sum::<MjtNum>();
        let right = vec.iter().zip(&jtw).map(|(a, b)| a * b).sum::<MjtNum>();
        assert!(left.abs() > 1e-3);
        assert_close(&[left], &[right], 1e-9);
    }

    /// `jac_dot` must match a finite difference of `jac` along the velocity.
    #[test]
    fn test_jac_dot_matches_finite_difference() {
        const EPS: MjtNum = 1e-6;
        const TIP: [MjtNum; 3] = [0.5, 0.0, 0.0];
        let model = model();
        let mut data = MjData::new(&model);
        let tip = |data: &MjData<&MjModel>| {
            let (pos, mat) = (data.xpos()[2], data.xmat()[2]);
            [0, 1, 2].map(|i| pos[i] + (0..3).map(|j| mat[3 * i + j] * TIP[j]).sum::<MjtNum>())
        };
        data.qpos_mut()[..2].copy_from_slice(&[0.3, -0.4]);
        data.qvel_mut()[..2].copy_from_slice(&[1.0, 2.0]);
        data.forward();
        let point = tip(&data);
        let (dot, _) = data.jac_dot(true, false, &point, 2);
        let (before, _) = data.jac(true, false, &point, 2);
        assert_eq!(data.jac_point_axis(&point, &[0.0, 1.0, 0.0], 2).0, before);

        data.qpos_mut()[0] += EPS;
        data.qpos_mut()[1] += 2.0 * EPS;
        data.forward();
        let point = tip(&data);
        let (after, _) = data.jac(true, false, &point, 2);
        let finite = after.iter().zip(&before).map(|(a, b)| (a - b) / EPS).collect::<Vec<_>>();
        assert!(dot.iter().any(|x| x.abs() > 0.1));
        assert_close(&dot, &finite, 1e-4);
    }

    /// Without gravity a unit slider has `A = [[1, h], [0, 1]]`, `B = [h^2, h]`, and the inverse
    /// force depends on the acceleration through the mass alone.
    #[test]
    fn test_finite_difference_derivatives_of_a_slider() {
        const STEP: MjtNum = 0.01;
        let model = MjModel::from_xml_string("<mujoco><option gravity='0 0 0' timestep='.01'/>
            <worldbody><body><joint name='s' type='slide'/><geom size='.1' mass='2'/></body></worldbody>
            <actuator><motor joint='s' gear='2'/></actuator>
            <sensor><jointpos joint='s'/></sensor></mujoco>").unwrap();
        let mut data = MjData::new(&model);
        let (mut a, mut b, mut c, mut d) = ([0.0; 4], [0.0; 2], [0.0; 2], [9.0; 1]);
        data.transition_fd(1e-6, true, MjTransitionFdOutput {
            a: Some(&mut a), b: Some(&mut b), c: Some(&mut c), d: Some(&mut d)
        }).unwrap();
        assert_close(&a, &[1.0, STEP, 0.0, 1.0], 1e-6);
        assert_close(&b, &[STEP * STEP, STEP], 1e-6);
        assert_close(&c, &[1.0, 0.0], 1e-6);
        assert_close(&d, &[0.0], 1e-6);

        let (mut df_da, mut df_dv) = ([0.0], [9.0]);
        data.inverse_fd(1e-6, false, MjInverseFdOutput {
            df_da: Some(&mut df_da), df_dv: Some(&mut df_dv), ..Default::default()
        }).unwrap();
        assert_close(&[df_da[0], df_dv[0]], &[2.0, 0.0], 1e-6);
    }

    #[test]
    fn test_reset_ctrl_and_length_range() {
        let model = Box::new(MjModel::from_xml_string("<mujoco><worldbody>
            <body><joint name='s' type='slide' range='-1 2' limited='true'/><geom size='.1'/></body>
            </worldbody><actuator><motor joint='s' gear='3'/></actuator></mujoco>").unwrap());
        let mut data = MjData::new(model);
        data.ctrl_mut()[0] = 4.0;
        data.reset_ctrl();
        assert_eq!(data.ctrl(), [0.0]);

        // With uselimit, MuJoCo copies the limits of the joint and ignores the gear.
        let options = MjLROpt { mode: mjtLRMode::mjLRMODE_ALL as i32, uselimit: 1, ..Default::default() };
        data.set_length_range(0, &options).unwrap();
        assert_eq!(data.model().actuator_lengthrange(), [[-1.0, 2.0]]);
        assert!(matches!(data.set_length_range(1, &options), Err(MjDataError::IndexOutOfBounds { .. })));
    }
}
