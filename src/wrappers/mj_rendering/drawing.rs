//! Two-dimensional drawing, blitting and renderer information.
use std::ffi::{CStr, c_char};
use std::mem::MaybeUninit;
use std::ptr;

use crate::error::MjrContextError;
use crate::util::checked_c_len;
use crate::mujoco_c::*;

use super::{MjrContext, MjrRectangle, MjtFont, check_pixel_buffers, drawable_text};

/// Identity of the active renderer.
pub type MjrRendererInfo = mjrRendererInfo;

impl MjrRendererInfo {
    /// Returns the information about the active renderer. Wraps [`mjr_getRendererInfo`].
    pub fn active() -> Self {
        let mut info = Self::default();
        // SAFETY: C writes two pointers to static strings.
        unsafe { mjr_getRendererInfo(&mut info) };
        info
    }

    /// Renderer family: `"classic"`, `"filament"` or `"noop"`. Empty when unknown.
    pub fn renderer(&self) -> &'static str {
        static_str(self.renderer)
    }

    /// Graphics backend: `"opengl"` or `"vulkan"`. Empty before the renderer is initialized.
    pub fn backend(&self) -> &'static str {
        static_str(self.backend)
    }
}

/// Wraps [`mjr_defaultRendererInfo`].
impl Default for MjrRendererInfo {
    fn default() -> Self {
        let mut info = MaybeUninit::uninit();
        // SAFETY: mjr_defaultRendererInfo initializes all fields.
        unsafe {
            mjr_defaultRendererInfo(info.as_mut_ptr());
            info.assume_init()
        }
    }
}

/// Returns the static ASCII string at `pointer`, empty for null.
fn static_str(pointer: *const c_char) -> &'static str {
    if pointer.is_null() {
        return "";
    }
    // SAFETY: MuJoCo only stores string literals in the renderer info, whose fields are private.
    unsafe { CStr::from_ptr(pointer) }.to_str().unwrap()
}

/// Returns the index of the first rectangle that contains the point, or [`None`].
/// Wraps [`mjr_findRect`].
///
/// # Panics
/// Panics if `rectangles` has more than [`i32::MAX`] elements.
pub fn find_rect(x: i32, y: i32, rectangles: &[MjrRectangle]) -> Option<usize> {
    // SAFETY: pointer and length come from a valid slice.
    let index = unsafe { mjr_findRect(x, y, checked_c_len(rectangles.len()), rectangles.as_ptr()) };
    usize::try_from(index).ok()
}

impl MjrContext {
    /// Draws pixels from client buffers to the current framebuffer. `rgb` holds
    /// `viewport.width * viewport.height * 3` elements and `depth` holds
    /// `viewport.width * viewport.height`. Wraps [`mjr_drawPixels`].
    ///
    /// # Errors
    /// Returns [`MjrContextError::InvalidViewport`] if the viewport has negative dimensions, or
    /// [`MjrContextError::BufferTooSmall`] if `rgb` or `depth` is too small.
    pub fn draw_pixels(&mut self, rgb: Option<&[u8]>, depth: Option<&[f32]>, viewport: &MjrRectangle)
        -> Result<(), MjrContextError>
    {
        check_pixel_buffers(rgb.map(<[_]>::len), depth.map(<[_]>::len), viewport)?;
        // SAFETY: each pointer is null or refers to a buffer that holds the viewport.
        unsafe { mjr_drawPixels(
            rgb.map_or(ptr::null(), <[_]>::as_ptr), depth.map_or(ptr::null(), <[_]>::as_ptr),
            *viewport, self.ffi()
        ) };
        Ok(())
    }

    /// Copies `src` of the current framebuffer to `dst` of the other framebuffer. `color` and
    /// `depth` select the copied buffers. Wraps [`mjr_blitBuffer`].
    pub fn blit_buffer(&mut self, src: MjrRectangle, dst: MjrRectangle, color: bool, depth: bool) {
        // SAFETY: the context is valid, and OpenGL clips the rectangles.
        unsafe { mjr_blitBuffer(src, dst, color.into(), depth.into(), self.ffi()) }
    }

    /// Copies `src` of an Aux buffer to the position (`left`, `bottom`) of the current framebuffer.
    /// Wraps [`mjr_blitAux`].
    ///
    /// # Note
    /// MuJoCo reports an error and stops the process when no Aux buffer exists at `index`; create
    /// it with [`MjrContext::add_aux`] first.
    ///
    /// # Errors
    /// Returns [`MjrContextError::IndexOutOfBounds`] when `index >= mjNAUX` (10).
    pub fn blit_aux(&mut self, index: usize, src: MjrRectangle, left: i32, bottom: i32)
        -> Result<(), MjrContextError>
    {
        if index >= mjNAUX as usize {
            return Err(MjrContextError::IndexOutOfBounds { id: index, len: mjNAUX as usize });
        }
        // SAFETY: index is in bounds, and the context is valid.
        unsafe { mjr_blitAux(index as i32, src, left, bottom, self.ffi()) };
        Ok(())
    }

    /// Draws `text` at (`x`, `y`) in relative coordinates. Wraps [`mjr_text`].
    ///
    /// # Panics
    /// Panics if `text` contains a byte at or above 0x7F (non-ASCII or DEL) or a NUL byte.
    pub fn text(&mut self, font: MjtFont, text: &str, x: f32, y: f32, rgb: [f32; 3]) {
        let c_text = drawable_text(text);
        let [r, g, b] = rgb;
        // SAFETY: the text and the context are valid.
        unsafe { mjr_text(font as i32, c_text.as_ptr(), self.ffi(), x, y, r, g, b) }
    }

    /// Returns the largest viewport of the active buffer. Wraps [`mjr_maxViewport`].
    pub fn max_viewport(&self) -> MjrRectangle {
        // SAFETY: the context is valid.
        unsafe { mjr_maxViewport(self.ffi()) }
    }

    /// Draws a filled rectangle. Wraps [`mjr_rectangle`].
    pub fn rectangle(&mut self, viewport: MjrRectangle, rgba: [f32; 4]) {
        let [r, g, b, a] = rgba;
        // SAFETY: the existence of the context implies a current OpenGL context.
        unsafe { mjr_rectangle(viewport, r, g, b, a) }
    }

    /// Draws a filled rectangle with centered text. Wraps [`mjr_label`].
    ///
    /// # Panics
    /// Panics if `text` contains a byte at or above 0x7F (non-ASCII or DEL) or a NUL byte.
    pub fn label(&mut self, viewport: MjrRectangle, font: MjtFont, text: &str, rgba: [f32; 4], text_rgb: [f32; 3]) {
        let c_text = drawable_text(text);
        let ([r, g, b, a], [rt, gt, bt]) = (rgba, text_rgb);
        // SAFETY: the text and the context are valid.
        unsafe { mjr_label(viewport, font as i32, c_text.as_ptr(), r, g, b, a, rt, gt, bt, self.ffi()) }
    }

    /// Waits until OpenGL has completed all commands. Wraps [`mjr_finish`].
    pub fn finish(&self) {
        // SAFETY: the existence of the context implies a current OpenGL context.
        unsafe { mjr_finish() }
    }

    /// Returns the oldest OpenGL error code and clears it, or 0 without an error.
    /// Wraps [`mjr_getError`].
    pub fn gl_error(&self) -> i32 {
        // SAFETY: the existence of the context implies a current OpenGL context.
        unsafe { mjr_getError() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_rect() {
        let rectangles = [MjrRectangle::new(0, 0, 10, 10), MjrRectangle::new(5, 5, 20, 20)];
        assert_eq!(find_rect(7, 7, &rectangles), Some(0));
        assert_eq!(find_rect(20, 20, &rectangles), Some(1));
        assert_eq!(find_rect(50, 50, &rectangles), None);
    }

    #[test]
    fn test_renderer_info() {
        assert_eq!(MjrRendererInfo::active().renderer(), "classic");
        assert_eq!(MjrRendererInfo::default().backend(), "");
    }
}
