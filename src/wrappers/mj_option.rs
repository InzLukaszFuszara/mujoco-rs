//! Definition of MjOption.
use crate::mujoco_c::{mjNIMP, mjNREF, mjOption, mj_defaultOption, mj_defaultSolRefImp};
use crate::wrappers::mj_primitive::MjtNum;

/// Simulation options (timestep, integrator, flags, etc.).
pub type MjOption = mjOption;

impl Default for MjOption {
    fn default() -> Self {
        // SAFETY: mj_defaultOption fully initializes the struct before assume_init.
        unsafe {
            let mut opt = std::mem::MaybeUninit::uninit();
            mj_defaultOption(opt.as_mut_ptr());
            opt.assume_init()
        }
    }
}

/// Returns the default `solref` and `solimp` solver parameters. Wraps [`mj_defaultSolRefImp`].
pub fn default_sol_ref_imp() -> ([MjtNum; mjNREF as usize], [MjtNum; mjNIMP as usize]) {
    let (mut solref, mut solimp) = ([0.0; mjNREF as usize], [0.0; mjNIMP as usize]);
    // SAFETY: C writes mjNREF and mjNIMP elements.
    unsafe { mj_defaultSolRefImp(solref.as_mut_ptr(), solimp.as_mut_ptr()) };
    (solref, solimp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_sol_ref_imp() {
        let model = crate::wrappers::mj_model::MjModel::from_xml_string(
            "<mujoco><worldbody><geom size='.1'/></worldbody></mujoco>").unwrap();
        let (solref, solimp) = default_sol_ref_imp();
        assert_eq!((model.geom_solref()[0], model.geom_solimp()[0]), (solref, solimp));
    }
}
