//! Textures of the Filament renderer.
use std::ptr::NonNull;
use std::rc::Rc;

use crate::util::{checked_c_len, force_cast};
use crate::wrappers::mj_model::MjtTexture;
use crate::mujoco_c::*;

use super::{ContextHandle, MJRF_MAX_DIMENSION, MjrPixelFormat, MjrfContext, MjrfError, c_default, release_box};

/// Number of faces of a cube texture.
const CUBE_FACES: i32 = 6;

/// Parameters of a [`MjrfTexture`].
///
/// A cube texture holds one square image, or six square images in one column. For the
/// `mjPIXEL_FORMAT_KTX` format, `width` is the number of bytes and `height` is 0.
pub type MjrfTextureConfig = mjrfTextureConfig;

c_default! {
    MjrfTextureConfig: mjrf_defaultTextureConfig;
}

/// Owner of a C texture.
#[derive(Debug)]
pub(super) struct TextureHandle {
    texture: NonNull<mjrfTexture>,
    context: Rc<ContextHandle>,
}

impl TextureHandle {
    /// Returns the raw texture.
    pub(super) fn as_ptr(&self) -> *mut mjrfTexture {
        self.texture.as_ptr()
    }

    /// Returns the context of the texture.
    pub(super) fn context(&self) -> &Rc<ContextHandle> {
        &self.context
    }

    /// Returns the sampler type. Wraps [`mjrf_getTextureSamplerType`].
    pub(super) fn sampler_type(&self) -> MjtTexture {
        // SAFETY: the texture is valid, and C accepted its sampler type when it created it.
        unsafe { force_cast(mjrf_getTextureSamplerType(self.as_ptr())) }
    }
}

impl Drop for TextureHandle {
    fn drop(&mut self) {
        // SAFETY: the pointer is valid, and no object uses the texture.
        unsafe { mjrf_destroyTexture(self.as_ptr()) };
    }
}

/// Image on the graphics device.
#[derive(Debug)]
pub struct MjrfTexture {
    handle: Rc<TextureHandle>,
    config: MjrfTextureConfig,
}

impl MjrfTexture {
    /// Creates a texture without an image. Wraps [`mjrf_createTexture`].
    ///
    /// # Errors
    /// - [`MjrfError::DimensionOutOfRange`] when a side is longer than [`MJRF_MAX_DIMENSION`].
    /// - [`MjrfError::CreationFailed`] when MuJoCo rejects the parameters.
    pub fn new(context: &MjrfContext, config: &MjrfTextureConfig) -> Result<Self, MjrfError> {
        // The width of a KTX texture is a number of bytes.
        if config.format != MjrPixelFormat::mjPIXEL_FORMAT_KTX as i32 {
            // One column of a cube texture holds six faces.
            let faces = if config.sampler_type == MjtTexture::mjTEXTURE_2D as i32 { 1 } else { CUBE_FACES };
            for (value, max) in [
                (config.width, MJRF_MAX_DIMENSION), (config.height, MJRF_MAX_DIMENSION * faces)
            ] {
                if value > max {
                    return Err(MjrfError::DimensionOutOfRange { value, max });
                }
            }
        }
        // SAFETY: the context and the configuration are valid.
        let texture = NonNull::new(unsafe { mjrf_createTexture(context.as_ptr(), config) })
            .ok_or(MjrfError::CreationFailed("texture"))?;
        Ok(Self {
            handle: Rc::new(TextureHandle { texture, context: context.0.clone() }),
            config: config.clone(),
        })
    }

    /// Uploads the rows of an image. Wraps [`mjrf_uploadTexture`].
    ///
    /// # Errors
    /// - [`MjrfError::UnsupportedFormat`] when the format is not R8, RGB8 or RGBA8.
    /// - [`MjrfError::LengthMismatch`] when `pixels` does not hold `width * height` pixels.
    pub fn upload(&mut self, pixels: Vec<u8>) -> Result<(), MjrfError> {
        let channels = match self.config.format {
            format if format == MjrPixelFormat::mjPIXEL_FORMAT_R8 as i32 => 1,
            format if format == MjrPixelFormat::mjPIXEL_FORMAT_RGB8 as i32 => 3,
            format if format == MjrPixelFormat::mjPIXEL_FORMAT_RGBA8 as i32 => 4,
            format => return Err(MjrfError::UnsupportedFormat(format)),
        };
        // C accepts only positive sides, so the casts are lossless.
        let expected = self.config.width as usize * self.config.height as usize * channels;
        if pixels.len() != expected {
            return Err(MjrfError::LengthMismatch { name: "pixels", expected, got: pixels.len() });
        }
        // SAFETY: the buffer has the length that the format requires.
        unsafe { self.upload_bytes(pixels) };
        Ok(())
    }

    /// Uploads a compressed image in the KTX 1 format. Wraps [`mjrf_uploadTexture`].
    ///
    /// # Errors
    /// - [`MjrfError::UnsupportedFormat`] when the format of the texture is not KTX.
    /// - [`MjrfError::LengthMismatch`] when `bytes` does not hold `width` bytes.
    ///
    /// # Safety
    /// `bytes` must be a valid KTX 1 file, whose faces match the sampler type of the texture.
    pub unsafe fn upload_ktx(&mut self, bytes: Vec<u8>) -> Result<(), MjrfError> {
        if self.config.format != MjrPixelFormat::mjPIXEL_FORMAT_KTX as i32 {
            return Err(MjrfError::UnsupportedFormat(self.config.format));
        }
        let expected = self.config.width as usize;
        if bytes.len() != expected {
            return Err(MjrfError::LengthMismatch { name: "bytes", expected, got: bytes.len() });
        }
        // SAFETY: the caller guarantees the content.
        unsafe { self.upload_bytes(bytes) };
        Ok(())
    }

    /// Returns the width in pixels. Wraps [`mjrf_getTextureWidth`].
    pub fn width(&self) -> i32 {
        // SAFETY: the texture is valid.
        unsafe { mjrf_getTextureWidth(self.handle.as_ptr()) }
    }

    /// Returns the height in pixels. Wraps [`mjrf_getTextureHeight`].
    pub fn height(&self) -> i32 {
        // SAFETY: the texture is valid.
        unsafe { mjrf_getTextureHeight(self.handle.as_ptr()) }
    }

    /// Returns the sampler type. Wraps [`mjrf_getTextureSamplerType`].
    pub fn sampler_type(&self) -> MjtTexture {
        self.handle.sampler_type()
    }

    /// Returns the owner of the C texture.
    pub(super) fn handle(&self) -> &Rc<TextureHandle> {
        &self.handle
    }

    /// Gives `bytes` to C, which releases them after the upload.
    ///
    /// # Safety
    /// `bytes` must hold the content that the configuration describes.
    unsafe fn upload_bytes(&mut self, bytes: Vec<u8>) {
        let bytes = Box::new(bytes);
        let mut data = mjrfTextureData {
            bytes: std::ptr::null(), num_bytes: 0, release: None, user_data: std::ptr::null_mut(),
        };
        // SAFETY: C writes the default values.
        unsafe { mjrf_defaultTextureData(&mut data) };
        data.bytes = bytes.as_ptr().cast();
        data.num_bytes = checked_c_len(bytes.len());
        data.release = Some(release_box::<Vec<u8>>);
        data.user_data = Box::into_raw(bytes).cast();
        // SAFETY: the texture is valid, and release_box keeps the bytes alive until C is done.
        unsafe { mjrf_uploadTexture(self.handle.as_ptr(), &data) };
    }
}
