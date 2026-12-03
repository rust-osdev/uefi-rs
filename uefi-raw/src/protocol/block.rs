// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::{Boolean, Event, Guid, Status, guid};
use core::ffi::c_void;

/// Logical block address.
pub type Lba = u64;

/// Media information structure
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct BlockIoMedia {
    pub media_id: u32,
    pub removable_media: Boolean,
    pub media_present: Boolean,
    pub logical_partition: Boolean,
    pub read_only: Boolean,
    pub write_caching: Boolean,
    pub block_size: u32,
    pub io_align: u32,
    pub last_block: Lba,

    // Added in revision 2.
    pub lowest_aligned_lba: Lba,
    pub logical_blocks_per_physical_block: u32,

    // Added in revision 3.
    pub optimal_transfer_length_granularity: u32,
}

#[derive(Debug)]
#[repr(C)]
pub struct BlockIoProtocol {
    pub revision: u64,
    pub media: *mut BlockIoMedia,
    pub reset: unsafe extern "efiapi" fn(this: *mut Self, extended_verification: Boolean) -> Status,
    pub read_blocks: unsafe extern "efiapi" fn(
        this: *const Self,
        media_id: u32,
        lba: Lba,
        buffer_size: usize,
        buffer: *mut c_void,
    ) -> Status,
    pub write_blocks: unsafe extern "efiapi" fn(
        this: *mut Self,
        media_id: u32,
        lba: Lba,
        buffer_size: usize,
        buffer: *const c_void,
    ) -> Status,
    pub flush_blocks: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
}

impl BlockIoProtocol {
    pub const GUID: Guid = guid!("964e5b21-6459-11d2-8e39-00a0c969723b");

    // Revision 1 is only indirectly defined in the spec, but present in edk2.
    /// EFI_BLOCK_IO_PROTOCOL_REVISION
    pub const REVISION: u64 = 0x0001_0000;
    /// EFI_BLOCK_IO_PROTOCOL_REVISION2
    pub const REVISION_2: u64 = 0x0002_0001;
    /// EFI_BLOCK_IO_PROTOCOL_REVISION3
    pub const REVISION_3: u64 = (2 << 16) | 31;
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct BlockIo2Token {
    pub event: Event,
    pub transaction_status: Status,
}

#[derive(Debug)]
#[repr(C)]
pub struct BlockIo2Protocol {
    pub media: *mut BlockIoMedia,
    pub reset: unsafe extern "efiapi" fn(this: *mut Self, extended_verification: Boolean) -> Status,
    pub read_blocks_ex: unsafe extern "efiapi" fn(
        this: *const Self,
        media_id: u32,
        lba: Lba,
        token: *mut BlockIo2Token,
        buffer_size: usize,
        buffer: *mut c_void,
    ) -> Status,
    pub write_blocks_ex: unsafe extern "efiapi" fn(
        this: *mut Self,
        media_id: u32,
        lba: Lba,
        token: *mut BlockIo2Token,
        buffer_size: usize,
        buffer: *const c_void,
    ) -> Status,
    pub flush_blocks_ex:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut BlockIo2Token) -> Status,
}

impl BlockIo2Protocol {
    pub const GUID: Guid = guid!("a77b2472-e282-4e9f-a245-c2c0e27bbcc1");
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct EraseBlockToken {
    /// If null, blocking I/O is performed. Otherwise, non-blocking I/O is
    /// performed if supported, and the event is signaled when the erase
    /// request is completed.
    pub event: Event,
    pub transaction_status: Status,
}

/// Erase Block protocol (`EFI_ERASE_BLOCK_PROTOCOL`), see UEFI 2.11
/// section 13.12.
///
/// This optional protocol is installed on the same handle as the
/// [`BlockIoProtocol`] or [`BlockIo2Protocol`].
#[derive(Debug)]
#[repr(C)]
pub struct EraseBlockProtocol {
    pub revision: u64,
    /// Erase length granularity as a number of logical blocks.
    pub erase_length_granularity: u32,
    pub erase_blocks: unsafe extern "efiapi" fn(
        this: *mut Self,
        media_id: u32,
        lba: Lba,
        token: *mut EraseBlockToken,
        size: usize,
    ) -> Status,
}

impl EraseBlockProtocol {
    pub const GUID: Guid = guid!("95a9a93e-a86e-4926-aaef-9918e772d987");
    /// EFI_ERASE_BLOCK_PROTOCOL_REVISION
    pub const REVISION: u64 = (2 << 16) | 60;
}
