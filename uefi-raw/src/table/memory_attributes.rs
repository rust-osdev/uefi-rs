// SPDX-License-Identifier: MIT OR Apache-2.0

//! Memory attributes table (UEFI 2.11 section 4.6.3).

use crate::table::boot::MemoryDescriptor;
#[cfg(doc)]
use crate::table::configuration::ConfigurationTable;
use bitflags::bitflags;
use core::mem::offset_of;

/// Memory attributes table (`EFI_MEMORY_ATTRIBUTES_TABLE`).
///
/// Its configuration table GUID is
/// [`ConfigurationTable::MEMORY_ATTRIBUTES_GUID`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct MemoryAttributesTable {
    /// Version of the table, see [`Self::VERSION`].
    pub version: u32,

    /// Number of entries in [`Self::entry`].
    pub number_of_entries: u32,

    /// Size in bytes of each entry.
    pub descriptor_size: u32,

    /// Flags, only valid if [`Self::version`] is at least 2. Version 1 tables,
    /// which firmware still produces, reserve this field.
    pub flags: MemoryAttributesFlags,

    /// Memory descriptors, [`Self::descriptor_size`] bytes apart. Do not index
    /// this array, as that size may exceed `size_of::<MemoryDescriptor>()`.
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
        /// Runtime code is built with forward-edge control flow protection
        /// (x86 CET-IBT or Arm BTI).
        const RT_FORWARD_CONTROL_FLOW_GUARD = 0x1;
    }
}
