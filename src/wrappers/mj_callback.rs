//! Global callbacks, the collision function table and the global string tables.
use std::ffi::{CStr, c_char};

use crate::mujoco_c::*;

use super::mj_auxiliary::MjfCollision;
use super::mj_model::MjtGeom;

/// Callback that extends a stage of the simulation pipeline.
pub type MjfGeneric = mjfGeneric;

/// Callback that filters contacts: a nonzero result discards the pair of geoms.
pub type MjfConFilt = mjfConFilt;

/// Callback that computes user sensors after a stage.
pub type MjfSensor = mjfSensor;

/// Callback that returns the current time.
pub type MjfTime = mjfTime;

/// Callback that computes a quantity of a user actuator.
pub type MjfAct = mjfAct;

/// Returns the raw pointer to a global variable of MuJoCo.
#[cfg(not(mujoco_dllimport))]
macro_rules! global {
    ($name:ident: $type:ty) => {
        (&raw mut $name).cast::<$type>()
    };
}

/// Returns the raw pointer to a global variable of MuJoCo.
///
/// The import library of a DLL exports only the address of a variable, under the `__imp_` prefix.
#[cfg(mujoco_dllimport)]
macro_rules! global {
    ($name:ident: $type:ty) => {{
        unsafe extern "C" {
            #[link_name = concat!("__imp_", stringify!($name))]
            static ADDRESS: *mut $type;
        }
        fn address() -> *mut $type {
            // SAFETY: the loader fills the import table before any code of this crate runs.
            unsafe { ADDRESS }
        }
        address()
    }};
}

/* Callbacks */

/// Generates the functions that replace the global callbacks.
macro_rules! callback_setters {
    ($($function:ident: $name:ident, $type:ty; $doc:literal;)*) => {$(
        #[doc = concat!("Sets the global callback that ", $doc, ", and returns the previous one. \
[`None`] removes the callback. Wraps [`", stringify!($name), "`].")]
        ///
        /// # Safety
        /// - No other thread may use MuJoCo during the call, because MuJoCo reads the callback
        ///   without synchronization.
        /// - The callback must accept each model and data that MuJoCo passes to it, must not
        ///   unwind, and must be callable from each thread that runs MuJoCo.
        pub unsafe fn $function(callback: $type) -> $type {
            // SAFETY: the variable lives until the process ends, and the caller excludes
            // concurrent access.
            unsafe { global!($name: $type).replace(callback) }
        }
    )*};
}

callback_setters! {
    set_callback_passive:       mjcb_passive,       MjfGeneric; "adds passive forces to `qfrc_passive`";
    set_callback_control:       mjcb_control,       MjfGeneric; "computes the controls and the applied forces";
    set_callback_contactfilter: mjcb_contactfilter, MjfConFilt; "filters contacts";
    set_callback_sensor:        mjcb_sensor,        MjfSensor;  "computes user sensors";
    set_callback_time:          mjcb_time,          MjfTime;    "supplies the time for the profiler";
    set_callback_act_dyn:       mjcb_act_dyn,       MjfAct;     "computes `act_dot` of user actuators";
    set_callback_act_gain:      mjcb_act_gain,      MjfAct;     "computes the gain of user actuators";
    set_callback_act_bias:      mjcb_act_bias,      MjfAct;     "computes the bias of user actuators";
}

/// Removes all global callbacks. Wraps [`mj_resetCallbacks`].
///
/// # Safety
/// No other thread may use MuJoCo during the call, because MuJoCo reads the callbacks without
/// synchronization.
pub unsafe fn reset_callbacks() {
    // SAFETY: the caller excludes concurrent access.
    unsafe { mj_resetCallbacks() }
}

/* Collision functions */

/// Sets the function that collides geoms of the types `first` and `second`, and returns the
/// previous one. MuJoCo reads only entries with `first <= second`, and [`None`] turns the
/// collision of the pair off. Wraps [`mjCOLLISIONFUNC`].
///
/// # Safety
/// - No other thread may use MuJoCo during the call, because MuJoCo reads the table without
///   synchronization.
/// - The function must follow the contract of the MuJoCo collision functions, must not unwind,
///   and must be callable from each thread that runs MuJoCo.
///
/// # Panics
/// Panics if either type is not a type of a model geom (`mjNGEOMTYPES` or above).
pub unsafe fn set_collision_function(first: MjtGeom, second: MjtGeom, function: MjfCollision) -> MjfCollision {
    let (first, second) = (first as usize, second as usize);
    let count = MjtGeom::mjNGEOMTYPES as usize;
    assert!(first < count && second < count, "the geom type is not a type of a model geom");
    let table = global!(mjCOLLISIONFUNC: [[MjfCollision; MjtGeom::mjNGEOMTYPES as usize]; MjtGeom::mjNGEOMTYPES as usize]);
    // SAFETY: both indices are in bounds, and the caller excludes concurrent access.
    unsafe { (&raw mut (*table)[first][second]).replace(function) }
}

/* String tables */

/// Returns the string at `pointer`, empty for null.
///
/// # Safety
/// `pointer` must be null or refer to a string literal.
unsafe fn literal(pointer: *const c_char) -> &'static str {
    if pointer.is_null() {
        return "";
    }
    // SAFETY: guaranteed by the caller; MuJoCo uses ASCII names.
    unsafe { CStr::from_ptr(pointer) }.to_str().unwrap()
}

/// Generates the functions that return the one-dimensional tables of names.
macro_rules! string_tables {
    ($($function:ident: $name:ident, $count:expr; $doc:literal;)*) => {$(
        #[doc = concat!("Returns the names of the ", $doc, ". Wraps [`", stringify!($name), "`].")]
        pub fn $function() -> [&'static str; $count as usize] {
            // SAFETY: the table is never written and holds string literals.
            unsafe { global!($name: [*const c_char; $count as usize]).read().map(|x| literal(x)) }
        }
    )*};
}

string_tables! {
    disable_names: mjDISABLESTRING, mjtDisableBit::mjNDISABLE; "disable flags, in the order of their bits";
    enable_names:  mjENABLESTRING,  mjtEnableBit::mjNENABLE;   "enable flags, in the order of their bits";
    timer_names:   mjTIMERSTRING,   mjtTimer::mjNTIMER;        "internal timers";
    label_names:   mjLABELSTRING,   mjtLabel::mjNLABEL;        "label modes of the visualizer";
    frame_names:   mjFRAMESTRING,   mjtFrame::mjNFRAME;        "frame modes of the visualizer";
    topic_names:   mjTOPICSTRING,   mjtLogTopic::mjNTOPIC;     "log topics";
}

/// Generates the functions that return the tables of flags.
macro_rules! flag_tables {
    ($($function:ident: $name:ident, $count:expr; $doc:literal;)*) => {$(
        #[doc = concat!("Returns the name, the initial value (`\"0\"` or `\"1\"`) and the keyboard \
shortcut of the ", $doc, ". Wraps [`", stringify!($name), "`].")]
        pub fn $function() -> [[&'static str; 3]; $count as usize] {
            // SAFETY: the table is never written and holds string literals.
            unsafe { global!($name: [[*const c_char; 3]; $count as usize]).read().map(|row| row.map(|x| literal(x))) }
        }
    )*};
}

flag_tables! {
    visualization_flags: mjVISSTRING, mjtVisFlag::mjNVISFLAG; "visualization flags";
    rendering_flags:     mjRNDSTRING, mjtRndFlag::mjNRNDFLAG; "rendering flags";
}

#[cfg(test)]
mod tests {
    use crate::wrappers::mj_data::MjData;
    use crate::wrappers::mj_model::MjModel;
    use super::*;

    /// Applies a constant passive force to the model of the test, which has a unique `nuserdata`.
    unsafe extern "C" fn passive(m: *const mjModel, d: *mut mjData) {
        // SAFETY: MuJoCo passes a valid model and data; other tests may run at the same time.
        unsafe {
            if (*m).nuserdata == 97 {
                *(*d).qfrc_passive = 5.0;
            }
        }
    }

    #[test]
    fn test_passive_callback() {
        let model = MjModel::from_xml_string(r#"<mujoco><size nuserdata="97"/><option gravity="0 0 0"/>
            <worldbody><body><joint type="slide"/><geom size=".1" mass="2"/></body></worldbody></mujoco>"#).unwrap();
        let mut data = MjData::new(&model);
        // SAFETY: the callback only changes this model, and a pointer-sized store does not tear.
        let previous = unsafe { set_callback_passive(Some(passive)) };
        data.forward();
        // SAFETY: as above.
        let installed = unsafe { set_callback_passive(previous) };
        assert!(previous.is_none() && installed.is_some());
        assert!((data.qacc()[0] - 2.5).abs() < 1e-12);
        data.forward();
        assert_eq!(data.qacc()[0], 0.0);
    }

    #[test]
    fn test_collision_function() {
        // The entry below the diagonal is unused, so other tests see no change.
        let (first, second) = (MjtGeom::mjGEOM_BOX, MjtGeom::mjGEOM_SPHERE);
        unsafe extern "C" fn none(_: *const mjModel, _: *mut mjData, _: *mut mjPreContact, _: i32, _: i32, _: mjtNum) -> i32 { 0 }
        // SAFETY: MuJoCo never reads this entry.
        unsafe {
            let previous = set_collision_function(first, second, Some(none));
            assert!(previous.is_none());
            assert!(set_collision_function(first, second, previous).is_some());
        }
    }

    #[test]
    #[should_panic(expected = "geom type")]
    fn test_collision_function_rejects_decor_geom() {
        // SAFETY: the call panics before it writes.
        unsafe { set_collision_function(MjtGeom::mjGEOM_ARROW, MjtGeom::mjGEOM_BOX, None) };
    }

    #[test]
    fn test_string_tables() {
        assert_eq!(disable_names()[(mjtDisableBit::mjDSBL_GRAVITY as u32).trailing_zeros() as usize], "Gravity");
        assert_eq!(label_names()[mjtLabel::mjLABEL_BODY as usize], "Body");
        assert_eq!(frame_names()[mjtFrame::mjFRAME_WORLD as usize], "World");
        assert_eq!(visualization_flags()[mjtVisFlag::mjVIS_JOINT as usize], ["Joint", "0", "J"]);
        assert_eq!(rendering_flags()[mjtRndFlag::mjRND_SHADOW as usize], ["Shadow", "1", "S"]);
        for name in enable_names().iter().chain(&timer_names()).chain(&topic_names()[1..]) {
            assert!(!name.is_empty());
        }
    }
}
