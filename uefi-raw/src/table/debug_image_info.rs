// SPDX-License-Identifier: MIT OR Apache-2.0

//! Debug support tables (UEFI 2.11 section 18.4).
//!
//! These tables allow an external debugger to find the system table and all
//! loaded images.

use crate::protocol::loaded_image::LoadedImageProtocol;
#[cfg(doc)]
use crate::table::configuration::ConfigurationTable;
use crate::{Handle, PhysicalAddress, newtype_enum};
use bitflags::bitflags;
use core::fmt::{self, Debug, Formatter};
use core::mem::offset_of;

/// Structure that allows a hardware debugger to locate the system table
/// (`EFI_SYSTEM_TABLE_POINTER`).
///
/// It is located on a 4 MiB boundary as close to the top of physical memory as
/// feasible.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct SystemTablePointer {
    /// Must be [`SystemTable::SIGNATURE`].
    ///
    /// [`SystemTable::SIGNATURE`]: crate::table::system::SystemTable::SIGNATURE
    pub signature: u64,

    /// Physical address of the system table.
    pub efi_system_table_base: PhysicalAddress,

    /// CRC32 of the entire structure, calculated with this field set to zero.
    pub crc32: u32,
}

const _: () = {
    assert!(offset_of!(SystemTablePointer, efi_system_table_base) == 8);
    assert!(offset_of!(SystemTablePointer, crc32) == 16);
};

bitflags! {
    /// State of the debug image info table, see
    /// [`DebugImageInfoTableHeader::update_status`].
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[repr(transparent)]
    pub struct DebugImageInfoUpdateStatus: u32 {
        /// The table is being modified. Consumers must not access the table
        /// while this bit is set.
        const UPDATE_IN_PROGRESS = 0x01;

        /// The table was modified. Set by software that modifies the table and
        /// may be cleared by a consumer after reading the entire table.
        const TABLE_MODIFIED = 0x02;
    }
}

/// Header of the debug image info table
/// (`EFI_DEBUG_IMAGE_INFO_TABLE_HEADER`).
///
/// Its configuration table GUID is
/// [`ConfigurationTable::DEBUG_IMAGE_INFO_GUID`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct DebugImageInfoTableHeader {
    /// State of the table.
    ///
    /// The spec declares this field `volatile`, so access it with volatile
    /// reads and writes.
    pub update_status: DebugImageInfoUpdateStatus,

    /// Number of elements in [`efi_debug_image_info_table`].
    ///
    /// [`efi_debug_image_info_table`]: Self::efi_debug_image_info_table
    pub table_size: u32,

    /// Pointer to the first element of an array of [`DebugImageInfo`].
    pub efi_debug_image_info_table: *mut DebugImageInfo,
}

const _: () = {
    assert!(offset_of!(DebugImageInfoTableHeader, efi_debug_image_info_table) == 8);
    assert!(size_of::<DebugImageInfoTableHeader>() == 8 + size_of::<usize>());
};

/// Element of the debug image info table (`EFI_DEBUG_IMAGE_INFO`).
///
/// Read [`image_info_type`] first to determine which field is valid.
///
/// [`image_info_type`]: Self::image_info_type
#[derive(Clone, Copy)]
#[repr(C)]
pub union DebugImageInfo {
    /// Pointer to the type of the image info structure, which is the first
    /// field of all variants.
    pub image_info_type: *mut DebugImageInfoType,

    /// Valid if the type is [`DebugImageInfoType::NORMAL`].
    pub normal_image: *mut DebugImageInfoNormal,
}

impl Debug for DebugImageInfo {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("DebugImageInfo").finish_non_exhaustive()
    }
}

newtype_enum! {
    /// Type of a debug image info structure.
    pub enum DebugImageInfoType: u32 => {
        /// [`DebugImageInfoNormal`], used for PE32 EFI images.
        NORMAL = 0x01,
    }
}

/// Debug image info for a normal image (`EFI_DEBUG_IMAGE_INFO_NORMAL`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct DebugImageInfoNormal {
    /// Must be [`DebugImageInfoType::NORMAL`].
    pub image_info_type: DebugImageInfoType,

    /// Loaded image protocol instance of the image.
    pub loaded_image_protocol_instance: *mut LoadedImageProtocol,

    /// Image handle of the image.
    pub image_handle: Handle,
}

const _: () = {
    assert!(offset_of!(DebugImageInfoNormal, loaded_image_protocol_instance) == size_of::<usize>());
    assert!(size_of::<DebugImageInfoNormal>() == 3 * size_of::<usize>());
};
