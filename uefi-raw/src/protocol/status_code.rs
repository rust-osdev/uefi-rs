// SPDX-License-Identifier: MIT OR Apache-2.0

//! `EFI_STATUS_CODE_PROTOCOL` per UEFI PI Specification Volume 2.

use crate::{Guid, Status, guid, newtype_enum};

newtype_enum! {
    /// Status code type (`EFI_STATUS_CODE_TYPE`).
    pub enum StatusCodeType: u32 => {
        PROGRESS_CODE = 0x0000_0001,
        ERROR_CODE = 0x0000_0002,
        DEBUG_CODE = 0x0000_0003,
    }
}

/// Status code value (`EFI_STATUS_CODE_VALUE`) encoding class, subclass, and operation.
pub type StatusCodeValue = u32;

pub const STATUS_CODE_DATA_TYPE_STRING_GUID: Guid = guid!("92d11080-496f-4d95-be7e-037488382b0a");
pub const STATUS_CODE_DATA_TYPE_DEBUG_GUID: Guid = guid!("9a4e9246-d553-11d5-87e2-00062945c3b9");

/// Header of optional extended status code data (`EFI_STATUS_CODE_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct StatusCodeData {
    pub header_size: u16,
    pub size: u16,
    pub r#type: Guid,
}

/// `EFI_STATUS_CODE_PROTOCOL` (`d2b2b828-0826-48a7-b3df-983c006024f0`).
#[derive(Debug)]
#[repr(C)]
pub struct StatusCodeProtocol {
    pub report_status_code: unsafe extern "efiapi" fn(
        r#type: StatusCodeType,
        value: StatusCodeValue,
        instance: u32,
        caller_id: *const Guid,
        data: *const StatusCodeData,
    ) -> Status,
}

impl StatusCodeProtocol {
    pub const GUID: Guid = guid!("d2b2b828-0826-48a7-b3df-983c006024f0");
}

// Compile-time ABI checks verified against EDK2 MdePkg/Include/Pi/PiStatusCode.h.
const _: () = {
    use core::mem::offset_of;

    assert!(size_of::<StatusCodeType>() == 4);
    assert!(size_of::<StatusCodeData>() == 20);
    assert!(align_of::<StatusCodeData>() == 4);
    assert!(offset_of!(StatusCodeData, r#type) == 4);
};
