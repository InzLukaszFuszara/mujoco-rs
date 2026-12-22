//! Rendering options of the Filament renderer.
use crate::wrappers::mj_model::MjModel;
use crate::mujoco_c::*;

use super::c_default;

/// Quality level of a rendering option.
pub type MjrQuality = mjrQuality;

/// Tone mapping operator of [`MjrfColorGradingOpts`].
pub type MjrToneMapper = mjrToneMapper;

/// Shadow algorithm of [`MjrfShadowOpts`].
pub type MjrShadowType = mjrShadowType;

/// Dithering algorithm of [`MjrfDitheringOpts`].
pub type MjrDitheringType = mjrDitheringType;

/// Ambient occlusion algorithm of [`MjrfAmbientOcclusionOpts`].
pub type MjrAmbientOcclusionType = mjrAmbientOcclusionType;

/// Options of the shadows.
pub type MjrfShadowOpts = mjrfShadowOpts;

/// Options for the interpretation of the materials.
pub type MjrfMaterialOpts = mjrfMaterialOpts;

/// Options of the light that follows the camera.
pub type MjrfHeadlightOpts = mjrfHeadlightOpts;

/// Options of the skybox.
pub type MjrfSkyboxOpts = mjrfSkyboxOpts;

/// Options of the haze at the horizon.
pub type MjrfHazeOpts = mjrfHazeOpts;

/// Options of the fog.
pub type MjrfFogOpts = mjrfFogOpts;

/// Options of the bloom effect.
pub type MjrfBloomOpts = mjrfBloomOpts;

/// Options of the vignette effect.
pub type MjrfVignetteOpts = mjrfVignetteOpts;

/// Options of the reflections.
pub type MjrfReflectionOpts = mjrfReflectionOpts;

/// Options of the depth of field effect.
pub type MjrfDepthOfFieldOpts = mjrfDepthOfFieldOpts;

/// Options of the dithering.
pub type MjrfDitheringOpts = mjrfDitheringOpts;

/// Options of the color grading.
pub type MjrfColorGradingOpts = mjrfColorGradingOpts;

/// Options of the antialiasing.
pub type MjrfAntialiasingOpts = mjrfAntialiasingOpts;

/// Options of the ambient occlusion.
pub type MjrfAmbientOcclusionOpts = mjrfAmbientOcclusionOpts;

/// All options of a rendering operation.
pub type MjrfRenderOpts = mjrfRenderOpts;

c_default! {
    MjrfShadowOpts: mjrf_defaultShadowOpts;
    MjrfMaterialOpts: mjrf_defaultMaterialOpts;
    MjrfHeadlightOpts: mjrf_defaultHeadlightOpts;
    MjrfSkyboxOpts: mjrf_defaultSkyboxOpts;
    MjrfHazeOpts: mjrf_defaultHazeOpts;
    MjrfFogOpts: mjrf_defaultFogOpts;
    MjrfBloomOpts: mjrf_defaultBloomOpts;
    MjrfVignetteOpts: mjrf_defaultVignetteOpts;
    MjrfReflectionOpts: mjrf_defaultReflectionOpts;
    MjrfDepthOfFieldOpts: mjrf_defaultDepthOfFieldOpts;
    MjrfDitheringOpts: mjrf_defaultDitheringOpts;
    MjrfColorGradingOpts: mjrf_defaultColorGradingOpts;
    MjrfAntialiasingOpts: mjrf_defaultAntialiasingOpts;
    MjrfAmbientOcclusionOpts: mjrf_defaultAmbientOcclusionOpts;
    MjrfRenderOpts: mjrf_defaultRenderOpts;
}

/// Wraps [`mjrf_modelRenderOpts`].
impl From<&MjModel> for MjrfRenderOpts {
    /// Returns the options that the visual settings of `model` define.
    fn from(model: &MjModel) -> Self {
        let mut options = Self::default();
        // SAFETY: both pointers are valid.
        unsafe { mjrf_modelRenderOpts(&mut options, model.ffi()) };
        options
    }
}
