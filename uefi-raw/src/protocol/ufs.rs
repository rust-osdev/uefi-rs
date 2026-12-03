// SPDX-License-Identifier: MIT OR Apache-2.0

//! UFS device config protocol, see UEFI 2.11 section 13.20.

use crate::{Boolean, Guid, Status, guid};

/// UFS device config protocol (`EFI_UFS_DEVICE_CONFIG_PROTOCOL`).
///
/// Reads or writes descriptors, flags, and attributes of a UFS device. The
/// `read` parameter selects the direction.
#[derive(Debug)]
#[repr(C)]
pub struct UfsDeviceConfigProtocol {
    pub rw_ufs_descriptor: unsafe extern "efiapi" fn(
        this: *mut Self,
        read: Boolean,
        desc_id: u8,
        index: u8,
        selector: u8,
        descriptor: *mut u8,
        desc_size: *mut u32,
    ) -> Status,
    pub rw_ufs_flag: unsafe extern "efiapi" fn(
        this: *mut Self,
        read: Boolean,
        flag_id: u8,
        flag: *mut u8,
    ) -> Status,
    pub rw_ufs_attribute: unsafe extern "efiapi" fn(
        this: *mut Self,
        read: Boolean,
        attr_id: u8,
        index: u8,
        selector: u8,
        attribute: *mut u8,
        attr_size: *mut u32,
    ) -> Status,
}

impl UfsDeviceConfigProtocol {
    pub const GUID: Guid = guid!("b81bfab0-0eb3-4cf9-8465-7fa986361664");
}
