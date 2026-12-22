//! Plugin libraries, and the registries of plugins, resource providers, decoders and encoders.
use std::ffi::{CString, c_char, c_int};
use std::mem::MaybeUninit;
use std::path::Path;

use crate::error::MjPluginError;
use crate::mujoco_c::*;

use super::mj_auxiliary::MjpResourceProvider;
use super::mj_resource::MjResource;

/// Capabilities of a plugin (bitmask).
pub type MjtPluginCapabilityBit = mjtPluginCapabilityBit;

/// Definition of an engine plugin.
pub type MjpPlugin = mjpPlugin;

/// Decoder that turns a resource into a specification.
pub type MjpDecoder = mjpDecoder;

/// Encoder that turns a specification and a model into a resource.
pub type MjpEncoder = mjpEncoder;

/// Implements [`Default`] through the C function that initializes the struct.
macro_rules! impl_c_default {
    ($($type:ident: $function:ident;)*) => {$(
        #[doc = concat!("Wraps [`", stringify!($function), "`].")]
        impl Default for $type {
            fn default() -> Self {
                let mut value = MaybeUninit::uninit();
                // SAFETY: the C function initializes all fields.
                unsafe {
                    $function(value.as_mut_ptr());
                    value.assume_init()
                }
            }
        }
    )*};
}

impl_c_default! {
    MjpPlugin:  mjp_defaultPlugin;
    MjpDecoder: mjp_defaultDecoder;
    MjpEncoder: mjp_defaultEncoder;
}

/* Plugins */

/// Registers `plugin` for the whole process and returns its slot. An identical plugin that is
/// already registered keeps its slot. Wraps [`mjp_registerPlugin`].
///
/// # Note
/// MuJoCo reports an error and stops the process when a different plugin has the same name.
///
/// # Safety
/// The strings and the callbacks of `plugin` must be valid, and each callback must follow the
/// contract that MuJoCo documents for it. All pointers must stay valid until the process ends.
pub unsafe fn register_plugin(plugin: &MjpPlugin) -> usize {
    // SAFETY: the caller guarantees a valid plugin, which MuJoCo copies.
    unsafe { mjp_registerPlugin(plugin) as usize }
}

/// Returns the number of registered plugins. Wraps [`mjp_pluginCount`].
pub fn plugin_count() -> usize {
    // SAFETY: the function has no preconditions.
    unsafe { mjp_pluginCount() as usize }
}

/// Finds a registered plugin by name and returns it with its slot. Wraps [`mjp_getPlugin`].
///
/// # Panics
/// When the `name` contains '\0' characters, a panic occurs.
pub fn plugin(name: &str) -> Option<(usize, &'static MjpPlugin)> {
    let c_name = CString::new(name).unwrap();
    let mut slot = -1;
    // SAFETY: registered plugins live until the process ends.
    let plugin = unsafe { mjp_getPlugin(c_name.as_ptr(), &mut slot).as_ref() }?;
    Some((slot as usize, plugin))
}

/// Returns the plugin at `slot`. Wraps [`mjp_getPluginAtSlot`].
pub fn plugin_at_slot(slot: usize) -> Option<&'static MjpPlugin> {
    // SAFETY: MuJoCo checks the slot, and registered plugins live until the process ends.
    unsafe { mjp_getPluginAtSlot(slot.try_into().ok()?).as_ref() }
}

/* Resource providers */

/// Registers `provider` for the whole process and returns its slot. Wraps
/// [`mjp_registerProvider`].
///
/// # Safety
/// The strings and the callbacks of `provider` must be valid, and each callback must follow the
/// contract that MuJoCo documents for it. All pointers must stay valid until the process ends.
///
/// # Errors
/// Returns [`MjPluginError::ProviderRejected`] when a required callback is missing or when the
/// prefix is invalid or overlaps that of a registered provider.
pub unsafe fn register_provider(provider: &MjpResourceProvider) -> Result<usize, MjPluginError> {
    // SAFETY: the caller guarantees a valid provider, which MuJoCo copies.
    let slot = unsafe { mjp_registerProvider(provider) };
    slot.try_into().map_err(|_| MjPluginError::ProviderRejected)
}

/// Returns the number of registered resource providers. Wraps [`mjp_providerCount`].
pub fn provider_count() -> usize {
    // SAFETY: the function has no preconditions.
    unsafe { mjp_providerCount() as usize }
}

/// Finds the resource provider whose prefix matches `resource_name`. Wraps [`mjp_findProvider`].
///
/// # Panics
/// When the `resource_name` contains '\0' characters, a panic occurs.
pub fn find_provider(resource_name: &str) -> Option<&'static MjpResourceProvider> {
    let c_name = CString::new(resource_name).unwrap();
    // SAFETY: registered providers live until the process ends.
    unsafe { mjp_findProvider(c_name.as_ptr()).as_ref() }
}

/// Returns the resource provider at `slot`. Wraps [`mjp_getProviderAtSlot`].
pub fn provider_at_slot(slot: usize) -> Option<&'static MjpResourceProvider> {
    // SAFETY: MuJoCo checks the slot, and registered providers live until the process ends.
    unsafe { mjp_getProviderAtSlot(slot.try_into().ok()?).as_ref() }
}

/// Registers an archive provider, whose `prefix` holds the file extensions (such as
/// `.mjz|.zip`), for the whole process. Wraps [`mjp_registerArchiveProvider`].
///
/// # Note
/// MuJoCo reports an error and stops the process when the `open`, `read` or `close` callback is
/// missing.
///
/// # Safety
/// The same as for [`register_provider`].
pub unsafe fn register_archive_provider(provider: &MjpResourceProvider) {
    // SAFETY: the caller guarantees a valid provider, which MuJoCo copies.
    unsafe { mjp_registerArchiveProvider(provider) }
}

/// Finds the archive provider whose extension matches `resource_name`.
/// Wraps [`mjp_findArchiveProvider`].
///
/// # Panics
/// When the `resource_name` contains '\0' characters, a panic occurs.
pub fn find_archive_provider(resource_name: &str) -> Option<&'static MjpResourceProvider> {
    let c_name = CString::new(resource_name).unwrap();
    // SAFETY: registered providers live until the process ends.
    unsafe { mjp_findArchiveProvider(c_name.as_ptr()).as_ref() }
}

/// Returns the number of registered archive providers. Wraps [`mjp_archiveProviderCount`].
pub fn archive_provider_count() -> usize {
    // SAFETY: the function has no preconditions.
    unsafe { mjp_archiveProviderCount() as usize }
}

/* Decoders and encoders */

/// Registers `decoder` for the whole process. Wraps [`mjp_registerDecoder`].
///
/// # Note
/// MuJoCo logs a warning and ignores a decoder without callbacks. It reports an error and stops
/// the process when a different decoder has the same content type or extension.
///
/// # Safety
/// The strings and the callbacks of `decoder` must be valid, and each callback must follow the
/// contract that MuJoCo documents for it. All pointers must stay valid until the process ends.
pub unsafe fn register_decoder(decoder: &MjpDecoder) {
    // SAFETY: the caller guarantees a valid decoder, which MuJoCo copies.
    unsafe { mjp_registerDecoder(decoder) }
}

/// Finds the decoder for `content_type`, or for `resource` when `content_type` is empty.
/// Wraps [`mjp_findDecoder`].
///
/// # Panics
/// When the `content_type` contains '\0' characters, a panic occurs.
pub fn find_decoder(resource: &MjResource<'_>, content_type: &str) -> Option<&'static MjpDecoder> {
    let c_content_type = CString::new(content_type).unwrap();
    // SAFETY: the resource is open, and registered decoders live until the process ends.
    unsafe { mjp_findDecoder(resource.ffi(), c_content_type.as_ptr()).as_ref() }
}

/// Registers `encoder` for the whole process. Wraps [`mjp_registerEncoder`].
///
/// # Note
/// MuJoCo logs a warning and ignores an encoder without callbacks. It reports an error and stops
/// the process when a different encoder has the same content type or extension.
///
/// # Safety
/// The strings and the callbacks of `encoder` must be valid, and each callback must follow the
/// contract that MuJoCo documents for it. All pointers must stay valid until the process ends.
pub unsafe fn register_encoder(encoder: &MjpEncoder) {
    // SAFETY: the caller guarantees a valid encoder, which MuJoCo copies.
    unsafe { mjp_registerEncoder(encoder) }
}

/// Finds the encoder for `content_type`, or for the extension of `filename` when `content_type`
/// is empty. Wraps [`mjp_findEncoder`].
///
/// # Panics
/// When either string contains '\0' characters, a panic occurs.
pub fn find_encoder(filename: &str, content_type: &str) -> Option<&'static MjpEncoder> {
    let (c_filename, c_content_type) = (CString::new(filename).unwrap(), CString::new(content_type).unwrap());
    // SAFETY: both strings are valid, and registered encoders live until the process ends.
    unsafe { mjp_findEncoder(c_filename.as_ptr(), c_content_type.as_ptr()).as_ref() }
}

/* Plugin libraries */

/// Callback invoked by [`load_all_plugin_libraries`] for each loaded library.
///
/// Parameters: `filename`, `first` plugin index (`-1` when `count` is 0), and `count` of
/// plugins that the library registered.
pub type MjPluginLibraryLoadCallback =
    Option<unsafe extern "C" fn(*const c_char, c_int, c_int)>;

/// Loads a single MuJoCo plugin shared library. Wraps [`mj_loadPluginLibrary`].
///
/// # Note
/// A load failure is not reported here: on Unix MuJoCo calls `mju_error`, whose default handler
/// prints the message and ends the process; on Windows MuJoCo discards the result.
///
/// # Errors
/// Returns [`MjPluginError`] if `path` is not valid UTF-8 or contains a null byte.
///
/// # Examples
///
/// Load the PID actuator plugin before using PID-based actuators in a model:
///
/// ```no_run
/// use mujoco_rs::prelude::*;
///
/// load_plugin_library("path/to/mujoco/bin/mujoco_plugin/libactuator.so")
///     .expect("invalid plugin path");
///
/// let model = MjModel::from_xml("model.xml").expect("could not load the model");
/// ```
pub fn load_plugin_library<P: AsRef<Path>>(path: P) -> Result<(), MjPluginError> {
    let s = path.as_ref().to_str().ok_or(MjPluginError::InvalidUtf8Path)?;
    let c = CString::new(s).map_err(|_| MjPluginError::NullBytePath)?;
    // SAFETY: `c` is a valid null-terminated string; MuJoCo does not retain the pointer.
    unsafe { mj_loadPluginLibrary(c.as_ptr()) };
    Ok(())
}

/// Loads all MuJoCo plugin shared libraries found in `directory`.
/// Wraps [`mj_loadAllPluginLibraries`].
///
/// Pass `None` for `callback` to omit per-library notification.
///
/// # Note
/// A library in `directory` that the loader refuses is not reported here: on Unix MuJoCo calls
/// `mju_error`, whose default handler prints the message and ends the process; on Windows MuJoCo
/// discards the result.
///
/// # Errors
/// Returns [`MjPluginError`] if `directory` is not valid UTF-8 or contains a null byte.
///
/// # Examples
///
/// Load all MuJoCo plugins from the plugin directory (e.g. to enable PID actuators,
/// SDF collision shapes, or custom sensors):
///
/// ```no_run
/// use mujoco_rs::prelude::*;
///
/// // Load all MuJoCo plugins from the plugin directory.
/// // Adjust the path to match your MuJoCo installation.
/// load_all_plugin_libraries("path/to/mujoco/bin/mujoco_plugin", None)
///     .expect("failed to load plugin libraries");
///
/// let model = MjModel::from_xml("model.xml").expect("could not load the model");
/// ```
pub fn load_all_plugin_libraries<P: AsRef<Path>>(
    directory: P,
    callback: MjPluginLibraryLoadCallback,
) -> Result<(), MjPluginError> {
    let s = directory.as_ref().to_str().ok_or(MjPluginError::InvalidUtf8Path)?;
    let c = CString::new(s).map_err(|_| MjPluginError::NullBytePath)?;
    // SAFETY: `c` is a valid null-terminated string. `callback`, if non-null, matches the
    // expected signature and is valid for the duration of the call.
    unsafe { mj_loadAllPluginLibraries(c.as_ptr(), callback) };
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::wrappers::mj_auxiliary::MjVfs;
    use crate::wrappers::mj_model::MjModel;
    use crate::error::MjVfsError;
    use std::ffi::c_void;
    use super::*;

    use crate::error::MjPluginError;

    #[test]
    fn test_register_and_find_plugin() {
        unsafe extern "C" fn nstate(_: *const mjModel, _: c_int) -> c_int { 0 }
        unsafe extern "C" fn init(_: *const mjModel, _: *mut mjData, _: c_int) -> c_int { 0 }
        unsafe extern "C" fn reset(_: *const mjModel, _: *mut mjtNum, _: *mut c_void, _: c_int) {}
        unsafe extern "C" fn compute(_: *const mjModel, _: *mut mjData, _: c_int, _: c_int) {}

        let definition = MjpPlugin {
            name: c"mujoco_rs.test.plugin".as_ptr(),
            capabilityflags: MjtPluginCapabilityBit::mjPLUGIN_PASSIVE as i32,
            nstate: Some(nstate), init: Some(init), reset: Some(reset), compute: Some(compute),
            ..Default::default()
        };
        // SAFETY: the strings are static, and the callbacks access nothing.
        let slot = unsafe { register_plugin(&definition) };
        // SAFETY: as above.
        assert_eq!(unsafe { register_plugin(&definition) }, slot);
        assert!(slot < plugin_count());

        let (found_slot, found) = plugin("mujoco_rs.test.plugin").unwrap();
        assert_eq!(found_slot, slot);
        assert!(std::ptr::eq(found, plugin_at_slot(slot).unwrap()));
        assert_eq!(found.capabilityflags, definition.capabilityflags);
        assert!(plugin("mujoco_rs.no.such.plugin").is_none());
        assert!(plugin_at_slot(100_000).is_none() && plugin_at_slot(usize::MAX).is_none());

        let xml = r#"<mujoco><extension><plugin plugin="mujoco_rs.test.plugin"/></extension>
            <worldbody><body><plugin plugin="mujoco_rs.test.plugin"/><geom size=".1"/></body></worldbody></mujoco>"#;
        assert_eq!(MjModel::from_xml_string(xml).unwrap().ffi().nplugin, 1);
    }

    /// Serves the same three bytes for each resource.
    fn test_provider(prefix: &'static std::ffi::CStr) -> MjpResourceProvider {
        unsafe extern "C" fn open(_: *mut mjResource) -> c_int { 1 }
        unsafe extern "C" fn read(_: *mut mjResource, buffer: *mut *const c_void) -> c_int {
            // SAFETY: MuJoCo passes a valid output pointer.
            unsafe { *buffer = b"abc".as_ptr().cast() };
            3
        }
        unsafe extern "C" fn close(_: *mut mjResource) {}
        MjpResourceProvider {
            prefix: prefix.as_ptr(), open: Some(open), read: Some(read), close: Some(close),
            ..Default::default()
        }
    }

    #[test]
    fn test_register_and_find_provider() {
        let provider = test_provider(c"mujocorstest");
        // SAFETY: the strings are static, and the callbacks follow the contract.
        let slot = unsafe { register_provider(&provider) }.unwrap();
        assert!(provider_count() > 0);
        let found = find_provider("mujocorstest:file").unwrap();
        assert!(std::ptr::eq(found, provider_at_slot(slot).unwrap()));
        assert!(find_provider("mujocorsother:file").is_none());
        assert!(provider_at_slot(100_000).is_none());
        assert_eq!(MjResource::open("mujocorstest:file", None, None).unwrap().read().unwrap(), b"abc");

        // SAFETY: MuJoCo rejects a provider without callbacks.
        let rejected = unsafe { register_provider(&MjpResourceProvider::default()) };
        assert_eq!(rejected, Err(MjPluginError::ProviderRejected));
    }

    #[test]
    fn test_register_and_find_archive_provider() {
        let count = archive_provider_count();
        assert!(find_archive_provider("a.mujocorsarchive").is_none());
        // SAFETY: the strings are static, and the callbacks follow the contract.
        unsafe { register_archive_provider(&test_provider(c".mujocorsarchive")) };
        assert_eq!(archive_provider_count(), count + 1);
        assert!(find_archive_provider("a.mujocorsarchive").is_some());
    }

    #[test]
    fn test_register_and_find_encoder() {
        unsafe extern "C" fn encode(_: *const mjSpec, _: *const mjModel, _: *const mjVFS, _: *mut mjResource) -> mjtSize { 0 }
        unsafe extern "C" fn close(_: *mut mjResource) {}
        let encoder = MjpEncoder {
            content_type: c"model/mujoco-rs-encoder".as_ptr(), extension: c".mujocorsencoder".as_ptr(),
            encode: Some(encode), close_resource: Some(close)
        };
        assert!(find_encoder("a.mujocorsencoder", "").is_none());
        // SAFETY: the strings are static, and the callbacks follow the contract.
        unsafe { register_encoder(&encoder) };
        assert!(find_encoder("a.mujocorsencoder", "").is_some());
        assert!(find_encoder("", "model/mujoco-rs-encoder").is_some());
    }

    #[test]
    fn test_mount_provider() {
        let provider = test_provider(c"");
        let mut vfs = MjVfs::new();
        // SAFETY: the provider outlives the VFS, and its callbacks follow the contract.
        unsafe { vfs.mount("mounted", &provider) }.unwrap();
        // SAFETY: as above.
        assert_eq!(unsafe { vfs.mount("mounted", &provider) }, Err(MjVfsError::AlreadyExists));
        let mut resource = MjResource::open("mounted/file", None, Some(&vfs)).unwrap();
        assert_eq!(resource.read().unwrap(), b"abc");
        drop(resource);
        vfs.unmount("mounted").unwrap();
        assert_eq!(vfs.unmount("mounted"), Err(MjVfsError::NotFound));
    }

    /// Verifies that [`load_all_plugin_libraries`] works.
    #[test]
    fn load_all_plugin_libraries_loads_from_directory() {
        let lib_dir = match std::env::var("MUJOCO_DYNAMIC_LINK_DIR") {
            Ok(d) => d,
            Err(_) => return,
        };
        let plugin_dir = std::path::Path::new(&lib_dir)
            .parent()
            .expect("MUJOCO_DYNAMIC_LINK_DIR should have a parent directory")
            .join("bin/mujoco_plugin");

        load_all_plugin_libraries(&plugin_dir, None).expect("plugin dir should load");
    }

    #[test]
    fn load_plugin_library_null_byte_error() {
        let result = load_plugin_library("path\0with\0nulls");
        assert!(matches!(result, Err(MjPluginError::NullBytePath)));
    }

    #[test]
    fn load_all_plugin_libraries_null_byte_error() {
        let result = load_all_plugin_libraries("dir\0null", None);
        assert!(matches!(result, Err(MjPluginError::NullBytePath)));
    }

    #[cfg(unix)]
    #[test]
    fn load_plugin_library_invalid_utf8_error() {
        use std::os::unix::ffi::OsStrExt;
        use std::ffi::OsStr;
        let path = OsStr::from_bytes(&[0xFF, 0xFE]);
        assert!(matches!(
            load_plugin_library(path),
            Err(MjPluginError::InvalidUtf8Path)
        ));
    }

    #[cfg(unix)]
    #[test]
    fn load_all_plugin_libraries_invalid_utf8_error() {
        use std::os::unix::ffi::OsStrExt;
        use std::ffi::OsStr;
        let path = OsStr::from_bytes(&[0xFF, 0xFE]);
        assert!(matches!(
            load_all_plugin_libraries(path, None),
            Err(MjPluginError::InvalidUtf8Path)
        ));
    }
}

