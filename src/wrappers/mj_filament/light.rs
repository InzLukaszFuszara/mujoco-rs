//! Lights of the Filament renderer.
use std::ptr::{self, NonNull};
use std::cell::Cell;
use std::rc::Rc;

use crate::wrappers::mj_model::{MjtLightType, MjtTexture};
use crate::util::force_cast;
use crate::getter_setter;
use crate::mujoco_c::*;

use super::{ContextHandle, MjrfContext, MjrfError, MjrfTexture, TextureHandle, c_default, check_context};

c_default! {
    mjrfLightParams: mjrf_defaultLightParams;
}

/// Parameters of a [`MjrfLight`].
#[derive(Debug, Clone, Default)]
pub struct MjrfLightParams {
    ffi: mjrfLightParams,
    texture: Option<Rc<TextureHandle>>,
}

impl MjrfLightParams {
    getter_setter! {with, get, set, [
        [ffi, ffi_mut] type_ + _: MjtLightType [force]; "type of the light.";
        [ffi, ffi_mut] intensity: f32;                  "intensity, in candela.";
        [ffi, ffi_mut] range: f32;                      "effective range, in meters.";
        [ffi, ffi_mut] cutoff: f32;                     "cone angle of a spot light, in degrees.";
        [ffi, ffi_mut] softness: f32;                   "softness of the edge of a spot light, as a fraction of the cone angle in [0, 1].";
        [ffi, ffi_mut] shadow_map_size: i32;            "size of the shadow map, in texels; 0 means the default size.";
        [ffi, ffi_mut] bulb_radius: f32;                "radius of the bulb, which softens the shadows.";
        [ffi, ffi_mut] image_diffuse_scale: f32;        "diffuse factor of an image light (default: 1).";
    ]}

    getter_setter! {with, get, set, [
        [ffi, ffi_mut] cast_shadow: bool;               "whether the light casts shadows.";
    ]}

    getter_setter! {with, get, [
        [ffi, ffi_mut] color: &[f32; 3];                "RGB color.";
    ]}

    /// Builder method for setting the cube texture of an image light.
    pub fn with_texture(mut self, texture: &MjrfTexture) -> Self {
        self.texture = Some(texture.handle().clone());
        self
    }

    /// Returns the raw parameters.
    fn ffi(&self) -> &mjrfLightParams {
        &self.ffi
    }

    /// Returns the raw parameters.
    ///
    /// # Safety
    /// The caller must not write the texture pointer.
    unsafe fn ffi_mut(&mut self) -> &mut mjrfLightParams {
        &mut self.ffi
    }
}

/// Owner of a C light.
#[derive(Debug)]
pub(super) struct LightHandle {
    light: NonNull<mjrfLight>,
    /// Scene that contains the light, or null.
    pub(super) scene: Cell<*const mjrfScene>,
    /// Keeps the texture alive.
    _texture: Option<Rc<TextureHandle>>,
    context: Rc<ContextHandle>,
}

impl LightHandle {
    /// Returns the raw light.
    pub(super) fn as_ptr(&self) -> *mut mjrfLight {
        self.light.as_ptr()
    }

    /// Returns the context of the light.
    pub(super) fn context(&self) -> &Rc<ContextHandle> {
        &self.context
    }
}

impl Drop for LightHandle {
    fn drop(&mut self) {
        // SAFETY: the pointer is valid, and no scene contains the light.
        unsafe { mjrf_destroyLight(self.as_ptr()) };
    }
}

/// Light that a [`MjrfScene`](super::MjrfScene) contains.
#[derive(Debug)]
pub struct MjrfLight(Rc<LightHandle>);

impl MjrfLight {
    /// Creates a light. Wraps [`mjrf_createLight`].
    ///
    /// # Errors
    /// - [`MjrfError::ForeignObject`] when the texture belongs to another context.
    /// - [`MjrfError::IncompatibleTexture`] when the texture of an image light is a 2D texture.
    /// - [`MjrfError::CreationFailed`] when MuJoCo rejects the parameters.
    pub fn new(context: &MjrfContext, params: &MjrfLightParams) -> Result<Self, MjrfError> {
        let mut ffi = params.ffi.clone();
        ffi.texture = ptr::null();
        if let Some(texture) = &params.texture {
            check_context(&context.0, texture.context())?;
            if texture.sampler_type() == MjtTexture::mjTEXTURE_2D {
                return Err(MjrfError::IncompatibleTexture("image light"));
            }
            ffi.texture = texture.as_ptr();
        }
        // SAFETY: the context, the parameters and the texture are valid.
        let light = NonNull::new(unsafe { mjrf_createLight(context.as_ptr(), &ffi) })
            .ok_or(MjrfError::CreationFailed("light"))?;
        Ok(Self(Rc::new(LightHandle {
            light, scene: Cell::new(ptr::null()), _texture: params.texture.clone(), context: context.0.clone(),
        })))
    }

    /// Turns the light on or off. Wraps [`mjrf_setLightActive`].
    pub fn set_active(&mut self, active: bool) {
        // SAFETY: the light is valid.
        unsafe { mjrf_setLightActive(self.0.as_ptr(), active) };
    }

    /// Sets whether the light casts shadows. Wraps [`mjrf_setLightCastShadow`].
    pub fn set_cast_shadow(&mut self, enabled: bool) {
        // SAFETY: the light is valid.
        unsafe { mjrf_setLightCastShadow(self.0.as_ptr(), enabled) };
    }

    /// Sets the RGB color. Wraps [`mjrf_setLightColor`].
    pub fn set_color(&mut self, color: [f32; 3]) {
        // SAFETY: the light is valid, and C copies the color.
        unsafe { mjrf_setLightColor(self.0.as_ptr(), &color) };
    }

    /// Sets the intensity, in candela. Wraps [`mjrf_setLightIntensity`].
    pub fn set_intensity(&mut self, intensity: f32) {
        // SAFETY: the light is valid.
        unsafe { mjrf_setLightIntensity(self.0.as_ptr(), intensity) };
    }

    /// Sets the effective range, in meters. Wraps [`mjrf_setLightRange`].
    pub fn set_range(&mut self, range: f32) {
        // SAFETY: the light is valid.
        unsafe { mjrf_setLightRange(self.0.as_ptr(), range) };
    }

    /// Sets the cone angle of a spot light, in degrees. Wraps [`mjrf_setLightCutoff`].
    pub fn set_cutoff(&mut self, cutoff: f32) {
        // SAFETY: the light is valid.
        unsafe { mjrf_setLightCutoff(self.0.as_ptr(), cutoff) };
    }

    /// Sets the softness of the edge of a spot light, in `[0, 1]`. Wraps [`mjrf_setLightSoftness`].
    pub fn set_softness(&mut self, softness: f32) {
        // SAFETY: the light is valid.
        unsafe { mjrf_setLightSoftness(self.0.as_ptr(), softness) };
    }

    /// Sets the radius of the bulb. Wraps [`mjrf_setLightBulbRadius`].
    pub fn set_bulb_radius(&mut self, radius: f32) {
        // SAFETY: the light is valid.
        unsafe { mjrf_setLightBulbRadius(self.0.as_ptr(), radius) };
    }

    /// Sets the size of the shadow map, in texels. Wraps [`mjrf_setLightShadowMapSize`].
    pub fn set_shadow_map_size(&mut self, size: i32) {
        // SAFETY: the light is valid.
        unsafe { mjrf_setLightShadowMapSize(self.0.as_ptr(), size) };
    }

    /// Sets the position and the direction. Wraps [`mjrf_setLightPose`].
    pub fn set_pose(&mut self, position: [f32; 3], direction: [f32; 3]) {
        // SAFETY: the light is valid, and C copies both vectors.
        unsafe { mjrf_setLightPose(self.0.as_ptr(), &position, &direction) };
    }

    /// Returns the type of the light. Wraps [`mjrf_getLightType`].
    pub fn light_type(&self) -> MjtLightType {
        // SAFETY: the light is valid, and C accepted its type when it created it.
        unsafe { force_cast(mjrf_getLightType(self.0.as_ptr())) }
    }

    /// Returns the owner of the C light.
    pub(super) fn handle(&self) -> &Rc<LightHandle> {
        &self.0
    }
}
