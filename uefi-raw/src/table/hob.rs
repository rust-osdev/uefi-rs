// SPDX-License-Identifier: MIT OR Apache-2.0

//! Hand-off blocks (HOBs) that pass platform information to the DXE phase.
//!
//! See PI 1.8 volume 3 section 5.

use crate::newtype_enum;
#[cfg(doc)]
use crate::table::configuration::ConfigurationTable;

newtype_enum! {
    /// Type of a HOB, see [`HobGenericHeader::hob_type`].
    pub enum HobType: u16 => {
        /// Phase handoff information table.
        HANDOFF = 0x0001,
        /// Memory allocation.
        MEMORY_ALLOCATION = 0x0002,
        /// Resource descriptor.
        RESOURCE_DESCRIPTOR = 0x0003,
        /// GUID extension with custom data.
        GUID_EXTENSION = 0x0004,
        /// Firmware volume.
        FV = 0x0005,
        /// CPU address space sizes.
        CPU = 0x0006,
        /// Memory pool.
        MEMORY_POOL = 0x0007,
        /// Firmware volume extracted from a file.
        FV2 = 0x0009,
        /// Former PEIM load HOB, not used anymore.
        LOAD_PEIM_UNUSED = 0x000a,
        /// UEFI capsule.
        UEFI_CAPSULE = 0x000b,
        /// Firmware volume with authentication status.
        FV3 = 0x000c,
        /// Resource descriptor with memory attributes.
        RESOURCE_DESCRIPTOR2 = 0x000d,
        /// HOB that consumers must skip.
        UNUSED = 0xfffe,
        /// Last HOB of the list.
        END_OF_HOB_LIST = 0xffff,
    }
}

/// Common header of all HOBs (`EFI_HOB_GENERIC_HEADER`).
///
/// The HOB list starts with a [`HobType::HANDOFF`] HOB and ends with a
/// [`HobType::END_OF_HOB_LIST`] HOB. Its configuration table GUID is
/// [`ConfigurationTable::HAND_OFF_BLOCK_LIST_GUID`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct HobGenericHeader {
    /// Type of the HOB.
    pub hob_type: HobType,
    /// Size of the whole HOB in bytes, which is the offset of the next HOB.
    pub hob_length: u16,
    /// Reserved, must be zero.
    pub reserved: u32,
}

const _: () = assert!(size_of::<HobGenericHeader>() == 8);
