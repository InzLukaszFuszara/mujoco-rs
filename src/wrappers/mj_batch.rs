//! Batched simulation: many simulations of one model on a thread pool.
//!
//! [`MjBatch`] holds one state row per simulation. The batch steps the rows in parallel and
//! copies the requested [`MjData`] fields out after every call.
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::sync::{Arc, Mutex};
use std::mem::ManuallyDrop;
use std::ptr::{self, NonNull};
use std::any::Any;
use std::slice;

use bytemuck::Pod;

use crate::util::{checked_c_len, string_from_c};
use crate::error::MjBatchError;
use crate::mujoco_c::*;

use super::mj_model::traits::ModelType;
use super::mj_model::{MjModel, MjtStage};
use super::mj_statistic::MjWarningStat;
use super::mj_data::{MjData, MjtState};
use super::mj_primitive::MjtNum;

/// Length of the buffer that receives the error message of the batch creation.
const ERROR_LENGTH: usize = 1000;

/// Parameters of a new [`MjBatch`].
pub type MjBatchConfig = mjBatchConfig;

impl Default for MjBatchConfig {
    /// Returns MuJoCo's default parameters. Wraps [`mjb_defaultConfig`].
    fn default() -> Self {
        let mut config = Self { nthread: 0, persistent: false };
        // SAFETY: config is a valid struct to write to.
        unsafe { mjb_defaultConfig(&mut config) };
        config
    }
}

/// What a [`MjBatchRecord`] stores after each step.
#[derive(Debug)]
enum RecordSource {
    Field(CString),
    State(u32),
}

/// A buffer that [`MjBatch::rollout`] fills with a value after each step.
///
/// The buffer has the shape (number of simulations) x (number of steps) x (size of the value).
#[derive(Debug)]
pub struct MjBatchRecord<'a> {
    source: RecordSource,
    buffer: &'a mut [u8],
    element_size: usize,
}

impl<'a> MjBatchRecord<'a> {
    /// Records the [`MjData`] field `name` into `buffer`.
    ///
    /// # Panics
    /// Panics if `name` contains a `\0` character.
    pub fn field<T: Pod>(name: &str, buffer: &'a mut [T]) -> Self {
        Self::new(RecordSource::Field(CString::new(name).unwrap()), buffer)
    }

    /// Records the state components `spec` into `buffer`. The bits of `spec` are those of
    /// [`MjtState`].
    pub fn state(spec: u32, buffer: &'a mut [MjtNum]) -> Self {
        Self::new(RecordSource::State(spec), buffer)
    }

    fn new<T: Pod>(source: RecordSource, buffer: &'a mut [T]) -> Self {
        Self { source, buffer: bytemuck::cast_slice_mut(buffer), element_size: size_of::<T>() }
    }
}

/// Many simulations of one model that run on a thread pool.
///
/// The `ids` parameter of the methods selects the simulations: [`None`] selects all of them, and a
/// slice holds sorted and unique ids. Methods that run simulations return the number of
/// simulations that failed; [`MjBatch::error`] then holds the message of each one.
pub struct MjBatch {
    ptr: NonNull<mjBatch>,
    /// View of the model that the batch owns.
    model: ManuallyDrop<MjModel>,
    /// Models set by [`MjBatch::set_models`]; empty when the simulations use the batch's model.
    models: Vec<Arc<MjModel>>,
    is_expanded: bool,
}

// SAFETY: the batch owns its simulations, its model copy and its threads. MuJoCo ties none of them
// to the thread that created the batch.
unsafe impl Send for MjBatch {}

impl MjBatch {
    /// Creates `nsim` simulations of a copy of `model` with the default configuration.
    ///
    /// # Panics
    /// Panics when [`MjBatch::try_new`] returns an error or panics.
    pub fn new(model: &MjModel, nsim: usize) -> Self {
        Self::try_new(model, nsim, &MjBatchConfig::default()).unwrap()
    }

    /// Creates `nsim` simulations of a copy of `model`.
    /// Wraps [`mjb_makeBatch`].
    ///
    /// # Errors
    /// Returns [`MjBatchError::CreationFailed`] with MuJoCo's message, e.g. when `nsim` is zero.
    ///
    /// # Panics
    /// Panics if `nsim` is larger than [`i32::MAX`].
    pub fn try_new(model: &MjModel, nsim: usize, config: &MjBatchConfig) -> Result<Self, MjBatchError> {
        let mut error: [c_char; ERROR_LENGTH] = [0; ERROR_LENGTH];
        // SAFETY: the model and the config are valid; the error length matches the buffer.
        let ptr = unsafe { mjb_makeBatch(
            model.ffi(), checked_c_len(nsim), config, error.as_mut_ptr(), ERROR_LENGTH as c_int
        ) };
        let Some(ptr) = NonNull::new(ptr) else {
            // SAFETY: the buffer started zeroed, and MuJoCo ends its message with NUL.
            return Err(MjBatchError::CreationFailed(unsafe { string_from_c(error.as_ptr()) }));
        };
        // SAFETY: the batch owns a valid model until mjb_deleteBatch; ManuallyDrop never frees it.
        let model = unsafe { MjModel::from_raw(mjb_model(ptr.as_ptr()).cast_mut()) }.unwrap();
        Ok(Self { ptr, model: ManuallyDrop::new(model), models: Vec::new(), is_expanded: false })
    }

    /* Sizes and configuration. */

    /// Returns the number of simulations. Wraps [`mjb_nsim`].
    pub fn nsim(&self) -> usize {
        // SAFETY: the batch is valid.
        unsafe { mjb_nsim(self.ptr.as_ptr()) as usize }
    }

    /// Returns the number of threads, the calling thread included. Wraps [`mjb_nthread`].
    pub fn nthread(&self) -> usize {
        // SAFETY: the batch is valid.
        unsafe { mjb_nthread(self.ptr.as_ptr()) as usize }
    }

    /// Returns the length of one state row, which holds the components of
    /// [`MjtState::mjSTATE_INTEGRATION`]. Wraps [`mjb_nstate`].
    pub fn nstate(&self) -> usize {
        // SAFETY: the batch is valid.
        unsafe { mjb_nstate(self.ptr.as_ptr()) as usize }
    }

    /// Reports whether the batch keeps one [`MjData`] per simulation instead of one per thread.
    /// Wraps [`mjb_persistent`].
    pub fn is_persistent(&self) -> bool {
        // SAFETY: the batch is valid.
        unsafe { mjb_persistent(self.ptr.as_ptr()) != 0 }
    }

    /// Returns the batch's copy of the model. Wraps [`mjb_model`].
    pub fn model(&self) -> &MjModel {
        &self.model
    }

    /* State. */

    /// Returns the states: [`MjBatch::nsim`] rows of [`MjBatch::nstate`] values.
    /// Wraps [`mjb_state`].
    pub fn state(&self) -> &[MjtNum] {
        // SAFETY: MuJoCo allocates nsim x nstate values, which live as long as the batch.
        unsafe { slice::from_raw_parts(mjb_state(self.ptr.as_ptr()), self.nsim() * self.nstate()) }
    }

    /// Mutable variant of [`MjBatch::state`].
    ///
    /// # Note
    /// The history component holds one cursor per buffer. Methods that run a simulation or copy its
    /// data panic when a cursor is not a sample index. [`MjBatch::reset`] restores valid values.
    pub fn state_mut(&mut self) -> &mut [MjtNum] {
        // SAFETY: as in `state`; the exclusive borrow prevents aliasing.
        unsafe { slice::from_raw_parts_mut(mjb_state(self.ptr.as_ptr()), self.nsim() * self.nstate()) }
    }

    /// Returns one state component of each simulation, in the order of the simulations.
    /// Wraps [`mjb_stateComponent`].
    ///
    /// # Panics
    /// Panics if `component` is not a single component of the state.
    pub fn state_component(&self, component: MjtState) -> impl ExactSizeIterator<Item = &[MjtNum]> {
        let (start, len) = self.component_range(component);
        self.state().chunks_exact(self.nstate()).map(move |row| &row[start..start + len])
    }

    /// Mutable variant of [`MjBatch::state_component`].
    ///
    /// # Panics
    /// Panics if `component` is not a single component of the state.
    pub fn state_component_mut(&mut self, component: MjtState) -> impl ExactSizeIterator<Item = &mut [MjtNum]> {
        let (start, len) = self.component_range(component);
        let nstate = self.nstate();
        self.state_mut().chunks_exact_mut(nstate).map(move |row| &mut row[start..start + len])
    }

    /// Returns the start and the length of `component` in a state row.
    fn component_range(&self, component: MjtState) -> (usize, usize) {
        let bit = component as u32;
        // MuJoCo ends the process for any other value.
        assert!(
            component != MjtState::mjNSTATE && bit.is_power_of_two(),
            "{component:?} is not a single state component"
        );
        let mut size = 0;
        // SAFETY: the component is valid; the returned address lies in the first state row.
        let address = unsafe { mjb_stateComponent(self.ptr.as_ptr(), bit as c_int, &mut size) };
        let start = (address.addr() - self.state().as_ptr().addr()) / size_of::<MjtNum>();
        (start, size as usize)
    }

    /// Returns the warning counters: [`MjBatch::nsim`] rows of `mjNWARNING` counters.
    /// Wraps [`mjb_warning`].
    pub fn warnings(&self) -> &[MjWarningStat] {
        // SAFETY: MuJoCo allocates nsim x mjNWARNING counters, which live as long as the batch.
        unsafe { slice::from_raw_parts(mjb_warning(self.ptr.as_ptr()), self.nwarning()) }
    }

    /// Mutable variant of [`MjBatch::warnings`].
    pub fn warnings_mut(&mut self) -> &mut [MjWarningStat] {
        // SAFETY: as in `warnings`; the exclusive borrow prevents aliasing.
        unsafe { slice::from_raw_parts_mut(mjb_warning(self.ptr.as_ptr()), self.nwarning()) }
    }

    fn nwarning(&self) -> usize {
        self.nsim() * mjtWarning::mjNWARNING as usize
    }

    /* Simulation. */

    /// Advances the simulations by `nstep` steps, then computes the stages up to `stage`.
    /// Returns the number of simulations that failed. Wraps [`mjb_step`].
    ///
    /// # Panics
    /// - When `ids` is not sorted and unique, or holds an id outside `[0, nsim)`.
    /// - When `nstep` is zero or larger than [`i32::MAX`].
    /// - When a history cursor in the state is not valid.
    pub fn step(&mut self, ids: Option<&[i32]>, nstep: usize, stage: MjtStage) -> usize {
        self.check_history();
        let (ids, nid) = self.raw_ids(ids);
        assert_ne!(nstep, 0, "nstep must be positive");
        // SAFETY: the ids and nstep are checked above.
        unsafe { mjb_step(self.ptr.as_ptr(), ids, nid, checked_c_len(nstep), stage as c_int) as usize }
    }

    /// Computes the stages up to `stage`, without a step. Returns the number of simulations that
    /// failed. Wraps [`mjb_forward`].
    ///
    /// # Panics
    /// - When `ids` is not sorted and unique, or holds an id outside `[0, nsim)`.
    /// - When a history cursor in the state is not valid.
    pub fn forward(&mut self, ids: Option<&[i32]>, stage: MjtStage) -> usize {
        self.check_history();
        let (ids, nid) = self.raw_ids(ids);
        // SAFETY: the ids are checked above.
        unsafe { mjb_forward(self.ptr.as_ptr(), ids, nid, stage as c_int) as usize }
    }

    /// Resets the simulations, then computes the stages up to `stage`. Returns the number of
    /// simulations that failed. Wraps [`mjb_reset`].
    ///
    /// `keyframes` holds one keyframe id per selected simulation. The id `-1` and [`None`] select
    /// the default state.
    ///
    /// # Panics
    /// - When `ids` is not sorted and unique, or holds an id outside `[0, nsim)`.
    /// - When the length of `keyframes` differs from the number of selected simulations.
    /// - When a keyframe id is outside `[-1, nkey)`.
    pub fn reset(&mut self, ids: Option<&[i32]>, keyframes: Option<&[i32]>, stage: MjtStage) -> usize {
        if let Some(keyframes) = keyframes {
            assert_eq!(keyframes.len(), self.selected(ids), "keyframes has the wrong length");
            let nkey = self.model.ffi().nkey;
            assert!(
                keyframes.iter().all(|&key| key >= -1 && i64::from(key) < nkey),
                "keyframes must be in [-1, {nkey})"
            );
        }
        let (ids, nid) = self.raw_ids(ids);
        let keyframes = keyframes.map_or(ptr::null(), <[_]>::as_ptr);
        // SAFETY: the ids and the keyframes are checked above.
        unsafe { mjb_reset(self.ptr.as_ptr(), ids, nid, keyframes, stage as c_int) as usize }
    }

    /// Advances the simulations by `nstep` steps, with controls and records for each step.
    /// Returns the number of simulations that failed. Wraps [`mjb_rollout`].
    ///
    /// `control` holds the values and their state components. The components are a subset of
    /// [`MjtState::mjSTATE_USER`]. The values have the shape (selected simulations) x `nstep` x
    /// (size of the components).
    ///
    /// # Note
    /// A field in `records` also becomes an output field (see [`MjBatch::output`]).
    ///
    /// # Errors
    /// - [`MjBatchError::UnknownField`] when a record names a field that has no batch output.
    /// - [`MjBatchError::ElementSizeMismatch`] when the element type of a record has a wrong size.
    /// - [`MjBatchError::LengthMismatch`] when the controls or a record have a wrong length.
    ///
    /// # Panics
    /// - When `ids` is not sorted and unique, or holds an id outside `[0, nsim)`.
    /// - When `nstep` is zero or larger than [`i32::MAX`].
    /// - When a state specification has an unknown bit, or the one of `control` is not a subset of
    ///   [`MjtState::mjSTATE_USER`].
    /// - When a history cursor in the state is not valid.
    pub fn rollout(
        &mut self, ids: Option<&[i32]>, nstep: usize,
        control: Option<(&[MjtNum], u32)>, records: &mut [MjBatchRecord<'_>]
    ) -> Result<usize, MjBatchError>
    {
        self.check_history();
        assert_ne!(nstep, 0, "nstep must be positive");
        let rows = self.selected(ids).strict_mul(nstep);

        let (control, control_spec) = match control {
            Some((values, spec)) => {
                assert_eq!(spec & !(MjtState::mjSTATE_USER as u32), 0, "control must be a subset of mjSTATE_USER");
                check_len("control", rows.strict_mul(self.model.state_size(spec)), values.len())?;
                (values.as_ptr(), spec as c_int)
            }
            None => (ptr::null(), 0),
        };

        let records = records.iter_mut().map(|record| {
            let (field, spec, size, element_size) = match &record.source {
                RecordSource::Field(name) => {
                    let (_, size, element_size) = self.raw_output(name)?;
                    check_element_size(name, element_size, record.element_size)?;
                    (name.as_ptr(), 0, size, element_size)
                }
                &RecordSource::State(spec) => {
                    (ptr::null(), spec as c_int, self.model.state_size(spec), size_of::<MjtNum>())
                }
            };
            check_len("record", rows.strict_mul(size), record.buffer.len() / element_size)?;
            Ok(mjBatchRecord { field, spec, buf: record.buffer.as_mut_ptr().cast() })
        }).collect::<Result<Vec<_>, _>>()?;

        let (ids, nid) = self.raw_ids(ids);
        // SAFETY: the ids, the specifications and all buffer lengths are checked above.
        Ok(unsafe { mjb_rollout(
            self.ptr.as_ptr(), ids, nid, checked_c_len(nstep), control, control_spec,
            records.as_ptr(), checked_c_len(records.len())
        ) as usize })
    }

    /// Runs `function` on each simulation, from the threads of the batch. The arguments of
    /// `function` are the model, the data and the id of the simulation. Returns the number of
    /// simulations that failed. Wraps [`mjb_apply`].
    ///
    /// The batch stores the changed state of the simulation only if `save` is `true`.
    ///
    /// # Safety
    /// `function` must not:
    /// - Cause a MuJoCo error. MuJoCo then leaves `function` without running its destructors.
    /// - Replace the [`MjData`] with another one, e.g. with [`std::mem::swap`].
    ///
    /// # Panics
    /// - When `ids` is not sorted and unique, or holds an id outside `[0, nsim)`.
    /// - When `function` panics. The panic continues after all simulations finish.
    /// - When a history cursor in the state is not valid.
    pub unsafe fn apply<F>(&mut self, ids: Option<&[i32]>, function: F, save: bool) -> usize
        where F: Fn(&MjModel, &mut MjData<&MjModel>, usize) + Sync
    {
        self.check_history();
        let (ids, nid) = self.raw_ids(ids);
        let context = ApplyContext { function, panic: Mutex::new(None) };
        // SAFETY: the ids are checked above; the context outlives the call and is shared only
        // through `Sync` parts; the caller upholds the contract of `function`.
        let failed = unsafe { mjb_apply(
            self.ptr.as_ptr(), ids, nid, Some(call_function::<F>),
            (&raw const context).cast_mut().cast(), c_int::from(save)
        ) };
        if let Some(payload) = context.panic.into_inner().unwrap() {
            resume_unwind(payload);
        }
        failed as usize
    }

    /// Returns the status of the last call of each simulation: nonzero after an error.
    /// Wraps [`mjb_status`].
    pub fn status(&self) -> &[i32] {
        // SAFETY: MuJoCo allocates nsim values, which live as long as the batch.
        unsafe { slice::from_raw_parts(mjb_status(self.ptr.as_ptr()), self.nsim()) }
    }

    /// Returns the error message of the last call of simulation `sim`, or [`None`] when it raised
    /// no error. Wraps [`mjb_error`].
    ///
    /// # Panics
    /// Panics if `sim >= nsim`.
    pub fn error(&self, sim: usize) -> Option<String> {
        self.check_sim(sim);
        // SAFETY: sim is in range; MuJoCo returns a valid string.
        let message = unsafe { string_from_c(mjb_error(self.ptr.as_ptr(), sim as c_int)) };
        (!message.is_empty()).then_some(message)
    }

    /* Fields. */

    /// Returns the [`MjData`] field `name` of each simulation: [`MjBatch::nsim`] rows.
    /// Wraps [`mjb_output`].
    ///
    /// The first call registers the field, and the values are zero. Each later call that runs a
    /// simulation updates the row of the simulation.
    ///
    /// # Errors
    /// - [`MjBatchError::UnknownField`] when no batch output has this name.
    /// - [`MjBatchError::ElementSizeMismatch`] when `T` does not have the size of the element.
    ///
    /// # Panics
    /// Panics if `name` contains a `\0` character.
    pub fn output<T: Pod>(&mut self, name: &str) -> Result<&[T], MjBatchError> {
        let name = CString::new(name).unwrap();
        let (address, size, element_size) = self.raw_output(&name)?;
        check_element_size(&name, element_size, size_of::<T>())?;
        // SAFETY: MuJoCo allocates nsim x size elements; `T` has their size and accepts any bits.
        Ok(unsafe { slice::from_raw_parts(aligned(address), self.nsim() * size) })
    }

    /// Returns the address, the row size and the element size of an output field.
    fn raw_output(&self, name: &CStr) -> Result<(*mut c_void, usize, usize), MjBatchError> {
        let (mut size, mut element_size) = (0, 0);
        // SAFETY: the batch and the name are valid.
        let address = unsafe { mjb_output(self.ptr.as_ptr(), name.as_ptr(), &mut size, &mut element_size) };
        check_field(address, name)?;
        Ok((address, size as usize, element_size as usize))
    }

    /// Gives the [`MjModel`] field `name` one value per simulation and returns the values:
    /// [`MjBatch::nsim`] rows. Wraps [`mjb_expand`].
    ///
    /// The values start as those of [`MjBatch::model`]. A later call for the same field returns the
    /// current values. After a change that affects derived constants, call [`MjBatch::set_const`].
    ///
    /// # Safety
    /// MuJoCo uses the values of index, address, count and type fields (e.g. `jnt_qposadr`) without
    /// a check. The caller must keep such values valid for the model.
    ///
    /// # Errors
    /// - [`MjBatchError::CallerModels`] when [`MjBatch::set_models`] set the models.
    /// - [`MjBatchError::UnknownField`] when no such model field exists.
    /// - [`MjBatchError::ElementSizeMismatch`] when `T` does not have the size of the element.
    ///
    /// # Panics
    /// Panics if `name` contains a `\0` character.
    pub unsafe fn expand<T: Pod>(&mut self, name: &str) -> Result<&mut [T], MjBatchError> {
        if !self.models.is_empty() {
            return Err(MjBatchError::CallerModels);
        }
        let name = CString::new(name).unwrap();
        let (mut size, mut element_size) = (0, 0);
        // SAFETY: the batch and the name are valid; the batch uses its own model.
        let address = unsafe { mjb_expand(self.ptr.as_ptr(), name.as_ptr(), &mut size, &mut element_size) };
        check_field(address, &name)?;
        self.is_expanded = true;
        check_element_size(&name, element_size as usize, size_of::<T>())?;
        // SAFETY: MuJoCo allocates nsim x size elements; `T` has their size and accepts any bits.
        Ok(unsafe { slice::from_raw_parts_mut(aligned(address), self.nsim() * size as usize) })
    }

    /// Returns the values of the [`MjModel`] field `name` of each simulation, or [`None`] when
    /// [`MjBatch::expand`] did not expand the field. Wraps [`mjb_expanded`].
    ///
    /// # Errors
    /// Returns [`MjBatchError::ElementSizeMismatch`] when `T` does not have the size of the element.
    ///
    /// # Panics
    /// Panics if `name` contains a `\0` character.
    pub fn expanded<T: Pod>(&self, name: &str) -> Result<Option<&[T]>, MjBatchError> {
        let name = CString::new(name).unwrap();
        let (mut size, mut element_size) = (0, 0);
        // SAFETY: the batch and the name are valid.
        let address = unsafe { mjb_expanded(self.ptr.as_ptr(), name.as_ptr(), &mut size, &mut element_size) };
        if address.is_null() {
            return Ok(None);
        }
        check_element_size(&name, element_size as usize, size_of::<T>())?;
        // SAFETY: MuJoCo allocates nsim x size elements; `T` has their size and accepts any bits.
        Ok(Some(unsafe { slice::from_raw_parts(aligned(address.cast_mut()), self.nsim() * size as usize) }))
    }

    /* Models and data of the simulations. */

    /// Computes the derived constants of the model of each simulation. Returns the number of
    /// simulations that failed. Wraps [`mjb_setConst`].
    ///
    /// # Errors
    /// Returns [`MjBatchError::CallerModels`] when [`MjBatch::set_models`] set the models.
    ///
    /// # Panics
    /// Panics if `ids` is not sorted and unique, or holds an id outside `[0, nsim)`.
    pub fn set_const(&mut self, ids: Option<&[i32]>) -> Result<usize, MjBatchError> {
        if !self.models.is_empty() {
            return Err(MjBatchError::CallerModels);
        }
        let (ids, nid) = self.raw_ids(ids);
        // SAFETY: the ids are checked above; the batch uses its own model.
        Ok(unsafe { mjb_setConst(self.ptr.as_ptr(), ids, nid) as usize })
    }

    /// Runs simulation `i` on `models[i]`. An empty `models` selects the batch's own model again.
    /// Wraps [`mjb_setModels`].
    ///
    /// # Errors
    /// - [`MjBatchError::ExpandedFields`] when [`MjBatch::expand`] expanded a field.
    /// - [`MjBatchError::LengthMismatch`] when `models` is neither empty nor [`MjBatch::nsim`] long.
    /// - [`MjBatchError::IncompatibleModel`] when a model is not compatible with the batch's model
    ///   (see [`MjModel::is_compatible_with_model`]).
    pub fn set_models(&mut self, models: Vec<Arc<MjModel>>) -> Result<(), MjBatchError> {
        if models.is_empty() {
            // SAFETY: a null pointer selects the batch's own model.
            unsafe { mjb_setModels(self.ptr.as_ptr(), ptr::null()) };
        } else {
            if self.is_expanded {
                return Err(MjBatchError::ExpandedFields);
            }
            check_len("models", self.nsim(), models.len())?;
            models.iter().try_for_each(|model| self.check_model(model))?;
            let pointers = models.iter().map(|model| ptr::from_ref(model.ffi())).collect::<Vec<_>>();
            // SAFETY: there are nsim compatible models, and `self.models` keeps them alive.
            unsafe { mjb_setModels(self.ptr.as_ptr(), pointers.as_ptr()) };
        }
        self.models = models;
        Ok(())
    }

    /// Copies the model of simulation `sim` to `destination`. Wraps [`mjb_getModel`].
    ///
    /// # Errors
    /// Returns [`MjBatchError::IncompatibleModel`] if `destination` is not compatible with the
    /// batch's model (see [`MjModel::is_compatible_with_model`]).
    ///
    /// # Panics
    /// Panics if `sim >= nsim`.
    pub fn copy_model_to(&self, sim: usize, destination: &mut MjModel) -> Result<(), MjBatchError> {
        self.check_sim(sim);
        self.check_model(destination)?;
        // SAFETY: sim is in range and both models have the same layout.
        unsafe { mjb_getModel(self.ptr.as_ptr(), sim as c_int, destination.ffi_mut()) };
        Ok(())
    }

    /// Copies the state of simulation `sim` to `destination`, or the whole [`MjData`] when the
    /// batch is persistent. Wraps [`mjb_getData`].
    ///
    /// # Errors
    /// Returns [`MjBatchError::IncompatibleModel`] if the model of `destination` is not compatible
    /// with the batch's model (see [`MjModel::is_compatible_with_model`]).
    ///
    /// # Panics
    /// Panics if `sim >= nsim`, or if a history cursor in the state is not valid.
    pub fn copy_data_to<M: ModelType>(&self, sim: usize, destination: &mut MjData<M>) -> Result<(), MjBatchError> {
        self.check_history();
        self.check_sim(sim);
        self.check_model(destination.model())?;
        // SAFETY: sim is in range and both data belong to models with the same layout.
        unsafe { mjb_getData(self.ptr.as_ptr(), sim as c_int, destination.ffi_mut()) };
        Ok(())
    }

    /* Checks. */

    /// Returns the number of simulations that `ids` selects.
    fn selected(&self, ids: Option<&[i32]>) -> usize {
        ids.map_or_else(|| self.nsim(), <[_]>::len)
    }

    /// Checks `ids` and converts them into the pointer and the count that MuJoCo takes.
    fn raw_ids(&self, ids: Option<&[i32]>) -> (*const c_int, c_int) {
        let nsim = self.nsim();
        let Some(ids) = ids else { return (ptr::null(), nsim as c_int) };
        // MuJoCo ends the process for any other ids.
        assert!(
            ids.is_sorted_by(|a, b| a < b)
                && ids.first().is_none_or(|&id| id >= 0)
                && ids.last().is_none_or(|&id| (id as usize) < nsim),
            "ids must be sorted, unique and in [0, {nsim})"
        );
        (ids.as_ptr(), ids.len() as c_int)
    }

    /// Checks the history cursors that [`MjBatch::state_mut`] can change. C uses them as indices.
    fn check_history(&self) {
        if self.model.ffi().nhistory == 0 {
            return;
        }
        for (sim, history) in self.state_component(MjtState::mjSTATE_HISTORY).enumerate() {
            if let Some((kind, id, nsample)) = self.model.history_cursor_fault(history) {
                panic!("the history cursor of {kind} {id} in simulation {sim} is not in [0, {nsample})");
            }
        }
    }

    fn check_sim(&self, sim: usize) {
        assert!(sim < self.nsim(), "simulation {sim} is out of range [0, {})", self.nsim());
    }

    fn check_model(&self, model: &MjModel) -> Result<(), MjBatchError> {
        if self.model.is_compatible_with_model(model) {
            return Ok(());
        }
        Err(MjBatchError::IncompatibleModel {
            batch: Arc::clone(self.model.layout()),
            other: Arc::clone(model.layout()),
        })
    }
}

impl Debug for MjBatch {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("MjBatch")
            .field("nsim", &self.nsim())
            .field("nthread", &self.nthread())
            .field("nstate", &self.nstate())
            .field("persistent", &self.is_persistent())
            .finish_non_exhaustive()
    }
}

impl Drop for MjBatch {
    fn drop(&mut self) {
        // SAFETY: the view is taken once and never frees the model, which mjb_deleteBatch owns.
        // The caller's models drop after the batch.
        unsafe {
            ManuallyDrop::take(&mut self.model).into_raw();
            mjb_deleteBatch(self.ptr.as_ptr());
        }
    }
}

/// Function of [`MjBatch::apply`] and the first panic that it raised.
struct ApplyContext<F> {
    function: F,
    panic: Mutex<Option<Box<dyn Any + Send>>>,
}

/// Calls the function of the [`ApplyContext`] at `context` on one simulation.
unsafe extern "C" fn call_function<F>(m: *const mjModel, d: *mut mjData, sim: c_int, context: *mut c_void)
    where F: Fn(&MjModel, &mut MjData<&MjModel>, usize) + Sync
{
    // SAFETY: `apply` passes a context of this type that outlives the call.
    let context = unsafe { &*context.cast::<ApplyContext<F>>() };
    // The batch keeps the ownership of the model and of the data.
    let model = ManuallyDrop::new(MjModel::from_raw(m.cast_mut()).unwrap());
    // SAFETY: MuJoCo passes data that belongs to the model and that no other thread uses.
    let mut data = ManuallyDrop::new(unsafe { MjData::from_raw_parts(d, &*model) });
    let result = catch_unwind(AssertUnwindSafe(|| (context.function)(&model, &mut data, sim as usize)));
    ManuallyDrop::into_inner(model).into_raw();
    if let Err(payload) = result {
        context.panic.lock().unwrap().get_or_insert(payload);
    }
}

/// Casts the address of a field storage.
fn aligned<T>(address: *mut c_void) -> *mut T {
    let address = address.cast::<T>();
    assert!(address.is_aligned(), "the element type needs a larger alignment than the field has");
    address
}

fn check_field(address: *mut c_void, name: &CStr) -> Result<(), MjBatchError> {
    if address.is_null() {
        return Err(MjBatchError::UnknownField(name.to_string_lossy().into_owned()));
    }
    Ok(())
}

fn check_element_size(name: &CStr, expected: usize, got: usize) -> Result<(), MjBatchError> {
    if expected != got {
        return Err(MjBatchError::ElementSizeMismatch {
            field: name.to_string_lossy().into_owned(), expected, got
        });
    }
    Ok(())
}

fn check_len(name: &'static str, expected: usize, got: usize) -> Result<(), MjBatchError> {
    if expected != got {
        return Err(MjBatchError::LengthMismatch { name, expected, got });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODEL: &str = "<mujoco><worldbody>
        <geom type='plane' size='5 5 1'/>
        <body pos='0 0 .3'><freejoint/><geom size='.1'/></body>
        <body pos='1 0 1'><joint name='hinge' axis='0 1 0'/><geom size='.05 .2' type='capsule' pos='.2 0 0'/></body>
        </worldbody>
        <actuator><motor joint='hinge'/></actuator>
        <keyframe><key qpos='0 0 5 1 0 0 0 .3'/></keyframe></mujoco>";

    const NSIM: usize = 4;

    fn batch(nthread: i32, persistent: bool) -> (MjModel, MjBatch) {
        let model = MjModel::from_xml_string(MODEL).unwrap();
        let batch = MjBatch::try_new(&model, NSIM, &MjBatchConfig { nthread, persistent }).unwrap();
        (model, batch)
    }

    #[test]
    fn test_creation() {
        let (model, batch) = batch(2, true);
        assert_eq!((batch.nsim(), batch.nthread(), batch.is_persistent()), (NSIM, 2, true));
        assert_eq!(batch.nstate(), model.state_size(MjtState::mjSTATE_INTEGRATION as u32));
        assert_eq!(batch.model().body_mass(), model.body_mass());
        assert!(matches!(
            MjBatch::try_new(&model, 0, &MjBatchConfig::default()),
            Err(MjBatchError::CreationFailed(message)) if message.contains("nsim")
        ));
    }

    /// The batch must reproduce single simulations exactly, through both the ground contact and
    /// the control.
    #[test]
    fn test_rollout_matches_single_steps() {
        const NSTEP: usize = 200;
        let (model, mut batch) = batch(2, false);
        let spec = MjtState::mjSTATE_PHYSICS as u32;
        let nphysics = model.state_size(spec);
        let control = (0..NSIM * NSTEP).map(|i| (i as MjtNum * 0.37).sin()).collect::<Vec<_>>();
        let mut states = vec![0.0; NSIM * NSTEP * nphysics];
        let mut xpos = vec![[0.0; 3]; NSIM * NSTEP * 3];

        let failed = batch.rollout(None, NSTEP, Some((&control, MjtState::mjSTATE_CTRL as u32)), &mut [
            MjBatchRecord::state(spec, &mut states),
            MjBatchRecord::field("xpos", xpos.as_flattened_mut()),
        ]).unwrap();
        assert_eq!(failed, 0);

        for sim in 0..NSIM {
            let mut data = MjData::new(&model);
            for step in 0..NSTEP {
                let row = sim * NSTEP + step;
                data.ctrl_mut()[0] = control[row];
                data.step();
                assert_eq!(*data.state(spec), states[row * nphysics..][..nphysics], "simulation {sim}, step {step}");
                assert_eq!(*data.xpos(), xpos[row * 3..][..3]);
            }
        }
    }

    #[test]
    fn test_selected_simulations() {
        let (model, mut batch) = batch(2, false);
        let timestep = model.opt().timestep;
        assert_eq!(batch.step(Some(&[1, 3]), 2, MjtStage::mjSTAGE_NONE), 0);
        assert_eq!(batch.step(Some(&[]), 2, MjtStage::mjSTAGE_NONE), 0);
        let times = batch.state_component(MjtState::mjSTATE_TIME).map(|time| time[0]).collect::<Vec<_>>();
        assert_eq!(times, [0.0, 2.0 * timestep, 0.0, 2.0 * timestep]);

        batch.reset(Some(&[0, 1]), Some(&[0, -1]), MjtStage::mjSTAGE_NONE);
        let heights = batch.state_component(MjtState::mjSTATE_QPOS).map(|qpos| qpos[2]).collect::<Vec<_>>();
        assert_eq!(heights[..3], [5.0, 0.3, 0.3]);
        assert!(heights[3] < 0.3);
    }

    #[test]
    fn test_output() {
        let (_, mut batch) = batch(1, false);
        batch.state_component_mut(MjtState::mjSTATE_QPOS).enumerate().for_each(|(i, qpos)| qpos[2] = 1.0 + i as MjtNum);
        assert_eq!(batch.output::<MjtNum>("xpos").unwrap(), [0.0; NSIM * 9]);
        batch.forward(None, MjtStage::mjSTAGE_POS);
        let heights = batch.output::<MjtNum>("xpos").unwrap().chunks(9).map(|xpos| xpos[5]).collect::<Vec<_>>();
        assert_eq!(heights, [1.0, 2.0, 3.0, 4.0]);

        assert_eq!(batch.output::<f32>("xpos"), Err(MjBatchError::ElementSizeMismatch {
            field: "xpos".into(), expected: 8, got: 4
        }));
        assert_eq!(batch.output::<MjtNum>("contact"), Err(MjBatchError::UnknownField("contact".into())));
    }

    #[test]
    fn test_expand() {
        let (mut model, mut batch) = batch(2, false);
        assert_eq!(batch.expanded::<MjtNum>("body_mass"), Ok(None));
        // SAFETY: a mass is not an index.
        unsafe { batch.expand::<MjtNum>("body_mass") }.unwrap()[3 + 1] = 9.0;
        assert_eq!(batch.expanded::<MjtNum>("body_mass").unwrap().unwrap()[3 + 1], 9.0);
        assert_eq!(batch.set_const(None), Ok(0));

        let mass = model.body_mass()[1];
        batch.copy_model_to(0, &mut model).unwrap();
        assert_eq!(model.body_mass()[1], mass);
        let subtree = model.body_subtreemass()[0];
        batch.copy_model_to(1, &mut model).unwrap();
        assert_eq!(model.body_mass()[1], 9.0);
        assert!((model.body_subtreemass()[0] - (subtree - mass + 9.0)).abs() < 1e-12);

        let model = Arc::new(model);
        assert_eq!(batch.set_models(vec![model; NSIM]), Err(MjBatchError::ExpandedFields));
    }

    #[test]
    fn test_set_models() {
        let (model, mut batch) = batch(2, false);
        let mut floating = model.clone();
        floating.opt_mut().gravity = [0.0; 3];
        let (model, floating) = (Arc::new(model), Arc::new(floating));
        let mut models = vec![model; NSIM];
        models[2] = floating;
        batch.set_models(models).unwrap();
        batch.step(None, 5, MjtStage::mjSTAGE_NONE);
        let heights = batch.state_component(MjtState::mjSTATE_QPOS).map(|qpos| qpos[2]).collect::<Vec<_>>();
        assert_eq!(heights[2], 0.3);
        assert!(heights[0] < 0.3);

        // SAFETY: the call fails before it returns values.
        assert_eq!(unsafe { batch.expand::<MjtNum>("body_mass") }.unwrap_err(), MjBatchError::CallerModels);
        assert_eq!(batch.set_const(None), Err(MjBatchError::CallerModels));
        let other = Arc::new(MjModel::from_xml_string("<mujoco/>").unwrap());
        assert!(matches!(batch.set_models(vec![other; NSIM]), Err(MjBatchError::IncompatibleModel { .. })));

        batch.set_models(Vec::new()).unwrap();
        batch.step(None, 1, MjtStage::mjSTAGE_NONE);
        assert!(batch.state_component(MjtState::mjSTATE_QPOS).nth(2).unwrap()[2] < 0.3);
    }

    #[test]
    fn test_apply() {
        let (model, mut batch) = batch(2, false);
        let lift = |model: &MjModel, data: &mut MjData<&MjModel>, sim: usize| {
            assert_eq!(model.nbody(), 3);
            data.qpos_mut()[2] = 10.0 + sim as MjtNum;
        };
        let height = |batch: &MjBatch| batch.state_component(MjtState::mjSTATE_QPOS).nth(3).unwrap()[2];
        // SAFETY: the function causes no MuJoCo error and keeps the data.
        unsafe { batch.apply(None, lift, false) };
        assert_eq!(height(&batch), 0.3);
        // SAFETY: as above.
        unsafe { batch.apply(None, lift, true) };
        assert_eq!(height(&batch), 13.0);

        let mut data = MjData::new(&model);
        batch.copy_data_to(3, &mut data).unwrap();
        assert_eq!(data.qpos()[2], 13.0);

        // SAFETY: as above.
        let result = catch_unwind(AssertUnwindSafe(|| unsafe {
            batch.apply(None, |_, _, sim| assert_ne!(sim, 2, "stop"), false)
        }));
        assert!(result.unwrap_err().downcast_ref::<String>().unwrap().contains("stop"));
        assert_eq!(batch.step(None, 1, MjtStage::mjSTAGE_NONE), 0);
    }

    /// A failed simulation must not affect the others.
    #[test]
    fn test_failed_simulation() {
        unsafe extern "C" fn fail(_: *const mjModel, d: *mut mjData, sim: c_int, _: *mut c_void) {
            // SAFETY: MuJoCo passes valid data; the function holds nothing to destroy.
            unsafe {
                (*d).time = 7.0;
                if sim == 1 {
                    mju_error(c"broken".as_ptr());
                }
            }
        }
        let (_, mut batch) = batch(2, false);
        // SAFETY: the arguments follow the contract of mjb_apply.
        let failed = unsafe { mjb_apply(batch.ptr.as_ptr(), ptr::null(), 0, Some(fail), ptr::null_mut(), 1) };
        assert_eq!(failed, 1);
        assert_eq!(batch.status().iter().map(|&status| status != 0).collect::<Vec<_>>(), [false, true, false, false]);
        assert_eq!(batch.error(0), None);
        assert!(batch.error(1).unwrap().contains("broken"));
        let times = batch.state_component(MjtState::mjSTATE_TIME).map(|time| time[0]).collect::<Vec<_>>();
        assert_eq!(times, [7.0, 0.0, 7.0, 7.0]);
        assert_eq!(batch.step(None, 1, MjtStage::mjSTAGE_NONE), 0);
        assert_eq!(batch.error(1), None);
    }

    #[test]
    fn test_warnings() {
        let (_, mut batch) = batch(1, false);
        batch.state_component_mut(MjtState::mjSTATE_QPOS).nth(2).unwrap()[2] = MjtNum::NAN;
        batch.step(None, 1, MjtStage::mjSTAGE_NONE);
        let index = 2 * mjtWarning::mjNWARNING as usize + mjtWarning::mjWARN_BADQPOS as usize;
        let numbers = batch.warnings().iter().map(|warning| warning.number).collect::<Vec<_>>();
        assert_eq!(numbers.iter().sum::<i32>(), 1);
        assert_eq!(numbers[index], 1);
    }

    #[test]
    fn test_rollout_rejects_bad_buffers() {
        let (_, mut batch) = batch(1, false);
        let mut buffer = [0.0; NSIM * 2 * 9 - 1];
        assert_eq!(
            batch.rollout(None, 2, None, &mut [MjBatchRecord::field("xpos", &mut buffer)]),
            Err(MjBatchError::LengthMismatch { name: "record", expected: NSIM * 2 * 9, got: NSIM * 2 * 9 - 1 })
        );
        assert_eq!(
            batch.rollout(None, 2, None, &mut [MjBatchRecord::field("nothing", &mut buffer)]),
            Err(MjBatchError::UnknownField("nothing".into()))
        );
        assert_eq!(
            batch.rollout(Some(&[1]), 2, Some((&buffer[..1], MjtState::mjSTATE_CTRL as u32)), &mut []),
            Err(MjBatchError::LengthMismatch { name: "control", expected: 2, got: 1 })
        );
    }

    #[test]
    #[should_panic(expected = "sorted, unique")]
    fn test_unsorted_ids() {
        batch(1, false).1.step(Some(&[2, 1]), 1, MjtStage::mjSTAGE_NONE);
    }

    #[test]
    #[should_panic(expected = "sorted, unique")]
    fn test_id_out_of_range() {
        batch(1, false).1.forward(Some(&[NSIM as i32]), MjtStage::mjSTAGE_NONE);
    }

    #[test]
    #[should_panic(expected = "keyframes must be in")]
    fn test_keyframe_out_of_range() {
        batch(1, false).1.reset(Some(&[0]), Some(&[1]), MjtStage::mjSTAGE_NONE);
    }

    #[test]
    #[should_panic(expected = "not a single state component")]
    fn test_combined_component() {
        let _ = batch(1, false).1.state_component(MjtState::mjSTATE_PHYSICS).count();
    }

    const DELAYED: &str = "<mujoco><worldbody><body><joint name='hinge' axis='0 1 0'/><geom size='.1' pos='.2 0 0'/></body>
        </worldbody><actuator><motor joint='hinge' delay='0.01' nsample='8'/></actuator></mujoco>";

    /// A reset must repair a cursor that the caller broke.
    #[test]
    fn test_history_reset() {
        let model = MjModel::from_xml_string(DELAYED).unwrap();
        let mut batch = MjBatch::new(&model, 2);
        batch.state_component_mut(MjtState::mjSTATE_HISTORY).for_each(|history| history[1] = -1.0);
        batch.reset(None, None, MjtStage::mjSTAGE_NONE);
        assert_eq!(batch.step(None, 20, MjtStage::mjSTAGE_NONE), 0);
    }

    #[test]
    #[should_panic(expected = "history cursor of actuator 0 in simulation 1")]
    fn test_invalid_history_cursor() {
        let model = MjModel::from_xml_string(DELAYED).unwrap();
        let mut batch = MjBatch::new(&model, 2);
        batch.state_component_mut(MjtState::mjSTATE_HISTORY).nth(1).unwrap()[1] = 8.0;
        batch.step(None, 1, MjtStage::mjSTAGE_NONE);
    }
}
