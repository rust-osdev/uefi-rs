// SPDX-License-Identifier: MIT OR Apache-2.0

//! Tape boot support, see UEFI 2.11 section 13.6.

use crate::{Boolean, Char8, Guid, Status, guid, newtype_enum};
use core::ffi::c_void;

newtype_enum! {
    /// Type of mark to space over in [`TapeIoProtocol::tape_space`].
    pub enum TapeSpaceType: usize => {
        BLOCK = 0,
        FILEMARK = 1,
    }
}

/// Tape I/O protocol (`EFI_TAPE_IO_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct TapeIoProtocol {
    pub tape_read: unsafe extern "efiapi" fn(
        this: *mut Self,
        buffer_size: *mut usize,
        buffer: *mut c_void,
    ) -> Status,
    /// The spec declares `buffer_size` as input only, but the function
    /// updates it with the number of bytes transferred.
    pub tape_write: unsafe extern "efiapi" fn(
        this: *mut Self,
        buffer_size: *mut usize,
        buffer: *const c_void,
    ) -> Status,
    pub tape_rewind: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
    pub tape_space: unsafe extern "efiapi" fn(
        this: *mut Self,
        direction: isize,
        r#type: TapeSpaceType,
    ) -> Status,
    pub tape_write_fm: unsafe extern "efiapi" fn(this: *mut Self, count: usize) -> Status,
    pub tape_reset:
        unsafe extern "efiapi" fn(this: *mut Self, extended_verification: Boolean) -> Status,
}

impl TapeIoProtocol {
    pub const GUID: Guid = guid!("1e93e633-d65a-459e-ab84-93d9ec266d18");
}

/// Boot Tape Header (`EFI_TAPE_HEADER`).
///
/// It must be located within the first 20 blocks of a boot tape. All
/// numeric values are little endian.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct TapeHeader {
    /// Must be [`TapeHeader::SIGNATURE`].
    pub signature: u64,
    /// Must be [`TapeHeader::REVISION`].
    pub revision: u32,
    /// Size of the header in bytes, must be [`TapeHeader::SIZE`].
    pub boot_desc_size: u32,
    pub boot_desc_crc: u32,
    /// Must be [`TapeHeader::TAPE_GUID`].
    pub tape_guid: Guid,
    /// Bootloader or OS specific type GUID.
    pub tape_type: Guid,
    /// GUID that is unique for every boot tape.
    pub tape_unique: Guid,
    /// File number of the bootloader relative to this header.
    pub bl_location: u32,
    /// Bootloader block size in bytes.
    pub bl_blocksize: u32,
    /// Bootloader total size in bytes.
    pub bl_filesize: u32,
    /// OS version (ASCII).
    pub os_version: [Char8; 40],
    /// Application version (ASCII).
    pub app_version: [Char8; 40],
    /// Creation date in UTC (`yyyy-mm-dd` in ASCII).
    pub creation_date: [Char8; 10],
    /// Creation time in UTC (`hh:mm:ss` in ASCII).
    pub creation_time: [Char8; 10],
    /// Computer system name (UTF-8).
    pub system_name: [Char8; 256],
    /// Title or comment (UTF-8).
    pub tape_title: [Char8; 120],
    pub pad: [Char8; 468],
}

impl TapeHeader {
    /// `EFI BOOT` in ASCII.
    pub const SIGNATURE: u64 = 0x544f_4f42_2049_4645;
    pub const REVISION: u32 = 1;
    pub const SIZE: u32 = 1024;
    /// EFI Boot Tape GUID, which is the same for all boot tapes.
    pub const TAPE_GUID: Guid = guid!("8befa29a-3511-4cf7-a2eb-5fe37c3bf55b");
}

// Compile-time ABI checks, derived from the spec's byte offsets.
const _: () = {
    use core::mem::offset_of;

    assert!(size_of::<TapeHeader>() == 1024);
    assert!(offset_of!(TapeHeader, tape_guid) == 20);
    assert!(offset_of!(TapeHeader, bl_location) == 68);
    assert!(offset_of!(TapeHeader, os_version) == 80);
    assert!(offset_of!(TapeHeader, system_name) == 180);
    assert!(offset_of!(TapeHeader, pad) == 556);
};
