// SPDX-License-Identifier: MIT OR Apache-2.0

//! iSCSI protocols.

use crate::{Guid, Status, guid};
use core::ffi::c_void;

/// iSCSI initiator name protocol, used to get and set the iSCSI initiator
/// name.
///
/// The name is a null-terminated UTF-8 string of at most 224 bytes,
/// including the null terminator. See UEFI 2.11 section 16.2.
#[derive(Debug)]
#[repr(C)]
pub struct IScsiInitiatorNameProtocol {
    pub get: unsafe extern "efiapi" fn(
        this: *const Self,
        buffer_size: *mut usize,
        buffer: *mut c_void,
    ) -> Status,

    pub set: unsafe extern "efiapi" fn(
        this: *mut Self,
        buffer_size: *mut usize,
        buffer: *const c_void,
    ) -> Status,
}

impl IScsiInitiatorNameProtocol {
    pub const GUID: Guid = guid!("59324945-ec44-4c0d-b1cd-9db139df070c");
}
