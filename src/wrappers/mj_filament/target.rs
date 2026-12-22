//! Render targets of the Filament renderer.
use std::ptr::NonNull;
use std::rc::Rc;

use crate::mujoco_c::*;

use super::{ContextHandle, MJRF_MAX_DIMENSION, MjrPixelFormat, MjrfContext, MjrfError, c_default};

/// Parameters of a [`MjrfRenderTarget`].
pub type MjrfRenderTargetConfig = mjrfRenderTargetConfig;

c_default! {
    MjrfRenderTargetConfig: mjrf_defaultRenderTargetConfig;
}

/// Offscreen image that a [`MjrfRenderRequest`](super::MjrfRenderRequest) draws to.
#[derive(Debug)]
pub struct MjrfRenderTarget {
    target: NonNull<mjrfRenderTarget>,
    config: MjrfRenderTargetConfig,
    context: Rc<ContextHandle>,
}

impl MjrfRenderTarget {
    /// Creates a render target. Wraps [`mjrf_createRenderTarget`].
    ///
    /// # Errors
    /// - [`MjrfError::DimensionOutOfRange`] when a side is not in `[1, MJRF_MAX_DIMENSION]`.
    /// - [`MjrfError::CreationFailed`] when MuJoCo rejects the formats.
    pub fn new(context: &MjrfContext, config: &MjrfRenderTargetConfig) -> Result<Self, MjrfError> {
        check_size(config.width, config.height)?;
        // SAFETY: the context and the configuration are valid.
        let target = NonNull::new(unsafe { mjrf_createRenderTarget(context.as_ptr(), config) })
            .ok_or(MjrfError::CreationFailed("render target"))?;
        Ok(Self { target, config: config.clone(), context: context.0.clone() })
    }

    /// Changes the size, in pixels. Wraps [`mjrf_resizeRenderTarget`].
    ///
    /// # Errors
    /// Returns [`MjrfError::DimensionOutOfRange`] when a side is not in `[1, MJRF_MAX_DIMENSION]`.
    pub fn resize(&mut self, width: i32, height: i32) -> Result<(), MjrfError> {
        check_size(width, height)?;
        // SAFETY: the target is valid.
        unsafe { mjrf_resizeRenderTarget(self.as_ptr(), width, height) };
        (self.config.width, self.config.height) = (width, height);
        Ok(())
    }

    /// Returns the width and the height, in pixels.
    pub fn size(&self) -> (i32, i32) {
        (self.config.width, self.config.height)
    }

    /// Returns the raw target.
    pub(super) fn as_ptr(&self) -> *mut mjrfRenderTarget {
        self.target.as_ptr()
    }

    /// Returns the context of the target.
    pub(super) fn context(&self) -> &Rc<ContextHandle> {
        &self.context
    }

    /// Returns the number of bytes of the color image.
    pub(super) fn num_bytes(&self) -> Result<usize, MjrfError> {
        // C leaves the output unwritten for the other formats.
        let bytes_per_pixel = match self.config.color_format {
            format if format == MjrPixelFormat::mjPIXEL_FORMAT_RGB8 as i32 => 3,
            format if format == MjrPixelFormat::mjPIXEL_FORMAT_RGBA8 as i32 => 4,
            format if format == MjrPixelFormat::mjPIXEL_FORMAT_R32F as i32 => 4,
            format => return Err(MjrfError::UnsupportedFormat(format)),
        };
        // check_size bounds both sides, so the product cannot wrap.
        Ok(self.config.width as usize * self.config.height as usize * bytes_per_pixel)
    }
}

impl Drop for MjrfRenderTarget {
    fn drop(&mut self) {
        // SAFETY: the pointer is valid.
        unsafe { mjrf_destroyRenderTarget(self.as_ptr()) };
    }
}

/// Checks the sides of a render target.
fn check_size(width: i32, height: i32) -> Result<(), MjrfError> {
    [width, height].into_iter().find(|side| !(1..=MJRF_MAX_DIMENSION).contains(side))
        .map_or(Ok(()), |value| Err(MjrfError::DimensionOutOfRange { value, max: MJRF_MAX_DIMENSION }))
}
