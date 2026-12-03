// SPDX-License-Identifier: MIT OR Apache-2.0

//! SD/eMMC pass thru protocol, see UEFI 2.11 section 13.16.

use super::device_path::DevicePathProtocol;
use crate::{Event, Guid, Status, guid, newtype_enum};
use core::ffi::c_void;

newtype_enum! {
    /// Corresponds to `EFI_SD_MMC_COMMAND_TYPE`.
    #[derive(Default)]
    pub enum SdMmcCommandType: i32 => {
        /// Broadcast command, no response.
        BC = 0,
        /// Broadcast command with response.
        BCR = 1,
        /// Addressed (point-to-point) command.
        AC = 2,
        /// Addressed (point-to-point) data transfer command.
        ADTC = 3,
    }
}

newtype_enum! {
    /// Corresponds to `EFI_SD_MMC_RESPONSE_TYPE`.
    #[derive(Default)]
    pub enum SdMmcResponseType: i32 => {
        R1 = 0,
        R1B = 1,
        R2 = 2,
        R3 = 3,
        R4 = 4,
        R5 = 5,
        R5B = 6,
        R6 = 7,
        R7 = 8,
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct SdMmcCommandBlock {
    pub command_index: u16,
    pub command_argument: u32,
    pub command_type: SdMmcCommandType,
    pub response_type: SdMmcResponseType,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct SdMmcStatusBlock {
    pub resp0: u32,
    pub resp1: u32,
    pub resp2: u32,
    pub resp3: u32,
}

/// SD/eMMC command packet (`EFI_SD_MMC_PASS_THRU_COMMAND_PACKET`).
///
/// The field order follows EDK2. The spec lists `timeout` after the two
/// block pointers, but EDK2 and existing firmware put it first.
#[derive(Debug)]
#[repr(C)]
pub struct SdMmcPassThruCommandPacket {
    /// Timeout in 100 ns units. Zero means to wait indefinitely.
    pub timeout: u64,
    pub sd_mmc_cmd_blk: *const SdMmcCommandBlock,
    pub sd_mmc_status_blk: *mut SdMmcStatusBlock,
    pub in_data_buffer: *mut c_void,
    pub out_data_buffer: *const c_void,
    pub in_transfer_length: u32,
    pub out_transfer_length: u32,
    pub transaction_status: Status,
}

/// SD/eMMC pass thru protocol (`EFI_SD_MMC_PASS_THRU_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct SdMmcPassThruProtocol {
    /// Alignment requirement for data buffers.
    ///
    /// The spec declares this field as `UINTN`, but EDK2 uses `UINT32`.
    /// Both result in the same offsets of the following fields.
    pub io_align: u32,
    pub pass_thru: unsafe extern "efiapi" fn(
        this: *mut Self,
        slot: u8,
        packet: *mut SdMmcPassThruCommandPacket,
        event: Event,
    ) -> Status,
    pub get_next_slot: unsafe extern "efiapi" fn(this: *const Self, slot: *mut u8) -> Status,
    pub build_device_path: unsafe extern "efiapi" fn(
        this: *const Self,
        slot: u8,
        device_path: *mut *mut DevicePathProtocol,
    ) -> Status,
    pub get_slot_number: unsafe extern "efiapi" fn(
        this: *const Self,
        device_path: *const DevicePathProtocol,
        slot: *mut u8,
    ) -> Status,
    pub reset_device: unsafe extern "efiapi" fn(this: *mut Self, slot: u8) -> Status,
}

impl SdMmcPassThruProtocol {
    pub const GUID: Guid = guid!("716ef0d9-ff83-4f69-81e9-518bd39a8e70");
}

// Compile-time ABI checks, derived from the C definitions.
const _: () = {
    assert!(size_of::<SdMmcCommandBlock>() == 16);
    assert!(size_of::<SdMmcStatusBlock>() == 16);
};
