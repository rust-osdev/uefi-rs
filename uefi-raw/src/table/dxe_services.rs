// SPDX-License-Identifier: MIT OR Apache-2.0

//! DXE services and the global coherency domain (GCD).
//!
//! See PI 1.8 volume 2 sections 4.1 and 7.

use crate::table::boot::MemoryAttribute;
use crate::{Handle, PhysicalAddress, newtype_enum};
use core::mem::offset_of;

newtype_enum! {
    /// Type of a GCD memory region (`EFI_GCD_MEMORY_TYPE`).
    pub enum GcdMemoryType: u32 => {
        /// No component decodes the region.
        NON_EXISTENT = 0,
        /// Decoded, but neither system memory nor memory-mapped I/O.
        RESERVED = 1,
        /// Tested system memory, available to the memory services.
        SYSTEM_MEMORY = 2,
        /// Memory-mapped I/O.
        MEMORY_MAPPED_IO = 3,
        /// Byte-addressable non-volatile memory.
        PERSISTENT = 4,
        /// Memory with a higher reliability than other memory.
        MORE_RELIABLE = 5,
        /// Memory that must be accepted before it can be used.
        UNACCEPTED = 6,
        /// Number of defined types.
        MAXIMUM = 7,
    }
}

newtype_enum! {
    /// Type of a GCD I/O region (`EFI_GCD_IO_TYPE`).
    pub enum GcdIoType: u32 => {
        /// No component decodes the region.
        NON_EXISTENT = 0,
        /// Decoded, but not usable to access I/O devices.
        RESERVED = 1,
        /// I/O ports usable to access I/O devices.
        IO = 2,
        /// Number of defined types.
        MAXIMUM = 3,
    }
}

newtype_enum! {
    /// How to search for a GCD memory or I/O range to allocate
    /// (`EFI_GCD_ALLOCATE_TYPE`).
    pub enum GcdAllocateType: u32 => {
        /// Lowest free range anywhere.
        ANY_SEARCH_BOTTOM_UP = 0,
        /// Lowest free range below the given address.
        MAX_ADDRESS_SEARCH_BOTTOM_UP = 1,
        /// Exactly the range at the given address.
        ADDRESS = 2,
        /// Highest free range anywhere.
        ANY_SEARCH_TOP_DOWN = 3,
        /// Highest free range below the given address.
        MAX_ADDRESS_SEARCH_TOP_DOWN = 4,
        /// Number of defined types.
        MAX_ALLOCATE_TYPE = 5,
    }
}

/// Region in the GCD memory space map (`EFI_GCD_MEMORY_SPACE_DESCRIPTOR`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct GcdMemorySpaceDescriptor {
    /// Physical start address of the region.
    pub base_address: PhysicalAddress,
    /// Size of the region in bytes.
    pub length: u64,
    /// Attributes that the region supports.
    pub capabilities: MemoryAttribute,
    /// Attributes that the region currently uses.
    pub attributes: MemoryAttribute,
    /// Type of the region.
    pub gcd_memory_type: GcdMemoryType,
    /// Image that allocated the region, or null if it is not allocated.
    pub image_handle: Handle,
    /// Device that the region is allocated for, or null.
    pub device_handle: Handle,
}

/// Region in the GCD I/O space map (`EFI_GCD_IO_SPACE_DESCRIPTOR`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct GcdIoSpaceDescriptor {
    /// Start address of the region.
    pub base_address: PhysicalAddress,
    /// Size of the region in bytes.
    pub length: u64,
    /// Type of the region.
    pub gcd_io_type: GcdIoType,
    /// Image that allocated the region, or null if it is not allocated.
    pub image_handle: Handle,
    /// Device that the region is allocated for, or null.
    pub device_handle: Handle,
}

const _: () = {
    assert!(offset_of!(GcdMemorySpaceDescriptor, gcd_memory_type) == 32);
    assert!(offset_of!(GcdIoSpaceDescriptor, gcd_io_type) == 16);
    #[cfg(target_pointer_width = "64")]
    {
        assert!(offset_of!(GcdMemorySpaceDescriptor, image_handle) == 40);
        assert!(size_of::<GcdMemorySpaceDescriptor>() == 56);
        assert!(offset_of!(GcdIoSpaceDescriptor, image_handle) == 24);
        assert!(size_of::<GcdIoSpaceDescriptor>() == 40);
    }
    #[cfg(target_pointer_width = "32")]
    {
        assert!(offset_of!(GcdMemorySpaceDescriptor, image_handle) == 36);
        assert!(offset_of!(GcdIoSpaceDescriptor, image_handle) == 20);
    }
};
