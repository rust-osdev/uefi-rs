// SPDX-License-Identifier: MIT OR Apache-2.0

//! NVDIMM label protocol, see UEFI 2.11 section 13.19.

use crate::{Char8, Guid, Status, guid, newtype_enum};
use bitflags::bitflags;

/// NVDIMM label protocol (`EFI_NVDIMM_LABEL_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct NvdimmLabelProtocol {
    pub label_storage_information: unsafe extern "efiapi" fn(
        this: *const Self,
        size_of_label_storage_area: *mut u32,
        max_transfer_length: *mut u32,
    ) -> Status,
    pub label_storage_read: unsafe extern "efiapi" fn(
        this: *const Self,
        offset: u32,
        transfer_length: u32,
        label_data: *mut u8,
    ) -> Status,
    pub label_storage_write: unsafe extern "efiapi" fn(
        this: *mut Self,
        offset: u32,
        transfer_length: u32,
        label_data: *const u8,
    ) -> Status,
}

impl NvdimmLabelProtocol {
    pub const GUID: Guid = guid!("d40b6b80-97d5-4282-bb1d-223a16918058");
}

/// Index Block of a Label Storage Area (`EFI_NVDIMM_LABEL_INDEX_BLOCK`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct NvdimmLabelIndexBlock {
    pub sig: [Char8; 16],
    /// Must be zero.
    pub flags: [u8; 3],
    /// Size of each label is `128 << label_size` bytes.
    pub label_size: u8,
    /// Sequence number in the two least significant bits.
    pub seq: u32,
    pub my_off: u64,
    /// Size of this Index Block, a multiple of [`Self::ALIGN`].
    pub my_size: u64,
    pub other_off: u64,
    pub label_off: u64,
    pub n_slot: u32,
    pub major: u16,
    pub minor: u16,
    /// Fletcher64 checksum of this Index Block.
    pub checksum: u64,
    /// Flexible bitmask of label slots, a set bit marks a free slot.
    pub free: [u8; 0],
}

impl NvdimmLabelIndexBlock {
    /// Alignment and size granularity of an Index Block in bytes.
    pub const ALIGN: u64 = 256;
}

bitflags! {
    /// Flags of an [`NvdimmLabel`].
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    #[repr(transparent)]
    pub struct NvdimmLabelFlags: u32 {
        const RO_LABEL = 0x0000_0001;
        const LOCAL = 0x0000_0002;
        /// `spa_location_cookie` must match the NFIT SPA Range Structure.
        const SPA_COOKIE_BOUND = 0x0000_0010;
    }
}

newtype_enum! {
    /// Address abstraction mechanism of an [`NvdimmLabel`].
    pub enum NvdimmLabelAddressAbstraction: Guid => {
        NONE = guid!("00000000-0000-0000-0000-000000000000"),
        /// `EFI_BTT_ABSTRACTION_GUID`.
        BTT = guid!("18633bfc-1735-4217-8ac9-17239282d3f8"),
    }
}

/// Namespace label (`EFI_NVDIMM_LABEL`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct NvdimmLabel {
    pub uuid: Guid,
    pub name: [Char8; 64],
    pub flags: NvdimmLabelFlags,
    pub n_label: u16,
    pub position: u16,
    pub set_cookie: u64,
    pub lba_size: u64,
    /// DIMM Physical Address.
    pub dpa: u64,
    pub raw_size: u64,
    pub slot: u32,
    pub alignment: u8,
    pub reserved: [u8; 3],
    /// Address Range Type GUID as defined in the ACPI NFIT.
    pub type_guid: Guid,
    pub address_abstraction_guid: NvdimmLabelAddressAbstraction,
    pub spa_location_cookie: u64,
    pub reserved1: [u8; 80],
    /// Fletcher64 checksum of this label.
    pub checksum: u64,
}

/// Entry of an [`NvdimmLabelSetCookieInfo`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct NvdimmLabelSetCookieMap {
    pub region_offset: u64,
    pub serial_number: u32,
    pub vendor_id: u16,
    pub manufacturing_date: u16,
    pub manufacturing_location: u8,
    pub reserved: [u8; 31],
}

/// Input of the [`NvdimmLabel::set_cookie`] calculation.
#[derive(Debug)]
#[repr(C)]
pub struct NvdimmLabelSetCookieInfo {
    /// Flexible array with one entry per NVDIMM in the interleave set.
    pub mapping: [NvdimmLabelSetCookieMap; 0],
}

// Compile-time ABI checks, derived from the C definitions.
const _: () = {
    use core::mem::offset_of;

    assert!(size_of::<NvdimmLabelIndexBlock>() == 72);
    assert!(offset_of!(NvdimmLabelIndexBlock, seq) == 20);
    assert!(offset_of!(NvdimmLabelIndexBlock, checksum) == 64);
    assert!(size_of::<NvdimmLabel>() == 256);
    assert!(offset_of!(NvdimmLabel, set_cookie) == 88);
    assert!(offset_of!(NvdimmLabel, type_guid) == 128);
    assert!(offset_of!(NvdimmLabel, checksum) == 248);
    assert!(size_of::<NvdimmLabelSetCookieMap>() == 48);
};
