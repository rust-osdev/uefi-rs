// SPDX-License-Identifier: MIT OR Apache-2.0

//! DXE services and the global coherency domain (GCD).
//!
//! See PI 1.8 volume 2 sections 4.1 and 7.

use crate::table::boot::MemoryAttribute;
#[cfg(doc)]
use crate::table::configuration::ConfigurationTable;
use crate::table::{Header, Revision};
use crate::{Guid, Handle, PhysicalAddress, Status, newtype_enum};
use core::ffi::c_void;
use core::mem::offset_of;

/// Table of the DXE services (`EFI_DXE_SERVICES`).
///
/// Its configuration table GUID is [`ConfigurationTable::DXE_SERVICES_GUID`].
#[derive(Debug)]
#[repr(C)]
pub struct DxeServicesTable {
    /// Header with [`Self::SIGNATURE`] and [`Self::REVISION`].
    pub header: Header,

    /// Adds a memory range to the GCD memory space map.
    pub add_memory_space: unsafe extern "efiapi" fn(
        gcd_memory_type: GcdMemoryType,
        base_address: PhysicalAddress,
        length: u64,
        capabilities: MemoryAttribute,
    ) -> Status,
    /// Allocates a memory range from the GCD memory space map.
    ///
    /// `alignment` is the log2 of the required alignment of `base_address`.
    pub allocate_memory_space: unsafe extern "efiapi" fn(
        gcd_allocate_type: GcdAllocateType,
        gcd_memory_type: GcdMemoryType,
        alignment: usize,
        length: u64,
        base_address: *mut PhysicalAddress,
        image_handle: Handle,
        device_handle: Handle,
    ) -> Status,
    /// Frees a memory range allocated with `allocate_memory_space`.
    pub free_memory_space:
        unsafe extern "efiapi" fn(base_address: PhysicalAddress, length: u64) -> Status,
    /// Removes a memory range from the GCD memory space map.
    pub remove_memory_space:
        unsafe extern "efiapi" fn(base_address: PhysicalAddress, length: u64) -> Status,
    /// Gets the descriptor of the memory region that contains an address.
    pub get_memory_space_descriptor: unsafe extern "efiapi" fn(
        base_address: PhysicalAddress,
        descriptor: *mut GcdMemorySpaceDescriptor,
    ) -> Status,
    /// Sets the attributes of a memory range.
    pub set_memory_space_attributes: unsafe extern "efiapi" fn(
        base_address: PhysicalAddress,
        length: u64,
        attributes: MemoryAttribute,
    ) -> Status,
    /// Gets the whole GCD memory space map.
    ///
    /// The caller must free the returned array with `FreePool()`.
    pub get_memory_space_map: unsafe extern "efiapi" fn(
        number_of_descriptors: *mut usize,
        memory_space_map: *mut *mut GcdMemorySpaceDescriptor,
    ) -> Status,
    /// Adds an I/O range to the GCD I/O space map.
    pub add_io_space: unsafe extern "efiapi" fn(
        gcd_io_type: GcdIoType,
        base_address: PhysicalAddress,
        length: u64,
    ) -> Status,
    /// Allocates an I/O range from the GCD I/O space map.
    ///
    /// `alignment` is the log2 of the required alignment of `base_address`.
    pub allocate_io_space: unsafe extern "efiapi" fn(
        gcd_allocate_type: GcdAllocateType,
        gcd_io_type: GcdIoType,
        alignment: usize,
        length: u64,
        base_address: *mut PhysicalAddress,
        image_handle: Handle,
        device_handle: Handle,
    ) -> Status,
    /// Frees an I/O range allocated with `allocate_io_space`.
    pub free_io_space:
        unsafe extern "efiapi" fn(base_address: PhysicalAddress, length: u64) -> Status,
    /// Removes an I/O range from the GCD I/O space map.
    pub remove_io_space:
        unsafe extern "efiapi" fn(base_address: PhysicalAddress, length: u64) -> Status,
    /// Gets the descriptor of the I/O region that contains an address.
    pub get_io_space_descriptor: unsafe extern "efiapi" fn(
        base_address: PhysicalAddress,
        descriptor: *mut GcdIoSpaceDescriptor,
    ) -> Status,
    /// Gets the whole GCD I/O space map.
    ///
    /// The caller must free the returned array with `FreePool()`.
    pub get_io_space_map: unsafe extern "efiapi" fn(
        number_of_descriptors: *mut usize,
        io_space_map: *mut *mut GcdIoSpaceDescriptor,
    ) -> Status,

    /// Loads and starts the DXE drivers of all new firmware volumes.
    pub dispatch: unsafe extern "efiapi" fn() -> Status,
    /// Clears the Schedule on Request flag of a driver in a firmware volume.
    pub schedule:
        unsafe extern "efiapi" fn(firmware_volume_handle: Handle, file_name: *const Guid) -> Status,
    /// Marks a file in a firmware volume as trusted.
    pub trust:
        unsafe extern "efiapi" fn(firmware_volume_handle: Handle, file_name: *const Guid) -> Status,
    /// Creates a handle for a firmware volume in memory, such as one from a
    /// capsule.
    pub process_firmware_volume: unsafe extern "efiapi" fn(
        firmware_volume_header: *const c_void,
        size: usize,
        firmware_volume_handle: *mut Handle,
    ) -> Status,

    /// Sets the capabilities of a memory range.
    pub set_memory_space_capabilities: unsafe extern "efiapi" fn(
        base_address: PhysicalAddress,
        length: u64,
        capabilities: MemoryAttribute,
    ) -> Status,
}

impl DxeServicesTable {
    /// Signature of the table's [`Header`] (`"DXE_SERV"`).
    pub const SIGNATURE: u64 = 0x5652_4553_5f45_5844;

    /// Revision of the table, which is the PI specification version.
    pub const REVISION: Revision = Revision::new(1, 80);
}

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
