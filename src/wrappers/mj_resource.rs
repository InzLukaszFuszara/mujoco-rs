//! Resources: named data that a provider, a virtual file system or the disk supplies.
use std::ffi::{CStr, CString, c_char, c_int};
use std::ptr::{self, NonNull};
use std::marker::PhantomData;
use std::cmp::Ordering;
use std::path::Path;
use std::{slice, str};

use crate::util::{ERROR_BUF_LEN, string_from_c};
use crate::error::MjResourceError;
use crate::mujoco_c::*;

use super::mj_editing::MjSpec;
use super::mj_auxiliary::MjVfs;

/// Open resource. It closes when it drops. Wraps [`mjResource`].
#[derive(Debug)]
pub struct MjResource<'vfs> {
    ffi: NonNull<mjResource>,
    _vfs: PhantomData<&'vfs MjVfs>,
}

impl<'vfs> MjResource<'vfs> {
    /// Opens the resource `name`. A name without the prefix of a registered provider refers to
    /// `vfs`, or to the disk. A relative `name` starts at `directory`.
    /// Wraps [`mju_openResource`].
    ///
    /// # Errors
    /// - [`MjResourceError::InvalidUtf8Path`] if a path contains invalid UTF-8.
    /// - [`MjResourceError::OpenFailed`] if MuJoCo cannot open the resource.
    ///
    /// # Panics
    /// When a path contains '\0' characters, a panic occurs.
    pub fn open<T: AsRef<Path>>(name: T, directory: Option<&Path>, vfs: Option<&'vfs MjVfs>)
        -> Result<Self, MjResourceError>
    {
        let c_name = c_path(name.as_ref())?;
        let c_directory = directory.map(c_path).transpose()?;
        let mut error = [0; ERROR_BUF_LEN];
        // SAFETY: all strings are valid, and the VFS outlives the resource.
        let resource = unsafe { mju_openResource(
            c_directory.as_ref().map_or(ptr::null(), |x| x.as_ptr()), c_name.as_ptr(),
            vfs_pointer(vfs), error.as_mut_ptr(), error.len()
        ) };
        NonNull::new(resource)
            .map(|ffi| Self { ffi, _vfs: PhantomData })
            .ok_or_else(|| MjResourceError::OpenFailed(error_text(&error)))
    }

    /// Returns the wrapped FFI struct.
    pub fn ffi(&self) -> &mjResource {
        // SAFETY: the resource stays open until the drop.
        unsafe { self.ffi.as_ref() }
    }

    /// Reads all bytes of the resource. Wraps [`mju_readResource`].
    ///
    /// # Errors
    /// Returns [`MjResourceError::ReadFailed`] if the provider reports an error.
    pub fn read(&mut self) -> Result<&[u8], MjResourceError> {
        let mut buffer = ptr::null();
        // SAFETY: the resource is open.
        let length = unsafe { mju_readResource(self.ffi.as_ptr(), &mut buffer) };
        let length = usize::try_from(length).map_err(|_| MjResourceError::ReadFailed(length))?;
        if buffer.is_null() || length == 0 {
            return Ok(&[]);
        }
        // SAFETY: the buffer holds `length` bytes and lives until the next use of the resource.
        Ok(unsafe { slice::from_raw_parts(buffer.cast(), length) })
    }

    /// Full name of the resource. On Windows, MuJoCo can change the path separators.
    ///
    /// # Panics
    /// Panics if the name is not valid UTF-8.
    pub fn name(&self) -> &str {
        // SAFETY: MuJoCo sets the name of an open resource.
        unsafe { CStr::from_ptr(self.ffi().name) }.to_str().unwrap()
    }

    /// Directory part of the name, with the separator at the end.
    /// Wraps [`mju_getResourceDir`].
    ///
    /// # Panics
    /// Panics if the directory is not valid UTF-8.
    pub fn directory(&self) -> &str {
        let (mut directory, mut length): (_, c_int) = (ptr::null(), 0);
        // SAFETY: the resource is open, and C only reads it.
        unsafe { mju_getResourceDir(self.ffi.as_ptr(), &mut directory, &mut length) };
        if directory.is_null() || length <= 0 {
            return "";
        }
        // SAFETY: the directory is a prefix of the name, which lives as long as the resource.
        str::from_utf8(unsafe { slice::from_raw_parts(directory.cast(), length as usize) }).unwrap()
    }

    /// Timestamp of the resource. The provider defines its format.
    pub fn timestamp(&self) -> String {
        // SAFETY: MuJoCo terminates the timestamp.
        unsafe { string_from_c(self.ffi().timestamp.as_ptr()) }
    }

    /// Compares the timestamp of the resource with `timestamp`: greater when the resource is
    /// newer. Wraps [`mju_isModifiedResource`].
    ///
    /// # Panics
    /// When the `timestamp` contains '\0' characters, a panic occurs.
    pub fn compare_timestamp(&self, timestamp: &str) -> Ordering {
        let c_timestamp = CString::new(timestamp).unwrap();
        // SAFETY: the resource and the string are valid.
        unsafe { mju_isModifiedResource(self.ffi.as_ptr(), c_timestamp.as_ptr()) }.cmp(&0)
    }

    /// Decodes the resource to a specification with the registered decoder for `content_type`, or
    /// for the extension of the name when `content_type` is empty. Wraps [`mju_decodeResource`].
    ///
    /// # Errors
    /// Returns [`MjResourceError::DecodeFailed`] if no decoder matches or the decoder fails.
    ///
    /// # Panics
    /// When the `content_type` contains '\0' characters, a panic occurs.
    pub fn decode(&mut self, content_type: &str, vfs: Option<&MjVfs>) -> Result<MjSpec, MjResourceError> {
        let c_content_type = CString::new(content_type).unwrap();
        let mut error = [0; ERROR_BUF_LEN];
        // SAFETY: all pointers are valid, and the caller owns the returned spec.
        let spec = unsafe { mju_decodeResource(
            self.ffi.as_ptr(), c_content_type.as_ptr(), vfs_pointer(vfs),
            error.as_mut_ptr(), error.len() as c_int
        ) };
        NonNull::new(spec)
            .map(MjSpec::from_ffi)
            .ok_or_else(|| MjResourceError::DecodeFailed(error_text(&error)))
    }
}

/// Wraps [`mju_closeResource`].
impl Drop for MjResource<'_> {
    fn drop(&mut self) {
        // SAFETY: the resource is open and closes exactly once.
        unsafe { mju_closeResource(self.ffi.as_ptr()) }
    }
}

/// Writes `data` to the resource `name` through its provider and returns the number of written
/// bytes. Wraps [`mju_writeResource`].
///
/// # Errors
/// - [`MjResourceError::InvalidUtf8Path`] if `name` contains invalid UTF-8.
/// - [`MjResourceError::WriteFailed`] if MuJoCo cannot write the resource.
///
/// # Panics
/// When the `name` contains '\0' characters, a panic occurs.
pub fn write_resource<T: AsRef<Path>>(name: T, data: &[u8], vfs: Option<&MjVfs>) -> Result<usize, MjResourceError> {
    let c_name = c_path(name.as_ref())?;
    let mut error = [0; ERROR_BUF_LEN];
    // SAFETY: all pointers are valid, and a slice never exceeds isize::MAX bytes.
    let written = unsafe { mju_writeResource(
        c_name.as_ptr(), data.as_ptr().cast(), data.len() as mjtSize, vfs_pointer(vfs),
        error.as_mut_ptr(), error.len()
    ) };
    usize::try_from(written).map_err(|_| MjResourceError::WriteFailed(error_text(&error)))
}

/// Converts a path to a C string.
fn c_path(path: &Path) -> Result<CString, MjResourceError> {
    Ok(CString::new(path.to_str().ok_or(MjResourceError::InvalidUtf8Path)?).unwrap())
}

/// Copies the message that MuJoCo wrote to a zeroed error buffer.
fn error_text(error: &[c_char; ERROR_BUF_LEN]) -> String {
    // SAFETY: the buffer started as zeros, and MuJoCo terminates what it writes.
    unsafe { string_from_c(error.as_ptr()) }
}

/// Returns the pointer that C expects for an optional VFS.
fn vfs_pointer(vfs: Option<&MjVfs>) -> *const mjVFS {
    vfs.map_or(ptr::null(), |vfs| vfs.ffi())
}

#[cfg(test)]
mod tests {
    use crate::wrappers::mj_plugin::{MjpDecoder, find_decoder, register_decoder};
    use std::env::temp_dir;
    use std::fs;
    use super::*;

    #[test]
    fn test_write_and_read_from_disk() {
        let name = format!("mujoco_rs_resource_{}.txt", std::process::id());
        let path = temp_dir().join(name);
        assert_eq!(write_resource(&path, b"hello", None).unwrap(), 5);

        let mut resource = MjResource::open(&path, None, None).unwrap();
        assert_eq!(resource.read().unwrap(), b"hello");
        // Paths compare equal on Windows with either separator.
        assert_eq!(Path::new(resource.name()), path);
        assert_eq!(Path::new(resource.directory()), path.parent().unwrap());
        assert!(resource.directory().ends_with(['/', '\\']));
        assert_eq!(resource.compare_timestamp(&resource.timestamp()), Ordering::Equal);
        assert_ne!(resource.compare_timestamp(""), Ordering::Equal);
        drop(resource);
        fs::remove_file(&path).unwrap();

        assert!(matches!(MjResource::open(&path, None, None), Err(MjResourceError::OpenFailed(m)) if !m.is_empty()));
        let missing = temp_dir().join("mujoco_rs_no_such_directory/a.txt");
        assert!(matches!(write_resource(missing, b"x", None), Err(MjResourceError::WriteFailed(_))));
    }

    #[test]
    fn test_read_from_vfs() {
        let mut vfs = MjVfs::new();
        vfs.add_from_buffer("data.bin", &[1, 0, 2]).unwrap();
        let mut resource = MjResource::open("data.bin", None, Some(&vfs)).unwrap();
        assert_eq!(resource.read().unwrap(), [1, 0, 2]);
    }

    /// Accepts each resource that MuJoCo offers to this decoder.
    unsafe extern "C" fn can_decode(_: *const mjResource) -> c_int {
        1
    }

    /// Creates an empty spec whose model name is the content of the resource.
    unsafe extern "C" fn decode(resource: *mut mjResource, _: *const mjVFS, _: *mut c_char, _: c_int) -> *mut mjSpec {
        let mut bytes = ptr::null();
        // SAFETY: MuJoCo passes an open resource, and the test content ends with a NUL byte.
        unsafe {
            mju_readResource(resource, &mut bytes);
            let spec = mj_makeSpec();
            mjs_setString((*spec).modelname, bytes.cast());
            spec
        }
    }

    #[test]
    fn test_decode() {
        let mut vfs = MjVfs::new();
        vfs.add_from_buffer("a.mujocorsname", b"decoded\0").unwrap();
        let mut resource = MjResource::open("a.mujocorsname", None, Some(&vfs)).unwrap();
        assert!(matches!(resource.decode("", None), Err(MjResourceError::DecodeFailed(m)) if !m.is_empty()));
        assert!(find_decoder(&resource, "").is_none());

        let decoder = MjpDecoder {
            content_type: c"model/mujoco-rs-name".as_ptr(),
            extension: c".mujocorsname".as_ptr(),
            can_decode: Some(can_decode),
            decode: Some(decode),
        };
        // SAFETY: the strings are static, and the callbacks follow the contract.
        unsafe { register_decoder(&decoder) };
        assert!(find_decoder(&resource, "").is_some());
        assert_eq!(resource.decode("", None).unwrap().modelname(), "decoded");
    }
}
