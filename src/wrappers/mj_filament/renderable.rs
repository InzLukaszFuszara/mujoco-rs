//! Drawable objects of the Filament renderer and their materials.
use std::cell::{Cell, RefCell};
use std::ptr::{self, NonNull};
use std::rc::Rc;

use crate::wrappers::mj_model::{MjtGeom, MjtTexture};
use crate::wrappers::mj_data::MjtSleepState;
use crate::getter_setter;
use crate::mujoco_c::*;

use super::{
    ContextHandle, MeshHandle, MjrfContext, MjrfError, MjrfMesh, MjrfTexture, TextureHandle,
    c_default, check_context,
};

/// Number of variants of [`MjrfTextureRole`].
const NROLE: usize = 8;

/// Largest number of stacks, slices and quads of [`MjrfRenderable::set_geom_mesh`].
const MAX_GEOM_DIVISIONS: i32 = 1000;

/// Parameters of a [`MjrfRenderable`].
pub type MjrfRenderableParams = mjrfRenderableParams;

c_default! {
    MjrfRenderableParams: mjrf_defaultRenderableParams;
    mjrfMaterial: mjrf_defaultMaterial;
}

/// Property that a texture of a [`MjrfMaterial`] defines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MjrfTextureRole {
    /// Color (RGB).
    Color,
    /// Opacity (one channel).
    Opacity,
    /// Normal map (RGB).
    Normal,
    /// Metallic factor (one channel).
    Metallic,
    /// Roughness factor (one channel).
    Roughness,
    /// Ambient occlusion (one channel).
    Occlusion,
    /// Ambient occlusion, roughness and metallic factor (RGB).
    Orm,
    /// Emitted light (RGB).
    Emissive,
}

/// Surface properties of a [`MjrfRenderable`].
#[derive(Debug, Clone, Default)]
pub struct MjrfMaterial {
    ffi: mjrfMaterial,
    /// Textures by [`MjrfTextureRole`]. The texture pointers of `ffi` stay null.
    textures: [Option<Rc<TextureHandle>>; NROLE],
}

impl MjrfMaterial {
    getter_setter! {with, get, set, [
        [ffi, ffi_mut] segmentation_id: i32;                "identifier that the segmentation draw modes show; they use the lower 24 bits.";
        [ffi, ffi_mut] island_id: i32;                      "constraint island of the object.";
        [ffi, ffi_mut] sleep_state: MjtSleepState [force];  "sleep state of the object.";
        [ffi, ffi_mut] metallic: f32;                       "metallic factor in [0, 1]; negative means unused.";
        [ffi, ffi_mut] roughness: f32;                      "roughness factor in [0, 1]; negative means unused.";
        [ffi, ffi_mut] specular: f32;                       "specular factor in [0, 1]; negative means unused.";
        [ffi, ffi_mut] glossiness: f32;                     "glossiness factor in [0, 1]; negative means unused.";
        [ffi, ffi_mut] emissive: f32;                       "emission factor in [0, 1]; negative means unused.";
        [ffi, ffi_mut] reflectance: f32;                    "blend factor of the reflections of a plane in [0, 1].";
    ]}

    getter_setter! {with, get, set, [
        [ffi, ffi_mut] decor: bool;     "whether the object is a decoration, without light and shadows.";
        [ffi, ffi_mut] selected: bool;  "whether the object has the style of a selected object.";
    ]}

    getter_setter! {with, get, [
        [ffi, ffi_mut] color: &[f32; 4];        "RGBA color (default: white).";
        [ffi, ffi_mut] uv_scale: &[f32; 3];     "scale of the texture coordinates (default: 1).";
        [ffi, ffi_mut] uv_offset: &[f32; 3];    "offset of the texture coordinates (default: 0).";
        [ffi, ffi_mut] scissor: &[f32; 4];      "rectangle that limits the drawing; zero means no limit.";
    ]}

    /// Builder method for setting the texture of `role`.
    pub fn with_texture(mut self, role: MjrfTextureRole, texture: &MjrfTexture) -> Self {
        self.set_texture(role, Some(texture));
        self
    }

    /// Sets or removes the texture of `role`.
    pub fn set_texture(&mut self, role: MjrfTextureRole, texture: Option<&MjrfTexture>) {
        self.textures[role as usize] = texture.map(|texture| texture.handle().clone());
    }

    /// Returns whether `role` has a texture.
    pub fn has_texture(&self, role: MjrfTextureRole) -> bool {
        self.textures[role as usize].is_some()
    }

    /// Checks the conditions on which C ends the process.
    fn check(&self, context: &Rc<ContextHandle>) -> Result<(), MjrfError> {
        for texture in self.textures.iter().flatten() {
            check_context(context, texture.context())?;
        }
        let sampler = |texture: &Option<Rc<TextureHandle>>| {
            texture.as_ref().map(|texture| texture.sampler_type())
        };
        let [color, others @ ..] = &self.textures;
        if others.iter().filter_map(sampler).any(|sampler| sampler != MjtTexture::mjTEXTURE_2D) {
            return Err(MjrfError::IncompatibleTexture("material"));
        }
        // Only the material without the physically based properties can sample a cube.
        let physical = [MjrfTextureRole::Metallic, MjrfTextureRole::Roughness, MjrfTextureRole::Orm]
            .into_iter().any(|role| self.has_texture(role))
            || [self.ffi.metallic, self.ffi.roughness].into_iter().any(|factor| factor.is_nan() || factor >= 0.0);
        match sampler(color) {
            None | Some(MjtTexture::mjTEXTURE_2D) => Ok(()),
            Some(MjtTexture::mjTEXTURE_CUBE) if !physical && !self.ffi.decor => Ok(()),
            Some(_) => Err(MjrfError::IncompatibleTexture("material")),
        }
    }

    /// Returns the raw material with the texture pointers.
    fn to_ffi(&self) -> mjrfMaterial {
        let [color, opacity, normal, metallic, roughness, occlusion, orm, emissive] =
            self.textures.each_ref().map(|texture| {
                texture.as_ref().map_or(ptr::null(), |texture| texture.as_ptr().cast_const())
            });
        mjrfMaterial {
            color_texture: color, opacity_texture: opacity, normal_texture: normal,
            metallic_texture: metallic, roughness_texture: roughness, occlusion_texture: occlusion,
            orm_texture: orm, emissive_texture: emissive,
            ..self.ffi.clone()
        }
    }

    /// Returns the raw material.
    fn ffi(&self) -> &mjrfMaterial {
        &self.ffi
    }

    /// Returns the raw material.
    ///
    /// # Safety
    /// The caller must not write the texture pointers.
    unsafe fn ffi_mut(&mut self) -> &mut mjrfMaterial {
        &mut self.ffi
    }
}

/// Owner of a C renderable.
#[derive(Debug)]
pub(super) struct RenderableHandle {
    renderable: NonNull<mjrfRenderable>,
    /// Scene that contains the renderable, or null.
    pub(super) scene: Cell<*const mjrfScene>,
    /// Keeps the mesh alive.
    mesh: RefCell<Option<Rc<MeshHandle>>>,
    /// Keeps the textures of the material alive.
    textures: RefCell<[Option<Rc<TextureHandle>>; NROLE]>,
    context: Rc<ContextHandle>,
}

impl RenderableHandle {
    /// Returns the raw renderable.
    pub(super) fn as_ptr(&self) -> *mut mjrfRenderable {
        self.renderable.as_ptr()
    }

    /// Returns the context of the renderable.
    pub(super) fn context(&self) -> &Rc<ContextHandle> {
        &self.context
    }
}

impl Drop for RenderableHandle {
    fn drop(&mut self) {
        // SAFETY: the pointer is valid, and no scene contains the renderable.
        unsafe { mjrf_destroyRenderable(self.as_ptr()) };
    }
}

/// Object that a [`MjrfScene`](super::MjrfScene) contains: a mesh with a material and a pose.
#[derive(Debug)]
pub struct MjrfRenderable(Rc<RenderableHandle>);

impl MjrfRenderable {
    /// Creates a renderable without a mesh. Wraps [`mjrf_createRenderable`].
    ///
    /// # Errors
    /// Returns [`MjrfError::CreationFailed`] when MuJoCo cannot create the renderable.
    pub fn new(context: &MjrfContext, params: &MjrfRenderableParams) -> Result<Self, MjrfError> {
        // SAFETY: the context and the parameters are valid.
        let renderable = NonNull::new(unsafe { mjrf_createRenderable(context.as_ptr(), params) })
            .ok_or(MjrfError::CreationFailed("renderable"))?;
        Ok(Self(Rc::new(RenderableHandle {
            renderable, scene: Cell::new(ptr::null()), mesh: RefCell::default(),
            textures: RefCell::default(), context: context.0.clone(),
        })))
    }

    /// Uses `count` indices of `mesh`, from the index `offset`. A count of 0 means the entire mesh.
    /// Wraps [`mjrf_setRenderableMesh`].
    ///
    /// # Errors
    /// - [`MjrfError::ForeignObject`] when the mesh belongs to another context.
    /// - [`MjrfError::MeshRangeOutOfBounds`] when the range does not fit in the mesh.
    pub fn set_mesh(&mut self, mesh: &MjrfMesh, offset: usize, count: usize) -> Result<(), MjrfError> {
        let handle = mesh.handle();
        check_context(&self.0.context, handle.context())?;
        let num_indices = handle.num_indices();
        if offset.checked_add(count).is_none_or(|end| end > num_indices) {
            return Err(MjrfError::MeshRangeOutOfBounds { offset, count, num_indices });
        }
        // The number of indices of a mesh fits in i32, so the casts are lossless.
        // SAFETY: both objects are valid, and the range is inside the mesh.
        unsafe { mjrf_setRenderableMesh(self.0.as_ptr(), handle.as_ptr(), offset as i32, count as i32) };
        self.0.mesh.replace(Some(handle.clone()));
        Ok(())
    }

    /// Uses the built-in mesh of a geom type. `nstack`, `nslice` and `nquad` are the numbers of
    /// divisions along the axis, around the axis and along a side.
    /// Wraps [`mjrf_setRenderableGeomMesh`].
    ///
    /// # Errors
    /// - [`MjrfError::UnsupportedGeom`] when the geom type has no built-in mesh.
    /// - [`MjrfError::DivisionsOutOfRange`] when a number of divisions is not in `[1, 1000]`.
    pub fn set_geom_mesh(&mut self, type_: MjtGeom, nstack: i32, nslice: i32, nquad: i32) -> Result<(), MjrfError> {
        use mjtGeom::*;
        if !matches!(
            type_, mjGEOM_PLANE | mjGEOM_SPHERE | mjGEOM_CAPSULE | mjGEOM_ELLIPSOID | mjGEOM_CYLINDER
            | mjGEOM_BOX | mjGEOM_ARROW | mjGEOM_ARROW1 | mjGEOM_ARROW2 | mjGEOM_LINE | mjGEOM_LINEBOX
        ) {
            return Err(MjrfError::UnsupportedGeom(type_));
        }
        let range = 1..=MAX_GEOM_DIVISIONS;
        if let Some(value) = [nstack, nslice, nquad].into_iter().find(|value| !range.contains(value)) {
            return Err(MjrfError::DivisionsOutOfRange { value, max: MAX_GEOM_DIVISIONS });
        }
        // SAFETY: the renderable is valid, and C supports the type and the divisions.
        unsafe { mjrf_setRenderableGeomMesh(self.0.as_ptr(), type_ as i32, nstack, nslice, nquad) };
        self.0.mesh.replace(None);
        Ok(())
    }

    /// Sets the material. Wraps [`mjrf_setRenderableMaterial`].
    ///
    /// # Errors
    /// - [`MjrfError::ForeignObject`] when a texture belongs to another context.
    /// - [`MjrfError::IncompatibleTexture`] when a texture is not a 2D texture. The color accepts
    ///   a cube texture (`mjTEXTURE_CUBE`) as well, if the material is no decoration and has no
    ///   metallic factor, no roughness factor and no texture for them.
    pub fn set_material(&mut self, material: &MjrfMaterial) -> Result<(), MjrfError> {
        material.check(&self.0.context)?;
        // SAFETY: the renderable is valid, and the textures are null or valid.
        unsafe { mjrf_setRenderableMaterial(self.0.as_ptr(), &material.to_ffi()) };
        // The old textures drop only after C has stopped using them.
        self.0.textures.replace(material.textures.clone());
        Ok(())
    }

    /// Returns the material. Wraps [`mjrf_getRenderableMaterial`].
    pub fn material(&self) -> MjrfMaterial {
        let mut ffi = mjrfMaterial::default();
        // SAFETY: the renderable is valid, and C writes one struct.
        unsafe { mjrf_getRenderableMaterial(self.0.as_ptr(), &mut ffi) };
        // C fills in the internal fields when it draws, so they go back to the defaults.
        let defaults = mjrfMaterial::default();
        ffi.reflection_view_proj = defaults.reflection_view_proj;
        ffi.reflection_normal = defaults.reflection_normal;
        ffi.haze_ratio = defaults.haze_ratio;
        for texture in [
            &mut ffi.color_texture, &mut ffi.opacity_texture, &mut ffi.normal_texture,
            &mut ffi.metallic_texture, &mut ffi.roughness_texture, &mut ffi.occlusion_texture,
            &mut ffi.orm_texture, &mut ffi.emissive_texture, &mut ffi.reflection_texture,
        ] {
            *texture = ptr::null();
        }
        MjrfMaterial { ffi, textures: self.0.textures.borrow().clone() }
    }

    /// Sets the position and the row-major rotation matrix. Wraps [`mjrf_setRenderablePose`].
    pub fn set_pose(&mut self, position: [f32; 3], rotation: [f32; 9]) {
        // SAFETY: the renderable is valid, and C copies both arrays.
        unsafe { mjrf_setRenderablePose(self.0.as_ptr(), &position, &rotation) };
    }

    /// Sets the size along each axis, which scales the mesh. The ends of a capsule stay spherical.
    /// Unlike the size of a geom, the size of a sphere has three equal elements, and the size of a
    /// capsule is the radius twice and the half-length.
    /// Wraps [`mjrf_setRenderableSize`].
    pub fn set_size(&mut self, size: [f32; 3]) {
        // SAFETY: the renderable is valid, and C copies the size.
        unsafe { mjrf_setRenderableSize(self.0.as_ptr(), &size) };
    }

    /// Sets whether the object casts shadows. Wraps [`mjrf_setRenderableCastShadow`].
    pub fn set_cast_shadow(&mut self, enabled: bool) {
        // SAFETY: the renderable is valid.
        unsafe { mjrf_setRenderableCastShadow(self.0.as_ptr(), enabled) };
    }

    /// Returns the owner of the C renderable.
    pub(super) fn handle(&self) -> &Rc<RenderableHandle> {
        &self.0
    }
}
