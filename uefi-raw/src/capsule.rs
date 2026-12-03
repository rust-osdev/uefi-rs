// SPDX-License-Identifier: MIT OR Apache-2.0

//! UEFI update capsules.
//!
//! Capsules are used to pass information to the firmware, for example to
//! trigger a firmware update.

use crate::table::boot::MemoryType;
use crate::{Guid, PhysicalAddress, guid};
use bitflags::bitflags;
use core::mem::offset_of;

/// Descriptor that defines a scatter-gather list for passing a set of capsules
/// to the firmware.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct CapsuleBlockDescriptor {
    /// Size in bytes of the data block. If zero, the block is treated as a
    /// continuation pointer.
    pub length: u64,

    /// Either a data block pointer or a continuation pointer.
    ///
    /// * If `length` is non-zero, this is the physical address of the data
    ///   block.
    /// * If `length` is zero:
    ///   * If `addr` is non-zero, this is the physical address of another block
    ///     of `CapsuleBlockDescriptor`.
    ///   * If `addr` is zero, this entry represents the end of the list.
    pub address: PhysicalAddress,
}

bitflags! {
    /// Capsule update flags.
    ///
    /// The meaning of bits `0..=15` are defined by the capsule GUID.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[repr(transparent)]
    pub struct CapsuleFlags: u32 {
        /// The meaning of this bit depends on the capsule GUID.
        const TYPE_SPECIFIC_BIT_0 = 1 << 0;

        /// The meaning of this bit depends on the capsule GUID.
        const TYPE_SPECIFIC_BIT_1 = 1 << 1;

        /// The meaning of this bit depends on the capsule GUID.
        const TYPE_SPECIFIC_BIT_2 = 1 << 2;

        /// The meaning of this bit depends on the capsule GUID.
        const TYPE_SPECIFIC_BIT_3 = 1 << 3;

        /// The meaning of this bit depends on the capsule GUID.
        const TYPE_SPECIFIC_BIT_4 = 1 << 4;

        /// The meaning of this bit depends on the capsule GUID.
        const TYPE_SPECIFIC_BIT_5 = 1 << 5;

        /// The meaning of this bit depends on the capsule GUID.
        const TYPE_SPECIFIC_BIT_6 = 1 << 6;

        /// The meaning of this bit depends on the capsule GUID.
        const TYPE_SPECIFIC_BIT_7 = 1 << 7;

        /// The meaning of this bit depends on the capsule GUID.
        const TYPE_SPECIFIC_BIT_8 = 1 << 8;

        /// The meaning of this bit depends on the capsule GUID.
        const TYPE_SPECIFIC_BIT_9 = 1 << 9;

        /// The meaning of this bit depends on the capsule GUID.
        const TYPE_SPECIFIC_BIT_10 = 1 << 10;

        /// The meaning of this bit depends on the capsule GUID.
        const TYPE_SPECIFIC_BIT_11 = 1 << 11;

        /// The meaning of this bit depends on the capsule GUID.
        const TYPE_SPECIFIC_BIT_12 = 1 << 12;

        /// The meaning of this bit depends on the capsule GUID.
        const TYPE_SPECIFIC_BIT_13 = 1 << 13;

        /// The meaning of this bit depends on the capsule GUID.
        const TYPE_SPECIFIC_BIT_14 = 1 << 14;

        /// The meaning of this bit depends on the capsule GUID.
        const TYPE_SPECIFIC_BIT_15 = 1 << 15;

        /// Indicates the firmware should process the capsule after system reset.
        const PERSIST_ACROSS_RESET = 1 << 16;

        /// Causes the contents of the capsule to be coalesced from the
        /// scatter-gather list into a contiguous buffer, and then a pointer to
        /// that buffer will be placed in the configuration table after system
        /// reset.
        ///
        /// If this flag is set, [`PERSIST_ACROSS_RESET`] must be set as well.
        ///
        /// [`PERSIST_ACROSS_RESET`]: Self::PERSIST_ACROSS_RESET
        const POPULATE_SYSTEM_TABLE = 1 << 17;

        /// Trigger a system reset after passing the capsule to the firmware.
        ///
        /// If this flag is set, [`PERSIST_ACROSS_RESET`] must be set as well.
        ///
        /// [`PERSIST_ACROSS_RESET`]: Self::PERSIST_ACROSS_RESET
        const INITIATE_RESET = 1 << 18;
    }
}

/// Common header at the start of a capsule.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct CapsuleHeader {
    /// GUID that defines the type of data in the capsule.
    pub capsule_guid: Guid,

    /// Size in bytes of the capsule header. This may be larger than the size of
    /// `CapsuleHeader` since the specific capsule type defined by
    /// [`capsule_guid`] may add additional header fields.
    ///
    /// [`capsule_guid`]: Self::capsule_guid
    pub header_size: u32,

    /// Capsule update flags.
    pub flags: CapsuleFlags,

    /// Size in bytes of the entire capsule, including the header.
    pub capsule_image_size: u32,
}

/// Memory range descriptor (`EFI_MEMORY_RANGE`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct MemoryRange {
    /// Physical address of the memory range.
    pub address: PhysicalAddress,

    /// Length in bytes of the memory range.
    pub length: u64,
}

/// Capsule that describes memory ranges which the firmware should leave
/// untouched across the next reset (`EFI_MEMORY_RANGE_CAPSULE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct MemoryRangeCapsule {
    /// Capsule header. [`CapsuleHeader::capsule_guid`] must be
    /// [`MemoryRangeCapsule::GUID`] and [`CapsuleHeader::flags`] must be
    /// [`CapsuleFlags::PERSIST_ACROSS_RESET`].
    pub header: CapsuleHeader,

    /// Memory type that the memory ranges get in the memory map after the
    /// reset. Must be in the range `0x8000_0000..=0xffff_ffff`.
    pub os_requested_memory_type: MemoryType,

    /// Number of entries in [`memory_ranges`], must be at least 1.
    ///
    /// [`memory_ranges`]: Self::memory_ranges
    pub number_of_memory_ranges: u64,

    /// Array of memory ranges.
    pub memory_ranges: [MemoryRange; 0],
}

impl MemoryRangeCapsule {
    /// GUID of this capsule type (`EFI_MEMORY_RANGE_CAPSULE_GUID`).
    ///
    /// Platforms that support this capsule also publish a
    /// [`MemoryRangeCapsuleResult`] configuration table with the same GUID,
    /// [`ConfigurationTable::MEMORY_RANGE_CAPSULE_GUID`].
    ///
    /// [`ConfigurationTable::MEMORY_RANGE_CAPSULE_GUID`]: crate::table::configuration::ConfigurationTable::MEMORY_RANGE_CAPSULE_GUID
    pub const GUID: Guid = guid!("0de9f0ec-88b6-428f-977a-258f1d0e5e72");
}

const _: () = {
    assert!(offset_of!(MemoryRangeCapsule, os_requested_memory_type) == 28);
    assert!(offset_of!(MemoryRangeCapsule, number_of_memory_ranges) == 32);
    assert!(offset_of!(MemoryRangeCapsule, memory_ranges) == 40);
    assert!(size_of::<MemoryRangeCapsule>() == 40);
};

/// Result of processing a [`MemoryRangeCapsule`]
/// (`EFI_MEMORY_RANGE_CAPSULE_RESULT`).
///
/// Its configuration table GUID is
/// [`ConfigurationTable::MEMORY_RANGE_CAPSULE_GUID`].
///
/// [`ConfigurationTable::MEMORY_RANGE_CAPSULE_GUID`]: crate::table::configuration::ConfigurationTable::MEMORY_RANGE_CAPSULE_GUID
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct MemoryRangeCapsuleResult {
    /// Maximum amount of memory in bytes that the firmware requires to
    /// initialize.
    pub firmware_memory_requirement: u64,

    /// Number of memory ranges of the processed [`MemoryRangeCapsule`], or 0 if
    /// none was processed.
    pub number_of_memory_ranges: u64,
}
