// SPDX-License-Identifier: MIT OR Apache-2.0

//! UEFI Platform Initialization (PI) Security and Security2 Architectural Protocols.

use crate::protocol::device_path::DevicePathProtocol;
use crate::{Boolean, Guid, Status, guid};
use core::ffi::c_void;

/// `EFI_SECURITY_ARCH_PROTOCOL` per UEFI PI Specification Volume 2.
#[derive(Debug)]
#[repr(C)]
pub struct SecurityArchProtocol {
    pub file_authentication_state: unsafe extern "efiapi" fn(
        this: *const Self,
        authentication_status: u32,
        file: *const DevicePathProtocol,
    ) -> Status,
}

impl SecurityArchProtocol {
    pub const GUID: Guid = guid!("a46423e3-4617-49f1-b9ff-d1bfa9115839");
}

/// `EFI_SECURITY2_ARCH_PROTOCOL` per UEFI PI Specification Volume 2.
#[derive(Debug)]
#[repr(C)]
pub struct Security2ArchProtocol {
    pub file_authentication: unsafe extern "efiapi" fn(
        this: *const Self,
        file: *const DevicePathProtocol,
        file_buffer: *const c_void,
        file_size: usize,
        boot_policy: Boolean,
    ) -> Status,
}

impl Security2ArchProtocol {
    pub const GUID: Guid = guid!("94ab2f58-1438-4ef1-9152-18941a3a0e68");
}
