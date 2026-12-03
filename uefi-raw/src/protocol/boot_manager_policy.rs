// SPDX-License-Identifier: MIT OR Apache-2.0

//! Boot Manager Policy protocol.

use super::device_path::DevicePathProtocol;
use crate::{Boolean, Guid, Status, guid};

/// Boot Manager Policy protocol (`EFI_BOOT_MANAGER_POLICY_PROTOCOL`,
/// spec 3.2).
///
/// Lets applications request the boot manager to connect devices using
/// platform policy.
#[derive(Debug)]
#[repr(C)]
pub struct BootManagerPolicyProtocol {
    pub revision: u64,

    /// If `device_path` is null, all controllers are connected and
    /// `recursive` is ignored.
    pub connect_device_path: unsafe extern "efiapi" fn(
        this: *mut Self,
        device_path: *const DevicePathProtocol,
        recursive: Boolean,
    ) -> Status,

    /// `class` is one of the `*_GUID` constants of this type, or a platform
    /// specific GUID.
    pub connect_device_class:
        unsafe extern "efiapi" fn(this: *mut Self, class: *const Guid) -> Status,
}

impl BootManagerPolicyProtocol {
    pub const GUID: Guid = guid!("fedf8e0c-e147-11e3-9903-b8e8562cbafa");

    pub const REVISION: u64 = 0x00010000;

    /// Device class of consoles.
    pub const CONSOLE_GUID: Guid = guid!("cab0e94c-e15f-11e3-918d-b8e8562cbafa");

    /// Device class of network controllers for UEFI general purpose network
    /// applications.
    pub const NETWORK_GUID: Guid = guid!("d04159dc-e15f-11e3-b261-b8e8562cbafa");

    /// Device class of discoverable storage devices.
    pub const STORAGE_GUID: Guid = guid!("cd68fe79-d3cb-436e-a850-f443c88cfb49");

    /// Connect all UEFI drivers.
    pub const CONNECT_ALL_GUID: Guid = guid!("113b2126-fc8a-11e3-bd6c-b8e8562cbafa");
}
