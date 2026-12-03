// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::table::runtime;
use crate::{Guid, Handle, Status, guid};

#[derive(Debug)]
#[repr(C)]
pub struct TimestampProtocol {
    pub get_timestamp: unsafe extern "efiapi" fn() -> u64,
    pub get_properties: unsafe extern "efiapi" fn(*mut TimestampProperties) -> Status,
}

impl TimestampProtocol {
    pub const GUID: Guid = guid!("afbfde41-2e6e-4262-ba65-62b9236e5495");
}

/// Properties of the timestamp counter.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct TimestampProperties {
    /// Timestamp counter frequency, in Hz.
    pub frequency: u64,

    /// The maximum value of the timestamp counter before it rolls over. For
    /// example, a 24-bit counter would have an end value of `0xff_ffff`.
    pub end_value: u64,
}

/// Properties of Reset Notification.
#[derive(Debug)]
#[repr(C)]
pub struct ResetNotificationProtocol {
    pub register_reset_notify:
        unsafe extern "efiapi" fn(this: *mut Self, reset_function: ResetSystemFn) -> Status,
    pub unregister_reset_notify:
        unsafe extern "efiapi" fn(this: *mut Self, reset_function: ResetSystemFn) -> Status,
}

impl ResetNotificationProtocol {
    pub const GUID: Guid = guid!("9da34ae0-eaf9-4bbf-8ec3-fd60226c44be");
}

/// Raw reset notification function, to be called if you register it when a ResetSystem() is executed.
pub type ResetSystemFn = unsafe extern "efiapi" fn(
    rt: runtime::ResetType,
    status: Status,
    data_size: usize,
    data: *const u8,
);

/// SMBIOS table structure header (`EFI_SMBIOS_TABLE_HEADER`).
///
/// Packed to 1-byte alignment per EDK2 `SmBios.h` (`#pragma pack(1)`), as
/// SMBIOS structures follow variable-length string sections and may start at
/// odd byte offsets.
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct SmbiosTableHeader {
    pub r#type: u8,
    pub length: u8,
    pub handle: u16,
}

/// `EFI_SMBIOS_PROTOCOL` per UEFI PI Specification Volume 5.
#[derive(Debug)]
#[repr(C)]
pub struct SmbiosProtocol {
    pub add: unsafe extern "efiapi" fn(
        this: *const Self,
        producer_handle: Handle,
        smbios_handle: *mut u16,
        record: *const SmbiosTableHeader,
    ) -> Status,
    pub update_string: unsafe extern "efiapi" fn(
        this: *const Self,
        smbios_handle: *mut u16,
        string_number: *mut usize,
        string: *const u8,
    ) -> Status,
    pub remove: unsafe extern "efiapi" fn(this: *const Self, smbios_handle: u16) -> Status,
    pub get_next: unsafe extern "efiapi" fn(
        this: *const Self,
        smbios_handle: *mut u16,
        r#type: *const u8,
        record: *mut *mut SmbiosTableHeader,
        producer_handle: *mut Handle,
    ) -> Status,
    pub major_version: u8,
    pub minor_version: u8,
}

impl SmbiosProtocol {
    pub const GUID: Guid = guid!("03583ff6-cb36-4940-947e-b9b39f4afaf7");
}

// Compile-time ABI checks verified against EDK2 MdePkg/Include/IndustryStandard/SmBios.h.
const _: () = {
    assert!(size_of::<SmbiosTableHeader>() == 4);
    assert!(align_of::<SmbiosTableHeader>() == 1);
};
