//! Error types for MuJoCo-rs operations.
//!
//! - [`MjDataError`] - physics data, model-compatibility, and Jacobian operations.
//! - [`MjSceneError`] - 3-D scene and visualization operations (`MjvScene`).
//! - [`MjrContextError`] - GPU rendering-context operations (`MjrContext`).
//! - [`MjEditError`] - model-specification editing operations (`MjSpec`).
//! - [`MjModelError`] - model loading, saving, and state operations (`MjModel`).
//! - [`MjVfsError`] - virtual file system operations (`MjVfs`).
//! - [`MjPluginError`] - plugin library loading operations.
//! - [`MjrfError`] - Filament rendering operations (feature-gated).
//! - [`GlInitError`] - OpenGL / window initialization (feature-gated).
use std::path::PathBuf;
use std::sync::Arc;
use std::fmt;
use std::io;

use crate::wrappers::mj_model::{MjModelLayout, MjtObjBase};
#[cfg(feature = "filament")]
use crate::wrappers::mj_model::MjtGeom;

/// Errors that can occur in [`MjData`](crate::wrappers::MjData) physics data
/// and Jacobian operations.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MjDataError {
    /// A provided object or body index was out of the valid range.
    IndexOutOfBounds {
        /// Name of the index parameter, e.g. `"body_id"` or `"geom_id"`.
        kind: &'static str,
        /// The index value that was passed.
        id: usize,
        /// Exclusive upper bound of the valid range.
        upper: usize,
    },
    /// The provided MuJoCo object type is not supported by this operation.
    UnsupportedObjectType(MjtObjBase),
    /// MuJoCo failed to allocate the requested structure.
    AllocationFailed,
    /// A buffer passed to the operation is too small for the required data.
    BufferTooSmall {
        /// Descriptive name of the buffer (e.g. `"destination"`, `"state"`).
        name: &'static str,
        /// Actual length of the buffer that was provided.
        got: usize,
        /// Minimum length the buffer must have.
        needed: usize,
    },
    /// A slice or array parameter has the wrong length for the operation.
    LengthMismatch {
        /// Descriptive name of the parameter.
        name: &'static str,
        /// Expected length.
        expected: usize,
        /// Actual length that was provided.
        got: usize,
    },
    /// Two model-bound objects were created from models that are not compatible.
    ///
    /// This is returned by APIs that require a matching model memory layout,
    /// including data-copy operations and info-view accessors.
    IncompatibleModel {
        /// Layout of the source object's model.
        source: Arc<MjModelLayout>,
        /// Layout of the destination object's model.
        destination: Arc<MjModelLayout>,
    },
    /// The specified actuator or sensor has no associated history buffer.
    NoHistoryBuffer {
        /// `"actuator"` or `"sensor"`.
        kind: &'static str,
        /// The zero-based index of the actuator or sensor.
        id: usize,
    },
    /// A history buffer cursor in the written state is outside its valid range.
    ///
    /// [`MjData::set_state`](crate::wrappers::MjData::set_state) rejects the write and leaves
    /// the history buffer unchanged.
    InvalidHistoryCursor {
        /// `"actuator"` or `"sensor"`.
        kind: &'static str,
        /// The zero-based index of the actuator or sensor.
        id: usize,
        /// Number of samples in that history buffer; a valid cursor lies in `0..nsample`.
        nsample: usize,
    },
    /// The contact buffer is full; no more contacts can be added.
    ContactBufferFull,
    /// MuJoCo failed to compute the length range of an actuator.
    LengthRangeFailed {
        /// The zero-based index of the actuator.
        id: usize,
        /// The message that MuJoCo reports.
        message: String,
    },
    /// A filesystem path argument contains invalid UTF-8.
    InvalidUtf8Path,
    /// A file I/O operation failed.
    IoError {
        /// Path of the file.
        path: PathBuf,
        /// Kind of the I/O failure.
        kind: io::ErrorKind,
    },
}

impl fmt::Display for MjDataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IndexOutOfBounds { kind, id, upper } => {
                write!(f, "{kind} {id} is out of bounds [0, {upper})")
            }
            Self::UnsupportedObjectType(obj_type) => {
                write!(f, "object type {obj_type:?} is not supported by this operation")
            }
            Self::AllocationFailed => {
                write!(f, "MuJoCo allocation failed")
            }
            Self::BufferTooSmall { name, got, needed } => {
                write!(
                    f,
                    "{name} buffer is too small: got {got} elements, \
                     but need at least {needed}"
                )
            }
            Self::IncompatibleModel { .. } => write!(f, "incompatible model"),
            Self::LengthMismatch { name, expected, got } => {
                write!(
                    f,
                    "{name} has wrong length: expected {expected}, got {got}"
                )
            }
            Self::NoHistoryBuffer { kind, id } => {
                write!(f, "{kind} {id} has no history buffer")
            }
            Self::InvalidHistoryCursor { kind, id, nsample } => {
                write!(f, "{kind} {id} history cursor is out of bounds [0, {nsample})")
            }
            Self::ContactBufferFull => {
                write!(f, "contact buffer is full")
            }
            Self::LengthRangeFailed { id, message } => {
                write!(f, "length range of actuator {id} failed: {message}")
            }
            Self::InvalidUtf8Path => {
                write!(f, "path contains invalid UTF-8")
            }
            Self::IoError { path, kind } => {
                write!(f, "file I/O failed for {}: {kind}", path.display())
            }
        }
    }
}

impl std::error::Error for MjDataError {}


/// Failures of the quadratic program solver [`MjQp::solve`](crate::wrappers::fun::MjQp::solve).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MjQpError {
    /// The matrix `H` is not positive semidefinite.
    NotPositiveSemidefinite,
    /// No point satisfies all the constraints.
    Infeasible,
    /// The objective has no lower bound.
    Unbounded,
    /// The solver reached its iteration limit.
    IterationLimit,
}

impl fmt::Display for MjQpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotPositiveSemidefinite => "the matrix H is not positive semidefinite",
            Self::Infeasible => "the constraints are infeasible",
            Self::Unbounded => "the objective is unbounded",
            Self::IterationLimit => "the solver reached its iteration limit",
        })
    }
}

impl std::error::Error for MjQpError {}


/// Errors that can occur in 3-D scene and visualization operations
/// ([`MjvScene`](crate::wrappers::MjvScene)).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MjSceneError {
    /// No more space is available for new geoms in the scene.
    ///
    /// Increase the `max_geom` capacity passed to
    /// [`MjvScene::new`](crate::wrappers::MjvScene::new).
    SceneFull {
        /// The current maximum geom capacity of the scene.
        capacity: i32,
    },
    /// A string label exceeds the fixed-size label buffer of an [`MjvGeom`](crate::wrappers::MjvGeom).
    LabelTooLong {
        /// Length of the label in bytes.
        len: usize,
        /// Maximum number of bytes (excluding the NUL terminator) the buffer can hold.
        capacity: usize,
    },
    /// The figure's line-data buffer for a given plot is full.
    FigureBufferFull {
        /// Index of the plot whose buffer is full.
        plot_index: usize,
        /// Maximum number of data points the buffer can hold.
        capacity: usize,
    },
    /// A point index is out of range for the current data in a figure plot.
    FigureIndexOutOfBounds {
        /// Index of the plot.
        plot_index: usize,
        /// The point index that was provided.
        point_index: usize,
        /// Current number of data points in the plot.
        current_len: usize,
    },
    /// A plot index is out of the valid range `[0, mjMAXLINE)`.
    InvalidPlotIndex {
        /// The out-of-range plot index that was provided.
        plot_index: usize,
        /// Maximum number of plots (`mjMAXLINE`).
        max_plots: usize,
    },
    /// A geom label string contains non-ASCII bytes.
    ///
    /// MuJoCo's renderer treats the label buffer as ASCII; multi-byte UTF-8
    /// sequences would be rendered as garbage characters.
    NonAsciiLabel,
    /// An integer value does not correspond to any known camera type variant.
    InvalidCameraType(i32),
    /// A filesystem path argument contains invalid UTF-8.
    InvalidUtf8Path,
    /// A file I/O operation failed.
    IoError {
        /// Path of the file.
        path: PathBuf,
        /// Kind of the I/O failure.
        kind: io::ErrorKind,
    },
}

impl fmt::Display for MjSceneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SceneFull { capacity } => {
                write!(
                    f,
                    "scene geom buffer is full (capacity = {capacity}); \
                     increase max_geom when constructing MjvScene"
                )
            }
            Self::LabelTooLong { len, capacity } => {
                write!(
                    f,
                    "label of {len} bytes exceeds the fixed buffer capacity of {capacity} bytes"
                )
            }
            Self::FigureBufferFull { plot_index, capacity } => {
                write!(
                    f,
                    "figure plot {plot_index} buffer is full \
                     (capacity = {capacity} data points)"
                )
            }
            Self::FigureIndexOutOfBounds { plot_index, point_index, current_len } => {
                write!(
                    f,
                    "point index {point_index} is out of bounds for plot {plot_index} \
                     (current length = {current_len})"
                )
            }
            Self::InvalidPlotIndex { plot_index, max_plots } => {
                write!(
                    f,
                    "plot index {plot_index} is out of range [0, {max_plots})"
                )
            }
            Self::NonAsciiLabel => {
                write!(f, "label contains non-ASCII characters")
            }
            Self::InvalidCameraType(raw) => {
                write!(f, "unknown camera type {raw}")
            }
            Self::InvalidUtf8Path => write!(f, "path contains invalid UTF-8"),
            Self::IoError { path, kind } => {
                write!(f, "file I/O failed for {}: {kind}", path.display())
            }
        }
    }
}

impl std::error::Error for MjSceneError {}


/// Errors that can occur in GPU rendering-context ([`MjrContext`](crate::wrappers::MjrContext)) operations.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MjrContextError {
    /// An index passed to a rendering-context operation is out of the valid range.
    IndexOutOfBounds {
        /// The index that was supplied.
        id: usize,
        /// Exclusive upper bound of the valid range.
        len: usize,
    },
    /// A viewport has invalid (negative) dimensions.
    InvalidViewport {
        /// The viewport width that was provided.
        width: i32,
        /// The viewport height that was provided.
        height: i32,
    },
    /// A pixel buffer passed to a rendering-context operation is too small.
    BufferTooSmall {
        /// Descriptive name of the buffer (e.g. `"rgb"`, `"depth"`).
        name: &'static str,
        /// Actual length of the buffer that was provided.
        got: usize,
        /// Minimum length the buffer must have.
        needed: usize,
    },
}

impl fmt::Display for MjrContextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IndexOutOfBounds { id, len } => {
                write!(f, "index {id} is out of range [0, {len})")
            }
            Self::InvalidViewport { width, height } => {
                write!(
                    f,
                    "viewport dimensions must be non-negative, got {width}x{height}"
                )
            }
            Self::BufferTooSmall { name, got, needed } => {
                write!(
                    f,
                    "{name} buffer is too small: got {got} elements, \
                     but need at least {needed}"
                )
            }
        }
    }
}

impl std::error::Error for MjrContextError {}


/// Errors that can occur in model-specification editing operations
/// ([`MjSpec`](crate::wrappers::mj_editing::MjSpec) and related types).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MjEditError {
    /// MuJoCo failed to allocate the requested spec or model element.
    AllocationFailed,
    /// A filesystem path argument contains invalid UTF-8.
    InvalidUtf8Path,
    /// MuJoCo failed to parse the XML (or other format) input.
    ParseFailed(String),
    /// Compiling the spec into a model failed. Carries MuJoCo's error message, or the reason the
    /// wrapper rejected the spec before the compile step.
    CompileFailed(String),
    /// MuJoCo failed to save the spec to XML.
    SaveFailed(String),
    /// Some operation on [`MjSpec`](crate::wrappers::mj_editing::MjSpec) failed in MuJoCo.
    OperationFailed(String),
    /// A referenced element (e.g. parent default class) was not found.
    NotFound,
    /// An element with the same name already exists.
    AlreadyExists,
    /// This operation is not supported for the current element.
    UnsupportedOperation,
    /// Deleting the element failed. Carries MuJoCo's error message, or the reason the wrapper
    /// rejected the element.
    DeleteFailed(String),
    /// Attaching the child element failed. Carries MuJoCo's error message.
    AttachFailed(String),
    /// The output buffer passed to [`MjSpec::save_xml_string`](crate::wrappers::mj_editing::MjSpec::save_xml_string)
    /// was too small to hold the XML.
    ///
    /// `required_size` follows `snprintf`-style semantics: it is the number of bytes MuJoCo would
    /// write, **not** counting the NUL terminator.  To retry successfully, pass a buffer of at
    /// least `required_size + 1` bytes.
    XmlBufferTooSmall {
        /// Number of bytes MuJoCo would write (excluding the NUL terminator).
        /// Pass a buffer of at least `required_size + 1` bytes to retry.
        required_size: usize,
    },
    /// Returned when the parameters to the given method/function are invalid.
    InvalidParameter(String),
    /// The given index is out of range.
    IndexOutOfBounds {
        /// The index that was supplied.
        id: usize,
        /// Exclusive upper bound of the valid range.
        len: usize,
    },
    /// The frame belongs to a body different from the one where a frame is being set.
    FrameParentMismatch,
}

impl fmt::Display for MjEditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AllocationFailed => write!(f, "MuJoCo failed to allocate the spec or model element"),
            Self::InvalidUtf8Path => write!(f, "path contains invalid UTF-8"),
            Self::ParseFailed(msg) => write!(f, "parse failed: {msg}"),
            Self::CompileFailed(msg) => write!(f, "compilation failed: {msg}"),
            Self::SaveFailed(msg) => write!(f, "save failed: {msg}"),
            Self::OperationFailed(msg) => write!(f, "operation failed: {msg}"),
            Self::NotFound => write!(f, "referenced element not found"),
            Self::AlreadyExists => write!(f, "element with the same name already exists"),
            Self::UnsupportedOperation => write!(f, "this operation is not supported"),
            Self::DeleteFailed(msg) => write!(f, "delete failed: {msg}"),
            Self::AttachFailed(msg) => write!(f, "attach failed: {msg}"),
            Self::XmlBufferTooSmall { required_size } => write!(
                f,
                "XML output buffer too small; retry with at least {} bytes",
                required_size + 1
            ),
            Self::InvalidParameter(msg) => write!(f, "{msg}"),
            Self::IndexOutOfBounds { id, len } => write!(
                f,
                "index {id} is out of bounds (length is {len})"
            ),
            Self::FrameParentMismatch => write!(f, "frame belongs to a different body"),
        }
    }
}

impl std::error::Error for MjEditError {}


/// Errors that can occur in [`MjModel`](crate::wrappers::MjModel) operations.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MjModelError {
    /// A filesystem path argument contains invalid UTF-8.
    InvalidUtf8Path,
    /// MuJoCo failed to load the model from a file, string, or buffer.
    LoadFailed(String),
    /// MuJoCo failed to load an asset of an already constructed [`MjModel`](crate::wrappers::MjModel).
    AssetLoadFailed(String),
    /// MuJoCo failed to save the model XML.
    SaveFailed(String),
    /// MuJoCo failed to allocate the requested structure.
    AllocationFailed,
    /// The state source slice has the wrong length for the given spec.
    StateSliceLengthMismatch {
        /// Expected length.
        expected: usize,
        /// Actual length.
        got: usize,
    },
    /// A vector has the wrong length for the model layout.
    LengthMismatch {
        /// Descriptive name of the parameter.
        name: &'static str,
        /// Expected length.
        expected: usize,
        /// Actual length that was provided.
        got: usize,
    },
    /// The destination spec is not a subset of the source spec.
    SpecNotSubset,
    /// A destination buffer is too small for the operation.
    BufferTooSmall {
        /// Minimum number of elements required.
        needed: usize,
        /// Actual number of elements available.
        available: usize,
    },
    /// Two model-bound objects were created from models that are not compatible.
    IncompatibleModel {
        /// Layout of the source object's model.
        source: Arc<MjModelLayout>,
        /// Layout of the destination object's model.
        destination: Arc<MjModelLayout>,
    },
    /// A virtual-file-system operation failed while loading a model from a string.
    VfsError(MjVfsError),
    /// The given index is out of range.
    IndexOutOfBounds {
        /// The index that was supplied.
        id: usize,
        /// Exclusive upper bound of the valid range.
        len: usize,
    },
    /// A file I/O operation failed.
    IoError {
        /// Path of the file.
        path: PathBuf,
        /// Kind of the I/O failure.
        kind: io::ErrorKind,
    },
}

impl fmt::Display for MjModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUtf8Path => write!(f, "path contains invalid UTF-8"),
            Self::LoadFailed(msg) => write!(f, "model load failed: {msg}"),
            Self::SaveFailed(msg) => write!(f, "model save failed: {msg}"),
            Self::AssetLoadFailed(msg) => write!(f, "asset load failed: {msg}"),
            Self::AllocationFailed => write!(f, "MuJoCo failed to allocate the requested structure"),
            Self::StateSliceLengthMismatch { expected, got } => {
                write!(f, "state slice length mismatch: expected {expected}, got {got}")
            }
            Self::LengthMismatch { name, expected, got } => {
                write!(f, "{name} has wrong length: expected {expected}, got {got}")
            }
            Self::SpecNotSubset => {
                write!(f, "dst_spec must be a subset of src_spec")
            }
            Self::BufferTooSmall { needed, available } => {
                write!(
                    f,
                    "buffer is too small: got {available} elements, \
                     but need at least {needed}"
                )
            }
            Self::IncompatibleModel { .. } => write!(f, "incompatible model"),
            Self::VfsError(_) => write!(f, "VFS operation failed"),
            Self::IndexOutOfBounds { id, len } => write!(
                f,
                "index {id} is out of bounds (length is {len})"
            ),
            Self::IoError { path, kind } => {
                write!(f, "file I/O failed for {}: {kind}", path.display())
            }
        }
    }
}

impl std::error::Error for MjModelError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::VfsError(e) => Some(e),
            _ => None,
        }
    }
}

impl From<MjVfsError> for MjModelError {
    fn from(e: MjVfsError) -> Self {
        Self::VfsError(e)
    }
}


/// Errors that can occur in virtual file system ([`MjVfs`](crate::wrappers::MjVfs)) operations.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MjVfsError {
    /// A file with the same name already exists in the VFS.
    AlreadyExists,
    /// MuJoCo failed to load the file or register the buffer.
    LoadFailed,
    /// The specified file was not found in the VFS.
    NotFound,
    /// The provided path contains invalid UTF-8.
    InvalidUtf8Path,
    /// The buffer length exceeds `i32::MAX` bytes.
    BufferTooLarge,
    /// An unrecognized MuJoCo return code.
    Unknown(i32),
}

impl fmt::Display for MjVfsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyExists => write!(f, "file already exists in VFS"),
            Self::LoadFailed => write!(f, "failed to load file into VFS"),
            Self::NotFound => write!(f, "file not found in VFS"),
            Self::InvalidUtf8Path => write!(f, "path contains invalid UTF-8"),
            Self::BufferTooLarge => write!(f, "buffer length exceeds i32::MAX bytes"),
            Self::Unknown(code) => write!(f, "unknown VFS error (code {code})"),
        }
    }
}

impl std::error::Error for MjVfsError {}


/// Errors that can occur in [`MjResource`](crate::wrappers::MjResource) operations.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MjResourceError {
    /// The provided path contains invalid UTF-8.
    InvalidUtf8Path,
    /// MuJoCo could not open the resource. Contains MuJoCo's error message.
    OpenFailed(String),
    /// The provider reported a read error. Contains its return code.
    ReadFailed(i32),
    /// MuJoCo could not write the resource. Contains MuJoCo's error message.
    WriteFailed(String),
    /// MuJoCo could not decode the resource. Contains MuJoCo's error message.
    DecodeFailed(String),
}

impl fmt::Display for MjResourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUtf8Path => write!(f, "path contains invalid UTF-8"),
            Self::OpenFailed(msg) => write!(f, "could not open the resource: {msg}"),
            Self::ReadFailed(code) => write!(f, "could not read the resource (code {code})"),
            Self::WriteFailed(msg) => write!(f, "could not write the resource: {msg}"),
            Self::DecodeFailed(msg) => write!(f, "could not decode the resource: {msg}"),
        }
    }
}

impl std::error::Error for MjResourceError {}

/// Errors that can occur when using a batch of simulations.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum MjBatchError {
    /// MuJoCo could not create the batch. Contains MuJoCo's error message.
    CreationFailed(String),
    /// The batch has no field with this name.
    UnknownField(String),
    /// The element type does not have the size of the elements of the field.
    ElementSizeMismatch {
        /// Name of the field.
        field: String,
        /// Size of an element of the field in bytes.
        expected: usize,
        /// Size of the element type that was supplied, in bytes.
        got: usize,
    },
    /// A buffer or a list has the wrong length.
    LengthMismatch {
        /// Descriptive name of the parameter.
        name: &'static str,
        /// Expected number of elements.
        expected: usize,
        /// Actual number of elements.
        got: usize,
    },
    /// A model is not compatible with the model of the batch.
    IncompatibleModel {
        /// Layout of the batch's model.
        batch: Arc<MjModelLayout>,
        /// Layout of the other model.
        other: Arc<MjModelLayout>,
    },
    /// The simulations run on the models of the caller.
    CallerModels,
    /// The batch has model fields with one value per simulation.
    ExpandedFields,
}

impl fmt::Display for MjBatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreationFailed(msg) => write!(f, "could not create the batch: {msg}"),
            Self::UnknownField(name) => write!(f, "the batch has no field \"{name}\""),
            Self::ElementSizeMismatch { field, expected, got } => write!(
                f, "elements of \"{field}\" have {expected} bytes, got a type of {got} bytes"
            ),
            Self::LengthMismatch { name, expected, got } => {
                write!(f, "{name} has wrong length: expected {expected}, got {got}")
            }
            Self::IncompatibleModel { .. } => write!(f, "incompatible model"),
            Self::CallerModels => write!(f, "the batch runs on the models of the caller"),
            Self::ExpandedFields => write!(f, "the batch has model fields with one value per simulation"),
        }
    }
}

impl std::error::Error for MjBatchError {}

/// Errors that can occur when using the Filament renderer.
#[cfg(feature = "filament")]
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MjrfError {
    /// MuJoCo could not create an object of this kind. MuJoCo logs the cause as a warning.
    CreationFailed(&'static str),
    /// The object belongs to another context.
    ForeignObject,
    /// Another scene contains the object.
    InAnotherScene,
    /// A side of an image is out of range.
    DimensionOutOfRange {
        /// Length that was supplied, in pixels.
        value: i32,
        /// Largest length.
        max: i32,
    },
    /// The operation does not support the pixel format. Contains the value of the format.
    UnsupportedFormat(i32),
    /// The object cannot use a texture with this sampler type. Contains the kind of the object.
    IncompatibleTexture(&'static str),
    /// A buffer or a list has the wrong length.
    LengthMismatch {
        /// Descriptive name of the parameter.
        name: &'static str,
        /// Expected number of elements.
        expected: usize,
        /// Actual number of elements.
        got: usize,
    },
    /// The number of vertices or of indices is out of range.
    MeshSizeOutOfRange {
        /// Number that was supplied.
        value: i64,
        /// Largest number.
        max: i64,
    },
    /// The indices do not have the type of the mesh.
    IndexTypeMismatch,
    /// The positions of the vertices do not have the type `FLOAT3`.
    BoundsNotComputable,
    /// The range of indices does not fit in the mesh.
    MeshRangeOutOfBounds {
        /// First index of the range.
        offset: usize,
        /// Number of indices in the range.
        count: usize,
        /// Number of indices in the mesh.
        num_indices: usize,
    },
    /// The geom type has no built-in mesh.
    UnsupportedGeom(MjtGeom),
    /// The number of divisions of a built-in mesh is out of range.
    DivisionsOutOfRange {
        /// Number that was supplied.
        value: i32,
        /// Largest number.
        max: i32,
    },
    /// The list of render requests is empty.
    NoRequests,
    /// A request with a target needs a read operation, and a request without one forbids it.
    ReadMismatch,
    /// The viewport is empty or not inside the target.
    InvalidViewport,
    /// The camera has no valid projection.
    InvalidCamera,
}

#[cfg(feature = "filament")]
impl fmt::Display for MjrfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreationFailed(kind) => write!(f, "could not create the {kind}"),
            Self::ForeignObject => write!(f, "the object belongs to another context"),
            Self::InAnotherScene => write!(f, "another scene contains the object"),
            Self::DimensionOutOfRange { value, max } => {
                write!(f, "side of {value} pixels is out of range [1, {max}]")
            }
            Self::UnsupportedFormat(format) => write!(f, "unsupported pixel format {format}"),
            Self::IncompatibleTexture(kind) => write!(f, "the {kind} cannot use the sampler type of the texture"),
            Self::LengthMismatch { name, expected, got } => {
                write!(f, "{name} has wrong length: expected {expected}, got {got}")
            }
            Self::MeshSizeOutOfRange { value, max } => {
                write!(f, "number of mesh elements {value} is out of range [1, {max}]")
            }
            Self::IndexTypeMismatch => write!(f, "the indices do not have the type of the mesh"),
            Self::BoundsNotComputable => write!(f, "the bounds need positions of type FLOAT3"),
            Self::MeshRangeOutOfBounds { offset, count, num_indices } => {
                write!(f, "{count} indices from {offset} do not fit in a mesh with {num_indices} indices")
            }
            Self::UnsupportedGeom(geom) => write!(f, "geom type {geom:?} has no built-in mesh"),
            Self::DivisionsOutOfRange { value, max } => {
                write!(f, "number of divisions {value} is out of range [1, {max}]")
            }
            Self::NoRequests => write!(f, "the list of render requests is empty"),
            Self::ReadMismatch => write!(f, "render targets and the read operation do not match"),
            Self::InvalidViewport => write!(f, "the viewport is empty or not inside the target"),
            Self::InvalidCamera => write!(f, "the camera has no valid projection"),
        }
    }
}

#[cfg(feature = "filament")]
impl std::error::Error for MjrfError {}

/// Errors that can occur when loading or registering MuJoCo plugins.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MjPluginError {
    /// The provided path contains invalid UTF-8.
    InvalidUtf8Path,
    /// The path string contains an interior null byte.
    NullBytePath,
    /// MuJoCo rejected the resource provider.
    ProviderRejected,
}

impl fmt::Display for MjPluginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUtf8Path => write!(f, "path contains invalid UTF-8"),
            Self::NullBytePath => write!(f, "path contains an interior null byte"),
            Self::ProviderRejected => write!(f, "MuJoCo rejected the resource provider"),
        }
    }
}

impl std::error::Error for MjPluginError {}

/// Errors that can occur during OpenGL / window initialization.
///
/// Each variant represents a distinct step in the initialization pipeline.
#[cfg(any(feature = "viewer", feature = "renderer-winit-fallback"))]
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum GlInitError {
    /// The windowing / display builder failed to initialize.
    DisplayBuild(String),
    /// No window was produced: the display builder returned no window, or the event loop never
    /// resumed.
    NoWindow,
    /// Failed to obtain the native window handle.
    WindowHandle(String),
    /// OpenGL context creation failed. Wraps [`glutin::error::Error`].
    ContextCreation(glutin::error::Error),
    /// Window surface attributes could not be constructed.
    SurfaceAttributes(String),
    /// Rendering surface creation failed. Wraps [`glutin::error::Error`].
    SurfaceCreation(glutin::error::Error),
    /// Making the GL context current on the surface failed. Wraps [`glutin::error::Error`].
    MakeCurrent(glutin::error::Error),
}

#[cfg(any(feature = "viewer", feature = "renderer-winit-fallback"))]
impl fmt::Display for GlInitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DisplayBuild(e) => write!(f, "display build failed: {e}"),
            Self::NoWindow => write!(f, "display builder did not create a window"),
            Self::WindowHandle(e) => write!(f, "failed to obtain window handle: {e}"),
            Self::ContextCreation(_) => write!(f, "GL context creation failed"),
            Self::SurfaceAttributes(e) => write!(f, "failed to build surface attributes: {e}"),
            Self::SurfaceCreation(_) => write!(f, "window surface creation failed"),
            Self::MakeCurrent(_) => write!(f, "failed to make GL context current"),
        }
    }
}

#[cfg(any(feature = "viewer", feature = "renderer-winit-fallback"))]
impl std::error::Error for GlInitError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::ContextCreation(e) |
            Self::SurfaceCreation(e) |
            Self::MakeCurrent(e) => Some(e),
            _ => None,
        }
    }
}
