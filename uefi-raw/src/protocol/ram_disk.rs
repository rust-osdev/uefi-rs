// SPDX-License-Identifier: MIT OR Apache-2.0

//! RAM disk protocol, see UEFI 2.11 section 13.17.

use super::device_path::DevicePathProtocol;
use super::device_path::media::RamDiskType;
use crate::{Guid, Status, guid};

/// RAM disk protocol (`EFI_RAM_DISK_PROTOCOL`).
///
/// Note that the functions of this protocol take no `This` parameter.
#[derive(Debug)]
#[repr(C)]
pub struct RamDiskProtocol {
    /// Registers a RAM disk. The caller allocates the RAM disk's memory and
    /// owns it. The returned device path is allocated with `AllocatePool()`
    /// and must be freed by the caller.
    ///
    /// `ram_disk_type` may also point to a vendor-defined GUID.
    pub register: unsafe extern "efiapi" fn(
        ram_disk_base: u64,
        ram_disk_size: u64,
        ram_disk_type: *const RamDiskType,
        parent_device_path: *const DevicePathProtocol,
        device_path: *mut *mut DevicePathProtocol,
    ) -> Status,
    pub unregister: unsafe extern "efiapi" fn(device_path: *const DevicePathProtocol) -> Status,
}

impl RamDiskProtocol {
    pub const GUID: Guid = guid!("ab38a0df-6873-44a9-87e6-d4eb56148449");
}
