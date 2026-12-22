//! Filament renderer of MuJoCo: a physically based renderer in the `mujoco_filament` library.
//!
//! The functions of this module draw a scene that the program builds by itself:
//!
//! 1. Create a [`MjrfContext`].
//! 2. Create a [`MjrfScene`] and add [`MjrfLight`] and [`MjrfRenderable`] objects to it.
//! 3. Create a [`MjrfRenderTarget`] and describe each image with a [`MjrfRenderRequest`].
//! 4. Call [`MjrfContext::render`] and read the pixels from the [`MjrfFrame`].
//!
//! An object keeps everything that it uses alive: a scene keeps its lights and renderables, a
//! renderable keeps its mesh and textures, and each object keeps the context.
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::sync::{Arc, Mutex, PoisonError};
use std::ptr::{self, NonNull};
use std::ffi::c_void;
use std::rc::Rc;

use crate::util::checked_c_len;
use crate::getter_setter;
use crate::mujoco_c::*;

use super::mj_rendering::{MjrRectangle, MjrRendererInfo};
use super::mj_visualization::MjvGLCamera;

mod renderable;
mod options;
mod texture;
mod target;
mod scene;
mod light;
mod mesh;

pub use renderable::*;
pub use options::*;
pub use texture::*;
pub use target::*;
pub use scene::*;
pub use light::*;
pub use mesh::*;

pub use crate::error::MjrfError;

/// Implements [`Default`] with the function of MuJoCo that fills in the default values.
macro_rules! c_default {
    ($($type:ident: $function:ident);* $(;)?) => {$(
        #[doc = concat!("Wraps [`", stringify!($function), "`].")]
        impl Default for $type {
            fn default() -> Self {
                let mut value = std::mem::MaybeUninit::zeroed();
                // SAFETY: an all-zero value is valid for these C structs, and C writes the defaults.
                unsafe {
                    $function(value.as_mut_ptr());
                    value.assume_init()
                }
            }
        }
    )*};
}
use c_default;

/// Largest width and height of a texture and of a render target, in pixels.
pub const MJRF_MAX_DIMENSION: i32 = 16384;

/// Graphics API of a [`MjrfContext`].
pub type MjrGraphicsApi = mjrGraphicsApi;

/// Method that draws the objects of a [`MjrfRenderRequest`].
pub type MjrDrawMode = mjrDrawMode;

/// Pixel format of a [`MjrfTexture`] and of a [`MjrfRenderTarget`].
pub type MjrPixelFormat = mjrPixelFormat;

/// Rate information of a [`MjrfFrame`].
pub type MjrfFrameStats = mjrfFrameStats;

/// Parameters of a [`MjrfContext`].
pub type MjrfContextConfig = mjrfContextConfig;

c_default! {
    MjrfFrameStats: mjrf_defaultFrameStats;
    MjrfContextConfig: mjrf_defaultContextConfig;
}

impl MjrfContextConfig {
    getter_setter! {with, get, set, [
        graphics_api: MjrGraphicsApi [force];   "graphics API; the default depends on the platform.";
    ]}

    getter_setter! {with, get, set, [
        software_rendering: bool;               "whether the graphics API renders in software.";
    ]}

    /// Builder method for setting the platform-dependent handle of the window that receives the
    /// requests without a target. Null means no window.
    ///
    /// # Safety
    /// `window` must be null, or a valid window handle for as long as the [`MjrfContext`] exists.
    pub unsafe fn with_native_window(mut self, window: *mut c_void) -> Self {
        self.native_window = window;
        self
    }
}

/// Owner of the C context. Each object of the context holds a reference to it.
#[derive(Debug)]
struct ContextHandle(NonNull<mjrfContext>);

impl Drop for ContextHandle {
    fn drop(&mut self) {
        // SAFETY: the pointer is valid, and every object that used the context is destroyed.
        unsafe { mjrf_destroyContext(self.0.as_ptr()) };
    }
}

/// Filament rendering context.
///
/// # Note
/// With the OpenGL API, MuJoCo ends the process when the display does not support the required
/// OpenGL version.
#[derive(Debug)]
pub struct MjrfContext(Rc<ContextHandle>);

impl MjrfContext {
    /// Creates a context. Wraps [`mjrf_createContext`].
    ///
    /// # Errors
    /// Returns [`MjrfError::CreationFailed`] when the graphics API is not available.
    pub fn new(config: &MjrfContextConfig) -> Result<Self, MjrfError> {
        // SAFETY: the configuration is valid, and with_native_window covers the window handle.
        let context = unsafe { mjrf_createContext(config) };
        NonNull::new(context).map(|context| Self(Rc::new(ContextHandle(context))))
            .ok_or(MjrfError::CreationFailed("context"))
    }

    /// Returns the identity of the renderer. Wraps [`mjrf_getRendererInfo`].
    pub fn renderer_info(&self) -> MjrRendererInfo {
        let mut info = MjrRendererInfo::default();
        // SAFETY: the context is valid, and C writes two pointers to static strings.
        unsafe { mjrf_getRendererInfo(self.as_ptr(), &mut info) };
        info
    }

    /// Renders the requests in order and optionally reads the pixels of the target `read`.
    /// Wraps [`mjrf_render`].
    ///
    /// Group the requests by target. Two requests with the same target must not overlap.
    ///
    /// # Errors
    /// - [`MjrfError::NoRequests`] when `requests` is empty.
    /// - [`MjrfError::ReadMismatch`] when a request has a target and `read` is [`None`], or when
    ///   a request has no target and `read` is [`Some`].
    /// - [`MjrfError::ForeignObject`] when an object belongs to another context.
    /// - [`MjrfError::InvalidViewport`] when a viewport is empty or not inside its target.
    /// - [`MjrfError::InvalidCamera`] when a camera has no valid projection.
    /// - [`MjrfError::UnsupportedFormat`] when the pixels of `read` are not readable.
    pub fn render(&self, requests: &[MjrfRenderRequest<'_>], read: Option<&MjrfRenderTarget>)
        -> Result<MjrfFrame, MjrfError>
    {
        // C ends the process on each of these conditions.
        if requests.is_empty() {
            return Err(MjrfError::NoRequests);
        }
        for request in requests {
            request.check(&self.0)?;
            if request.target.is_some() != read.is_some() {
                return Err(MjrfError::ReadMismatch);
            }
        }

        let pixels = Arc::new(Mutex::new(None));
        let mut read_request = None;
        if let Some(target) = read {
            check_context(&self.0, target.context())?;
            let mut pending = Box::new(PendingRead {
                buffer: vec![0; target.num_bytes()?],
                pixels: pixels.clone(),
            });
            let mut request = default_read_request();
            request.target = target.as_ptr();
            request.output = pending.buffer.as_mut_ptr().cast();
            request.num_bytes = checked_c_len(pending.buffer.len());
            request.read_completed = Some(finish_read);
            request.user_data = Box::into_raw(pending).cast();
            read_request = Some(request);
        }

        let requests = requests.iter().map(|request| request.ffi.clone()).collect::<Vec<_>>();
        // SAFETY: the requests are checked and their objects are alive. finish_read owns the
        // output buffer, so the buffer stays valid until C has written it.
        let handle = unsafe {
            mjrf_render(
                self.as_ptr(), requests.as_ptr(), checked_c_len(requests.len()),
                read_request.as_ref().map_or(ptr::null(), ptr::from_ref),
                i32::from(read_request.is_some()),
            )
        };
        Ok(MjrfFrame { context: self.0.clone(), handle, pixels })
    }

    /// Sends the pending operations to the graphics API. Wraps [`mjrf_flush`].
    pub fn flush(&self) {
        // SAFETY: the context is valid.
        unsafe { mjrf_flush(self.as_ptr()) };
    }

    /// Sets the RGB color of the pixels that no object covers. Wraps [`mjrf_setClearColor`].
    pub fn set_clear_color(&mut self, color: [f32; 3]) {
        // SAFETY: the context is valid, and C copies the color.
        unsafe { mjrf_setClearColor(self.as_ptr(), &color) };
    }

    /// Returns the raw context.
    fn as_ptr(&self) -> *mut mjrfContext {
        self.0.0.as_ptr()
    }
}

/// Checks that an object with the context `other` can be used with the context `context`.
fn check_context(context: &Rc<ContextHandle>, other: &Rc<ContextHandle>) -> Result<(), MjrfError> {
    if Rc::ptr_eq(context, other) { Ok(()) } else { Err(MjrfError::ForeignObject) }
}

/// Buffer of a read operation that C has not completed yet.
struct PendingRead {
    buffer: Vec<u8>,
    pixels: Arc<Mutex<Option<Vec<u8>>>>,
}

/// Moves the pixels of a completed [`PendingRead`] to its [`MjrfFrame`].
unsafe extern "C" fn finish_read(user_data: *mut c_void) {
    // SAFETY: user_data comes from Box::into_raw in MjrfContext::render, and C calls this once.
    let pending = unsafe { Box::from_raw(user_data.cast::<PendingRead>()) };
    *pending.pixels.lock().unwrap_or_else(PoisonError::into_inner) = Some(pending.buffer);
}

/// Drops the value that a C release callback owns.
///
/// # Safety
/// `user_data` must come from [`Box::into_raw`] of a `Box<T>`, and the callback must run once.
unsafe extern "C" fn release_box<T>(user_data: *mut c_void) {
    // SAFETY: forwarded to the caller.
    drop(unsafe { Box::from_raw(user_data.cast::<T>()) });
}

/// Returns the default read request. Wraps [`mjrf_defaultReadRequest`].
fn default_read_request() -> mjrfReadRequest {
    let mut request = mjrfReadRequest {
        target: ptr::null_mut(), output: ptr::null_mut(), num_bytes: 0,
        read_completed: None, user_data: ptr::null_mut(),
    };
    // SAFETY: C writes the default values.
    unsafe { mjrf_defaultReadRequest(&mut request) };
    request
}

/// One image of a [`MjrfScene`].
#[derive(Clone)]
pub struct MjrfRenderRequest<'a> {
    ffi: mjrfRenderRequest,
    scene: &'a MjrfScene,
    target: Option<&'a MjrfRenderTarget>,
}

impl<'a> MjrfRenderRequest<'a> {
    /// Creates a request that draws `scene` to the window of the context.
    /// Wraps [`mjrf_defaultRenderRequest`].
    pub fn new(scene: &'a MjrfScene, camera: MjvGLCamera, viewport: MjrRectangle) -> Self {
        let mut ffi = std::mem::MaybeUninit::<mjrfRenderRequest>::zeroed();
        // SAFETY: an all-zero request is valid, and C writes the default values.
        let mut ffi = unsafe {
            mjrf_defaultRenderRequest(ffi.as_mut_ptr());
            ffi.assume_init()
        };
        ffi.scene = scene.as_ptr();
        ffi.camera = camera;
        ffi.viewport = viewport;
        Self { ffi, scene, target: None }
    }

    /// Draws to `target` instead of the window.
    pub fn with_target(mut self, target: &'a MjrfRenderTarget) -> Self {
        self.ffi.target = target.as_ptr();
        self.target = Some(target);
        self
    }

    getter_setter! {with, get, set, [
        [ffi, ffi_mut] draw_mode: MjrDrawMode [force];  "method that draws the objects.";
        [ffi, ffi_mut] headlight_intensity: f32;        "intensity of the headlight, in lux.";
    ]}

    getter_setter! {with, get, set, [
        [ffi, ffi_mut] post_processing: bool;   "whether post-processing is on (default: true).";
        [ffi, ffi_mut] reflections: bool;       "whether reflections are on (default: true).";
        [ffi, ffi_mut] shadows: bool;           "whether shadows are on (default: true).";
        [ffi, ffi_mut] skybox: bool;            "whether the skybox is drawn (default: true).";
        [ffi, ffi_mut] haze: bool;              "whether the haze at the horizon is drawn (default: true).";
        [ffi, ffi_mut] headlight: bool;         "whether a directional light follows the camera (default: false).";
    ]}

    getter_setter! {with, get, [
        [ffi, ffi_mut] headlight_color: &[f32; 3];      "RGB color of the headlight.";
    ]}

    /// Checks the conditions on which C ends the process.
    fn check(&self, context: &Rc<ContextHandle>) -> Result<(), MjrfError> {
        check_context(context, self.scene.context())?;
        let viewport = self.ffi.viewport;
        if viewport.width <= 0 || viewport.height <= 0 {
            return Err(MjrfError::InvalidViewport);
        }
        if let Some(target) = self.target {
            check_context(context, target.context())?;
            let (width, height) = target.size();
            // The sums cannot wrap in i64.
            let fits = |start: i32, length: i32, limit: i32| {
                start >= 0 && i64::from(start) + i64::from(length) <= i64::from(limit)
            };
            if !fits(viewport.left, viewport.width, width) || !fits(viewport.bottom, viewport.height, height) {
                return Err(MjrfError::InvalidViewport);
            }
        }
        if !has_projection(&self.ffi.camera, viewport) {
            return Err(MjrfError::InvalidCamera);
        }
        Ok(())
    }

    /// Returns the raw request.
    fn ffi(&self) -> &mjrfRenderRequest {
        &self.ffi
    }

    /// Returns the raw request.
    ///
    /// # Safety
    /// The caller must keep the object pointers.
    unsafe fn ffi_mut(&mut self) -> &mut mjrfRenderRequest {
        &mut self.ffi
    }
}

impl Debug for MjrfRenderRequest<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("MjrfRenderRequest")
            .field("camera", &self.ffi.camera)
            .field("viewport", &self.ffi.viewport)
            .field("draw_mode", &self.ffi.draw_mode)
            .finish_non_exhaustive()
    }
}

/// Returns whether `camera` defines a volume that is not empty.
fn has_projection(camera: &MjvGLCamera, viewport: MjrRectangle) -> bool {
    let MjvGLCamera {
        orthographic, frustum_center: center, frustum_width, frustum_bottom: bottom,
        frustum_top: top, frustum_near: near, frustum_far: far, ..
    } = *camera;
    // C derives the half-width from the viewport when the camera does not set it.
    let half_width = if frustum_width == 0.0 {
        0.5 * (top - bottom) * viewport.width as f32 / viewport.height as f32
    } else {
        frustum_width
    };
    let (left, right) = (center - half_width, center + half_width);
    [left, right, bottom, top, near, far].iter().all(|value| value.is_finite())
        && left != right && bottom != top && near != far
        && (orthographic != 0 || (near > 0.0 && far > near))
}

/// Result of [`MjrfContext::render`].
#[derive(Debug)]
pub struct MjrfFrame {
    context: Rc<ContextHandle>,
    handle: mjrfFrameHandle,
    pixels: Arc<Mutex<Option<Vec<u8>>>>,
}

impl MjrfFrame {
    /// Waits until the frame is complete. Wraps [`mjrf_waitForFrame`].
    pub fn wait(&self) {
        // SAFETY: the context is valid, and the handle comes from mjrf_render of this context.
        unsafe { mjrf_waitForFrame(self.context.0.as_ptr(), self.handle) };
    }

    /// Returns the rate information of the frame. Wraps [`mjrf_getFrameStats`].
    pub fn stats(&self) -> MjrfFrameStats {
        let mut stats = MjrfFrameStats::default();
        // SAFETY: the context is valid, and C writes one struct.
        unsafe { mjrf_getFrameStats(self.context.0.as_ptr(), self.handle, &mut stats) };
        stats
    }

    /// Waits until the frame is complete and returns the bytes of the target that
    /// [`MjrfContext::render`] read, or [`None`] when it read no target. The first row is the top
    /// of the image.
    pub fn into_pixels(self) -> Option<Vec<u8>> {
        self.wait();
        self.pixels.lock().unwrap_or_else(PoisonError::into_inner).take()
    }
}

#[cfg(test)]
mod tests;
