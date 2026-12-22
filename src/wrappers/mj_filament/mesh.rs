//! Meshes of the Filament renderer.
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::ptr::{self, NonNull};
use std::any::Any;
use std::rc::Rc;

use bytemuck::NoUninit;

use crate::mujoco_c::*;

use super::{ContextHandle, MjrfContext, MjrfError, c_default, release_box};

/// Largest number of vertices and of indices of a mesh.
const MAX_MESH_ELEMENTS: i64 = 1 << 26;

/// Property that a vertex attribute defines.
pub type MjrVertexAttributeUsage = mjrVertexAttributeUsage;

/// Data format of a vertex attribute.
pub type MjrVertexAttributeType = mjrVertexAttributeType;

/// Usage and data format of a vertex attribute.
pub type MjrVertexAttribute = mjrVertexAttribute;

/// Data format of the indices of a mesh.
pub type MjrIndexType = mjrIndexType;

/// Shape that the indices of a mesh describe.
pub type MjrMeshPrimitiveType = mjrMeshPrimitiveType;

/// Parameters of a [`MjrfMesh`]. The first `num_attributes` elements of `attributes` are in use.
pub type MjrfMeshConfig = mjrfMeshConfig;

c_default! {
    MjrfMeshConfig: mjrf_defaultMeshConfig;
    mjrfMeshData: mjrf_defaultMeshData;
}

impl MjrVertexAttribute {
    /// Creates an attribute.
    pub fn new(usage: MjrVertexAttributeUsage, type_: MjrVertexAttributeType) -> Self {
        Self { usage: usage as i32, type_: type_ as i32 }
    }

    /// Returns the size of the attribute of one vertex, in bytes.
    fn num_bytes(&self) -> usize {
        match self.type_ {
            type_ if type_ == MjrVertexAttributeType::mjVERTEX_ATTRIBUTE_TYPE_FLOAT2 as i32 => 8,
            type_ if type_ == MjrVertexAttributeType::mjVERTEX_ATTRIBUTE_TYPE_FLOAT3 as i32 => 12,
            type_ if type_ == MjrVertexAttributeType::mjVERTEX_ATTRIBUTE_TYPE_FLOAT4 as i32 => 16,
            _ => 4,
        }
    }
}

/// Vector that C reads as bytes.
struct Buffer {
    pointer: *const u8,
    num_bytes: usize,
    /// Owner of the memory behind `pointer`.
    _owner: Box<dyn Any>,
}

impl<T: NoUninit> From<Vec<T>> for Buffer {
    fn from(data: Vec<T>) -> Self {
        // The memory of a vector does not move when the vector itself moves.
        Self { pointer: data.as_ptr().cast(), num_bytes: size_of_val(data.as_slice()), _owner: Box::new(data) }
    }
}

/// Vertices and indices of a [`MjrfMesh`].
#[derive(Default)]
pub struct MjrfMeshData {
    vertices: Vec<Buffer>,
    indices: Option<(MjrIndexType, Buffer)>,
    compute_bounds: bool,
    bounds: [[f32; 3]; 2],
}

impl MjrfMeshData {
    /// Adds the data of the next vertex attribute. Interleaved attributes are one array.
    pub fn with_vertices<T: NoUninit>(mut self, vertices: Vec<T>) -> Self {
        self.vertices.push(vertices.into());
        self
    }

    /// Sets the 16-bit indices. A mesh without indices uses the vertices in order.
    pub fn with_indices_u16(mut self, indices: Vec<u16>) -> Self {
        self.indices = Some((MjrIndexType::mjINDEX_TYPE_U16, indices.into()));
        self
    }

    /// Sets the 32-bit indices. A mesh without indices uses the vertices in order.
    pub fn with_indices_u32(mut self, indices: Vec<u32>) -> Self {
        self.indices = Some((MjrIndexType::mjINDEX_TYPE_U32, indices.into()));
        self
    }

    /// Sets the box that contains the vertices. The renderer hides a mesh whose box is outside the
    /// image.
    pub fn with_bounds(mut self, min: [f32; 3], max: [f32; 3]) -> Self {
        self.bounds = [min, max];
        self.compute_bounds = false;
        self
    }

    /// Computes the box that contains the vertices from the positions.
    pub fn with_computed_bounds(mut self) -> Self {
        self.compute_bounds = true;
        self
    }
}

impl Debug for MjrfMeshData {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("MjrfMeshData")
            .field("num_attributes", &self.vertices.len())
            .field("compute_bounds", &self.compute_bounds)
            .field("bounds", &self.bounds)
            .finish_non_exhaustive()
    }
}

/// Owner of a C mesh.
#[derive(Debug)]
pub(super) struct MeshHandle {
    mesh: NonNull<mjrfMesh>,
    config: MjrfMeshConfig,
    context: Rc<ContextHandle>,
}

impl MeshHandle {
    /// Returns the raw mesh.
    pub(super) fn as_ptr(&self) -> *mut mjrfMesh {
        self.mesh.as_ptr()
    }

    /// Returns the context of the mesh.
    pub(super) fn context(&self) -> &Rc<ContextHandle> {
        &self.context
    }

    /// Returns the number of indices.
    pub(super) fn num_indices(&self) -> usize {
        // MjrfMesh::new bounds the number.
        self.config.max_indices as usize
    }

    /// Returns the attributes that are in use.
    fn attributes(&self) -> &[MjrVertexAttribute] {
        // C accepts only a number of attributes in range.
        &self.config.attributes[..self.config.num_attributes as usize]
    }
}

impl Drop for MeshHandle {
    fn drop(&mut self) {
        // SAFETY: the pointer is valid, and no renderable uses the mesh.
        unsafe { mjrf_destroyMesh(self.as_ptr()) };
    }
}

/// Vertices and indices on the graphics device.
#[derive(Debug)]
pub struct MjrfMesh(Rc<MeshHandle>);

impl MjrfMesh {
    /// Creates a mesh without data. Wraps [`mjrf_createMesh`].
    ///
    /// # Errors
    /// - [`MjrfError::MeshSizeOutOfRange`] when the number of vertices or of indices is not in
    ///   `[1, 2^26]`.
    /// - [`MjrfError::CreationFailed`] when MuJoCo rejects the parameters.
    pub fn new(context: &MjrfContext, config: &MjrfMeshConfig) -> Result<Self, MjrfError> {
        let range = 1..=MAX_MESH_ELEMENTS;
        if let Some(value) = [config.max_vertices, config.max_indices].into_iter().find(|n| !range.contains(n)) {
            return Err(MjrfError::MeshSizeOutOfRange { value, max: MAX_MESH_ELEMENTS });
        }
        // SAFETY: the context and the configuration are valid.
        let mesh = NonNull::new(unsafe { mjrf_createMesh(context.as_ptr(), config) })
            .ok_or(MjrfError::CreationFailed("mesh"))?;
        Ok(Self(Rc::new(MeshHandle { mesh, config: config.clone(), context: context.0.clone() })))
    }

    /// Uploads the vertices and the indices. Wraps [`mjrf_uploadMesh`].
    ///
    /// # Errors
    /// - [`MjrfError::LengthMismatch`] when an array does not have the size that the parameters of
    ///   the mesh define, or when a mesh without indices has more indices than vertices.
    /// - [`MjrfError::IndexTypeMismatch`] when the indices do not have the type of the mesh.
    /// - [`MjrfError::BoundsNotComputable`] when the bounds must be computed and the positions do
    ///   not have the type `FLOAT3`.
    ///
    /// # Safety
    /// Each index must be less than the number of vertices.
    pub unsafe fn upload(&mut self, data: MjrfMeshData) -> Result<(), MjrfError> {
        let config = &self.0.config;
        self.check(&data)?;

        let [bounds_min, bounds_max] = data.bounds;
        let mut ffi = mjrfMeshData {
            num_vertices: config.max_vertices,
            num_indices: config.max_indices,
            indices: data.indices.as_ref().map_or(ptr::null(), |(_, buffer)| buffer.pointer.cast()),
            compute_bounds: data.compute_bounds, bounds_min, bounds_max,
            release: Some(release_box::<MjrfMeshData>),
            ..Default::default()
        };
        for (pointer, buffer) in ffi.vertices.iter_mut().zip(&data.vertices) {
            *pointer = buffer.pointer.cast();
        }
        ffi.user_data = Box::into_raw(Box::new(data)).cast();
        // SAFETY: the arrays have the sizes that C reads, the caller guarantees the indices, and
        // release_box keeps the arrays alive until C is done.
        unsafe { mjrf_uploadMesh(self.0.as_ptr(), &ffi) };
        Ok(())
    }

    /// Checks the sizes and the types of `data`.
    fn check(&self, data: &MjrfMeshData) -> Result<(), MjrfError> {
        let config = &self.0.config;
        let check_length = |name, expected, got| {
            if expected == got { Ok(()) } else { Err(MjrfError::LengthMismatch { name, expected, got }) }
        };
        let (num_vertices, num_indices) = (config.max_vertices as usize, self.0.num_indices());

        let sizes = self.0.attributes().iter().map(MjrVertexAttribute::num_bytes);
        let sizes = if config.interleaved { vec![sizes.sum()] } else { sizes.collect::<Vec<_>>() };
        check_length("vertex arrays", sizes.len(), data.vertices.len())?;
        for (size, buffer) in sizes.iter().zip(&data.vertices) {
            check_length("bytes of a vertex array", size * num_vertices, buffer.num_bytes)?;
        }

        if let Some((type_, buffer)) = &data.indices {
            if type_.clone() as i32 != config.index_type {
                return Err(MjrfError::IndexTypeMismatch);
            }
            let size = if *type_ == MjrIndexType::mjINDEX_TYPE_U16 { 2 } else { 4 };
            check_length("indices", num_indices, buffer.num_bytes / size)?;
        } else if num_indices > num_vertices {
            return Err(MjrfError::LengthMismatch { name: "indices", expected: num_indices, got: 0 });
        }

        // C reads three numbers for each position.
        let float3 = MjrVertexAttribute::new(
            MjrVertexAttributeUsage::mjVERTEX_ATTRIBUTE_USAGE_POSITION,
            MjrVertexAttributeType::mjVERTEX_ATTRIBUTE_TYPE_FLOAT3,
        );
        let computable = self.0.attributes().iter()
            .any(|attribute| attribute.usage == float3.usage && attribute.type_ == float3.type_);
        if data.compute_bounds && !computable {
            return Err(MjrfError::BoundsNotComputable);
        }
        Ok(())
    }

    /// Returns the owner of the C mesh.
    pub(super) fn handle(&self) -> &Rc<MeshHandle> {
        &self.0
    }
}
