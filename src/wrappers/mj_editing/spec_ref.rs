//! Borrowed access to a specification that another one owns.
use std::mem::ManuallyDrop;
use std::marker::PhantomData;
use std::ptr::NonNull;
use std::ops::Deref;

use crate::mujoco_c::mjSpec;

use super::MjSpec;

/// Shared borrow of a [`MjSpec`] that another specification owns, such as an attached one.
#[derive(Debug)]
pub struct MjSpecRef<'a> {
    spec: ManuallyDrop<MjSpec>,
    _owner: PhantomData<&'a MjSpec>,
}

impl MjSpecRef<'_> {
    /// Borrows the spec at `ptr`, or returns [`None`] when `ptr` is null.
    ///
    /// # Safety
    /// `ptr` must address a valid spec that stays alive for the lifetime of the result.
    pub(super) unsafe fn from_ffi_ptr(ptr: *mut mjSpec) -> Option<Self> {
        Some(Self { spec: ManuallyDrop::new(MjSpec::from_ffi(NonNull::new(ptr)?)), _owner: PhantomData })
    }
}

impl Deref for MjSpecRef<'_> {
    type Target = MjSpec;

    fn deref(&self) -> &Self::Target {
        &self.spec
    }
}
