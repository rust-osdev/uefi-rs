// SPDX-License-Identifier: MIT OR Apache-2.0

//! NVDIMM label protocol, see UEFI 2.11 section 13.19, and the Block
//! Translation Table (BTT) layout, see UEFI 2.11 section 6.

use crate::{Char8, Guid, Status, guid, newtype_enum};
use bitflags::bitflags;

/// NVDIMM label protocol (`EFI_NVDIMM_LABEL_PROTOCOL`).
///
/// Provides access to the Label Storage Area of an NVDIMM.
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
///
/// A Label Storage Area starts with two Index Blocks, followed by the label
/// slots.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct NvdimmLabelIndexBlock {
    pub sig: [Char8; 16],
    /// No flags are defined, must be zero.
    pub flags: [u8; 3],
    /// Size of each label is `128 << label_size` bytes.
    pub label_size: u8,
    /// Sequence number, only the two least significant bits are used.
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
    /// Bitmask of free label slots, a set bit means that the slot is free.
    ///
    /// Note that this field is actually a variable-length array. In order to
    /// avoid making this struct a DST, the field is represented as a
    /// zero-length array here.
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
        /// The namespace is read-only.
        const RO_LABEL = 0x0000_0001;
        /// The namespace is a local namespace.
        const LOCAL = 0x0000_0002;
        /// `spa_location_cookie` must match the value of the NFIT SPA Range
        /// Structure.
        const SPA_COOKIE_BOUND = 0x0000_0010;
    }
}

newtype_enum! {
    /// Address abstraction mechanism of a namespace, see
    /// [`NvdimmLabel::address_abstraction_guid`].
    pub enum NvdimmLabelAddressAbstraction: Guid => {
        /// No address abstraction mechanism is used.
        NONE = guid!("00000000-0000-0000-0000-000000000000"),
        /// Block Translation Table (`EFI_BTT_ABSTRACTION_GUID`), see UEFI
        /// 2.11 section 6.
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

/// Entry of an [`NvdimmLabelSetCookieInfo`]
/// (`EFI_NVDIMM_LABEL_SET_COOKIE_MAP`).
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

/// Input of the `set_cookie` calculation of an [`NvdimmLabel`]
/// (`EFI_NVDIMM_LABEL_SET_COOKIE_INFO`).
#[derive(Debug)]
#[repr(C)]
pub struct NvdimmLabelSetCookieInfo {
    /// One entry per NVDIMM in the interleave set.
    ///
    /// Note that this field is actually a variable-length array. In order to
    /// avoid making this struct a DST, the field is represented as a
    /// zero-length array here.
    pub mapping: [NvdimmLabelSetCookieMap; 0],
}

bitflags! {
    /// Flags of a [`BttInfoBlock`].
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    #[repr(transparent)]
    pub struct BttInfoBlockFlags: u32 {
        /// The BTT arena is in the error state.
        const ERROR = 0x0000_0001;
    }
}

/// Info block of a Block Translation Table (BTT) arena
/// (`EFI_BTT_INFO_BLOCK`), see UEFI 2.11 section 6.2.1.
///
/// Each arena starts with a primary info block and ends with a backup copy.
/// All `*_off` fields are relative to the start of the arena.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct BttInfoBlock {
    pub sig: [Char8; 16],
    pub uuid: Guid,
    /// UUID of the containing namespace.
    pub parent_uuid: Guid,
    pub flags: BttInfoBlockFlags,
    pub major: u16,
    pub minor: u16,
    pub external_lba_size: u32,
    pub external_n_lba: u32,
    pub internal_lba_size: u32,
    pub internal_n_lba: u32,
    pub n_free: u32,
    pub info_size: u32,
    /// Offset of the next arena, or zero if no arena follows.
    pub next_off: u64,
    pub data_off: u64,
    pub map_off: u64,
    pub flog_off: u64,
    pub info_off: u64,
    pub unused: [Char8; 3968],
    /// Fletcher64 checksum of this info block.
    pub checksum: u64,
}

impl BttInfoBlock {
    /// Alignment of all BTT structures in bytes.
    pub const ALIGNMENT: u64 = 4096;
    pub const MAJOR_VERSION: u16 = 2;
    pub const MINOR_VERSION: u16 = 0;
}

bitflags! {
    /// Entry of the BTT map (`EFI_BTT_MAP_ENTRY`), see UEFI 2.11 section
    /// 6.2.2.
    ///
    /// If both or none of [`ERROR`] and [`ZERO`] are set, the entry is a
    /// normal mapping. If none is set, the entry also still has the initial
    /// identity mapping.
    ///
    /// [`ERROR`]: Self::ERROR
    /// [`ZERO`]: Self::ZERO
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    #[repr(transparent)]
    pub struct BttMapEntry: u32 {
        /// Mask of the post-map LBA, the block number in the arena's data
        /// area.
        const POST_MAP_LBA = 0x3fff_ffff;
        /// Reads of this block return an error, unless [`Self::ZERO`] is
        /// also set.
        const ERROR = 1 << 30;
        /// Reads of this block return zeros, unless [`Self::ERROR`] is also
        /// set.
        const ZERO = 1 << 31;
    }
}

/// Entry of the BTT flog (`EFI_BTT_FLOG`), see UEFI 2.11 section 6.2.3.
///
/// It contains two sets of fields. `seq0` and `seq1` tell which set is
/// newer.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct BttFlog {
    pub lba0: u32,
    pub old_map0: u32,
    pub new_map0: u32,
    pub seq0: u32,
    pub lba1: u32,
    pub old_map1: u32,
    pub new_map1: u32,
    pub seq1: u32,
}

impl BttFlog {
    /// Alignment of each flog entry in bytes.
    pub const ALIGNMENT: u64 = 64;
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
    assert!(size_of::<BttInfoBlock>() == 4096);
    assert!(offset_of!(BttInfoBlock, next_off) == 80);
    assert!(offset_of!(BttInfoBlock, checksum) == 4088);
    assert!(size_of::<BttFlog>() == 32);
};
