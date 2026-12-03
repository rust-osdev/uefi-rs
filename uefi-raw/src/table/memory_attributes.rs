// SPDX-License-Identifier: MIT OR Apache-2.0

//! Memory attributes table (UEFI 2.11 section 4.6.3).

use crate::table::boot::MemoryDescriptor;
#[cfg(doc)]
use crate::table::configuration::ConfigurationTable;
use bitflags::bitflags;
use core::mem::offset_of;

/// Memory attributes table (`EFI_MEMORY_ATTRIBUTES_TABLE`).
///
/// Describes the memory protections that an OS or hypervisor may apply to the
/// runtime code and data regions of the memory map.
///
/// Its configuration table GUID is
/// [`ConfigurationTable::MEMORY_ATTRIBUTES_GUID`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct MemoryAttributesTable {
    /// Version of the table, see [`MemoryAttributesTable::VERSION`].
    pub version: u32,

    /// Number of entries in [`entry`].
    ///
    /// [`entry`]: Self::entry
    pub number_of_entries: u32,

    /// Size in bytes of each entry.
    pub descriptor_size: u32,

    /// Additional information about the memory attributes.
    ///
    /// Only valid if [`version`] is at least 2. In version 1 tables, which
    /// firmware still produces, this field is reserved. Linux also reads it
    /// only for versions greater than 1.
    ///
    /// [`version`]: Self::version
    pub flags: MemoryAttributesFlags,

    /// Array of memory descriptors.
    ///
    /// The entries are [`descriptor_size`] bytes apart, which may be larger
    /// than `size_of::<MemoryDescriptor>()`, so do not index this array
    /// directly.
    ///
    /// [`descriptor_size`]: Self::descriptor_size
    pub entry: [MemoryDescriptor; 0],
}

impl MemoryAttributesTable {
    /// Current version of the table.
    pub const VERSION: u32 = 0x0000_0002;
}

const _: () = {
    assert!(offset_of!(MemoryAttributesTable, flags) == 12);
    assert!(offset_of!(MemoryAttributesTable, entry) == 16);
    assert!(size_of::<MemoryAttributesTable>() == 16);
};

bitflags! {
    /// Flags of the [`MemoryAttributesTable`].
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[repr(transparent)]
    pub struct MemoryAttributesFlags: u32 {
        /// The runtime code includes forward control flow guard instructions,
        /// such as x86 CET-IBT or ARM BTI.
        const RT_FORWARD_CONTROL_FLOW_GUARD = 0x1;
    }
}
