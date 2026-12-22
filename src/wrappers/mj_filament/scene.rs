//! Scenes of the Filament renderer.
use std::ptr::{self, NonNull};
use std::rc::Rc;

use crate::wrappers::mj_model::{MjModel, MjtTexture};
use crate::mujoco_c::*;

use super::{
    ContextHandle, LightHandle, MjrfContext, MjrfError, MjrfLight, MjrfRenderable, MjrfTexture,
    RenderableHandle, TextureHandle, check_context,
};

/// Lights and objects that a [`MjrfRenderRequest`](super::MjrfRenderRequest) draws.
#[derive(Debug)]
pub struct MjrfScene {
    scene: NonNull<mjrfScene>,
    lights: Vec<Rc<LightHandle>>,
    renderables: Vec<Rc<RenderableHandle>>,
    /// Keeps the texture of the skybox alive.
    skybox: Option<Rc<TextureHandle>>,
    context: Rc<ContextHandle>,
}

impl MjrfScene {
    /// Creates an empty scene. Wraps [`mjrf_createScene`] and [`mjrf_defaultSceneParams`].
    ///
    /// # Errors
    /// Returns [`MjrfError::CreationFailed`] when MuJoCo cannot create the scene.
    pub fn new(context: &MjrfContext) -> Result<Self, MjrfError> {
        let mut params = mjrfSceneParams { unused: 0 };
        // SAFETY: C writes the default values.
        unsafe { mjrf_defaultSceneParams(&mut params) };
        // SAFETY: the context and the parameters are valid.
        let scene = NonNull::new(unsafe { mjrf_createScene(context.as_ptr(), &params) })
            .ok_or(MjrfError::CreationFailed("scene"))?;
        Ok(Self {
            scene, lights: Vec::new(), renderables: Vec::new(), skybox: None, context: context.0.clone(),
        })
    }

    /// Adds a light. The scene keeps the light until [`MjrfScene::remove_light`]. A light that the
    /// scene contains already stays as it is. Wraps [`mjrf_addSceneLight`].
    ///
    /// # Errors
    /// - [`MjrfError::ForeignObject`] when the light belongs to another context.
    /// - [`MjrfError::InAnotherScene`] when another scene contains the light.
    pub fn add_light(&mut self, light: &MjrfLight) -> Result<(), MjrfError> {
        let light = light.handle();
        check_context(&self.context, light.context())?;
        if light.scene.get() == self.as_ptr().cast_const() {
            return Ok(());
        }
        if !light.scene.get().is_null() {
            return Err(MjrfError::InAnotherScene);
        }
        // SAFETY: both objects are valid, and no scene contains the light.
        unsafe { mjrf_addSceneLight(self.as_ptr(), light.as_ptr()) };
        light.scene.set(self.as_ptr());
        self.lights.push(light.clone());
        Ok(())
    }

    /// Removes a light and returns whether the scene contained it.
    /// Wraps [`mjrf_removeSceneLight`].
    pub fn remove_light(&mut self, light: &MjrfLight) -> bool {
        let position = self.lights.iter().position(|other| Rc::ptr_eq(other, light.handle()));
        if let Some(index) = position {
            // SAFETY: both objects are valid.
            unsafe { mjrf_removeSceneLight(self.as_ptr(), light.handle().as_ptr()) };
            self.lights.remove(index).scene.set(ptr::null());
        }
        position.is_some()
    }

    /// Adds a renderable. The scene keeps the renderable until [`MjrfScene::remove_renderable`]. A
    /// renderable that the scene contains already stays as it is.
    /// Wraps [`mjrf_addSceneRenderable`].
    ///
    /// # Errors
    /// - [`MjrfError::ForeignObject`] when the renderable belongs to another context.
    /// - [`MjrfError::InAnotherScene`] when another scene contains the renderable.
    pub fn add_renderable(&mut self, renderable: &MjrfRenderable) -> Result<(), MjrfError> {
        let renderable = renderable.handle();
        check_context(&self.context, renderable.context())?;
        if renderable.scene.get() == self.as_ptr().cast_const() {
            return Ok(());
        }
        if !renderable.scene.get().is_null() {
            return Err(MjrfError::InAnotherScene);
        }
        // SAFETY: both objects are valid, and no scene contains the renderable.
        unsafe { mjrf_addSceneRenderable(self.as_ptr(), renderable.as_ptr()) };
        renderable.scene.set(self.as_ptr());
        self.renderables.push(renderable.clone());
        Ok(())
    }

    /// Removes a renderable and returns whether the scene contained it.
    /// Wraps [`mjrf_removeSceneRenderable`].
    pub fn remove_renderable(&mut self, renderable: &MjrfRenderable) -> bool {
        let position = self.renderables.iter().position(|other| Rc::ptr_eq(other, renderable.handle()));
        if let Some(index) = position {
            // SAFETY: both objects are valid.
            unsafe { mjrf_removeSceneRenderable(self.as_ptr(), renderable.handle().as_ptr()) };
            self.renderables.remove(index).scene.set(ptr::null());
        }
        position.is_some()
    }

    /// Sets or removes the cube texture of the skybox. Wraps [`mjrf_setSceneSkybox`].
    ///
    /// # Errors
    /// - [`MjrfError::ForeignObject`] when the texture belongs to another context.
    /// - [`MjrfError::IncompatibleTexture`] when the texture is a 2D texture.
    pub fn set_skybox(&mut self, texture: Option<&MjrfTexture>) -> Result<(), MjrfError> {
        let texture = texture.map(MjrfTexture::handle);
        if let Some(texture) = texture {
            check_context(&self.context, texture.context())?;
            if texture.sampler_type() == MjtTexture::mjTEXTURE_2D {
                return Err(MjrfError::IncompatibleTexture("skybox"));
            }
        }
        let pointer = texture.map_or(ptr::null_mut(), |texture| texture.as_ptr());
        // SAFETY: the scene is valid, and the texture is null or a valid cube texture.
        unsafe { mjrf_setSceneSkybox(self.as_ptr(), pointer) };
        self.skybox = texture.cloned();
        Ok(())
    }

    /// Applies the visual settings of `model`, such as the fog. The objects of the model are not
    /// added. Wraps [`mjrf_configureSceneFromModel`].
    pub fn configure_from_model(&mut self, model: &MjModel) {
        // SAFETY: both pointers are valid.
        unsafe { mjrf_configureSceneFromModel(self.as_ptr(), model.ffi()) };
    }

    /// Sets the number of samples of the multi-sample antialiasing. A value of at most 1 turns it
    /// off. Wraps [`mjrf_setSceneMsaa`].
    pub fn set_msaa(&mut self, samples: i32) {
        // SAFETY: the scene is valid.
        unsafe { mjrf_setSceneMsaa(self.as_ptr(), samples) };
    }

    /// Returns the raw scene.
    pub(super) fn as_ptr(&self) -> *mut mjrfScene {
        self.scene.as_ptr()
    }

    /// Returns the context of the scene.
    pub(super) fn context(&self) -> &Rc<ContextHandle> {
        &self.context
    }
}

impl Drop for MjrfScene {
    fn drop(&mut self) {
        // The program can add an object that outlives the scene to another scene.
        for light in &self.lights {
            // SAFETY: both objects are valid.
            unsafe { mjrf_removeSceneLight(self.as_ptr(), light.as_ptr()) };
            light.scene.set(ptr::null());
        }
        for renderable in &self.renderables {
            // SAFETY: both objects are valid.
            unsafe { mjrf_removeSceneRenderable(self.as_ptr(), renderable.as_ptr()) };
            renderable.scene.set(ptr::null());
        }
        // SAFETY: the pointer is valid.
        unsafe { mjrf_destroyScene(self.as_ptr()) };
    }
}
