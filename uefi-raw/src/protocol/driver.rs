// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::protocol::device_path::DevicePathProtocol;
use crate::{Char8, Char16, Guid, Handle, Status, guid, newtype_enum};

#[derive(Debug)]
#[repr(C)]
pub struct DriverBindingProtocol {
    pub supported: unsafe extern "efiapi" fn(
        this: *const Self,
        controller_handle: Handle,
        remaining_device_path: *const DevicePathProtocol,
    ) -> Status,
    pub start: unsafe extern "efiapi" fn(
        this: *const Self,
        controller_handle: Handle,
        remaining_device_path: *const DevicePathProtocol,
    ) -> Status,
    pub stop: unsafe extern "efiapi" fn(
        this: *const Self,
        controller_handle: Handle,
        number_of_children: usize,
        child_handle_buffer: *const Handle,
    ) -> Status,
    pub version: u32,
    pub image_handle: Handle,
    pub driver_binding_handle: Handle,
}

impl DriverBindingProtocol {
    pub const GUID: Guid = guid!("18a031ab-b443-4d1a-a5c0-0c09261e9f71");
}

/// Lets the platform override the drivers that `ConnectController()` matches
/// to a controller.
///
/// Drivers returned by this protocol have the highest precedence. See UEFI
/// 2.11 section 11.2.
#[derive(Debug)]
#[repr(C)]
pub struct PlatformDriverOverrideProtocol {
    /// Returns the next override driver image handle for a controller. Pass a
    /// null handle to get the first one.
    pub get_driver: unsafe extern "efiapi" fn(
        this: *const Self,
        controller_handle: Handle,
        driver_image_handle: *mut Handle,
    ) -> Status,

    /// Returns the next override driver device path for a controller. Pass a
    /// pointer to null to get the first one.
    pub get_driver_path: unsafe extern "efiapi" fn(
        this: *const Self,
        controller_handle: Handle,
        driver_image_path: *mut *const DevicePathProtocol,
    ) -> Status,

    /// Associates the image handle of a loaded driver with a device path that
    /// `get_driver_path` returned.
    pub driver_loaded: unsafe extern "efiapi" fn(
        this: *mut Self,
        controller_handle: Handle,
        driver_image_path: *const DevicePathProtocol,
        driver_image_handle: Handle,
    ) -> Status,
}

impl PlatformDriverOverrideProtocol {
    pub const GUID: Guid = guid!("6b30c738-a391-11d4-9a3b-0090273fc14d");
}

/// Lets a bus driver override the drivers that `ConnectController()` matches
/// to a child controller.
///
/// Drivers returned by this protocol have a lower precedence than those of
/// [`PlatformDriverOverrideProtocol`]. See UEFI 2.11 section 11.3.
#[derive(Debug)]
#[repr(C)]
pub struct BusSpecificDriverOverrideProtocol {
    /// Returns the next override driver image handle. Pass a null handle to
    /// get the first one.
    pub get_driver:
        unsafe extern "efiapi" fn(this: *const Self, driver_image_handle: *mut Handle) -> Status,
}

impl BusSpecificDriverOverrideProtocol {
    pub const GUID: Guid = guid!("3bc1b285-8a15-4a82-aabf-4d7d13fb3265");
}

newtype_enum! {
    /// Type of diagnostics to run with [`DriverDiagnostics2Protocol`].
    pub enum DriverDiagnosticType: i32 => {
        /// Standard diagnostics. Every implementation must support this type.
        STANDARD      = 0,
        /// Diagnostics that may take an extended amount of time.
        EXTENDED      = 1,
        /// Diagnostics for a manufacturing and test environment.
        MANUFACTURING = 2,
        /// Cancels diagnostics that are still running after a previous call
        /// returned `NOT_READY`.
        CANCEL        = 3,
        MAXIMUM       = 4,
    }
}

/// Runs diagnostics on a controller that a driver manages.
///
/// See UEFI 2.11 section 11.4.
#[derive(Debug)]
#[repr(C)]
pub struct DriverDiagnostics2Protocol {
    /// Runs diagnostics on a controller.
    ///
    /// On return, `buffer` holds a null-terminated string followed by data
    /// whose format `error_type` defines. The caller must free `buffer` with
    /// `FreePool()`.
    pub run_diagnostics: unsafe extern "efiapi" fn(
        this: *const Self,
        controller_handle: Handle,
        child_handle: Handle,
        diagnostic_type: DriverDiagnosticType,
        language: *const Char8,
        error_type: *mut *const Guid,
        buffer_size: *mut usize,
        buffer: *mut *mut Char16,
    ) -> Status,

    /// Null-terminated ASCII string of supported RFC 4646 language codes.
    pub supported_languages: *const Char8,
}

impl DriverDiagnostics2Protocol {
    pub const GUID: Guid = guid!("4d330321-025f-4aac-90d8-5ed900173b63");
}

#[derive(Debug)]
#[repr(C)]
pub struct ComponentName2Protocol {
    pub get_driver_name: unsafe extern "efiapi" fn(
        this: *const Self,
        language: *const u8,
        driver_name: *mut *const u16,
    ) -> Status,
    pub get_controller_name: unsafe extern "efiapi" fn(
        this: *const Self,
        controller_handle: Handle,
        child_handle: Handle,
        language: *const u8,
        controller_name: *mut *const u16,
    ) -> Status,
    pub supported_languages: *const u8,
}

impl ComponentName2Protocol {
    pub const GUID: Guid = guid!("6a7a5cff-e8d9-4f70-bada-75ab3025ce14");

    /// GUID of the original `EFI_COMPONENT_NAME_PROTOCOL`. This protocol was
    /// deprecated in UEFI 2.1 in favor of the new
    /// `EFI_COMPONENT_NAME2_PROTOCOL`. The two protocols are identical
    /// except the encoding of supported languages changed from ISO 639-2 to RFC
    /// 4646.
    pub const DEPRECATED_COMPONENT_NAME_GUID: Guid = guid!("107a772c-d5e1-11d4-9a46-0090273fc14d");
}

#[derive(Debug)]
#[repr(C)]
pub struct ServiceBindingProtocol {
    pub create_child:
        unsafe extern "efiapi" fn(this: *mut Self, child_handle: *mut Handle) -> Status,
    pub destroy_child: unsafe extern "efiapi" fn(this: *mut Self, child_handle: Handle) -> Status,
}
