// SPDX-License-Identifier: MIT OR Apache-2.0

//! Hand-off blocks (HOBs) that pass platform information to the DXE phase.
//!
//! See PI 1.8 volume 3 section 5.

use crate::table::boot::{MemoryAttribute, MemoryType};
#[cfg(doc)]
use crate::table::configuration::ConfigurationTable;
use crate::{Boolean, Guid, PhysicalAddress, guid, newtype_enum};
use bitflags::bitflags;
use core::mem::offset_of;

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

newtype_enum! {
    /// Boot path of the platform (`EFI_BOOT_MODE`).
    ///
    /// See PI 1.8 volume 1 section 8.3.
    pub enum BootMode: u32 => {
        /// Boot with full configuration.
        WITH_FULL_CONFIGURATION = 0x00,
        /// Boot with minimal configuration.
        WITH_MINIMAL_CONFIGURATION = 0x01,
        /// Boot assuming the configuration did not change since the last boot.
        ASSUMING_NO_CONFIGURATION_CHANGES = 0x02,
        /// Boot with full configuration and diagnostics.
        WITH_FULL_CONFIGURATION_PLUS_DIAGNOSTICS = 0x03,
        /// Boot with default settings.
        WITH_DEFAULT_SETTINGS = 0x04,
        /// Resume from S4.
        ON_S4_RESUME = 0x05,
        /// Resume from S5.
        ON_S5_RESUME = 0x06,
        /// Boot with manufacturing mode settings.
        WITH_MFG_MODE_SETTINGS = 0x07,
        /// Resume from S2.
        ON_S2_RESUME = 0x10,
        /// Resume from S3.
        ON_S3_RESUME = 0x11,
        /// Restart to update the flash.
        ON_FLASH_UPDATE = 0x12,
        /// Boot in recovery mode.
        IN_RECOVERY_MODE = 0x20,
    }
}

/// Phase handoff information table (PHIT) HOB (`EFI_HOB_HANDOFF_INFO_TABLE`).
///
/// This is always the first HOB of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct HobHandoffInfoTable {
    /// Header with type [`HobType::HANDOFF`].
    pub header: HobGenericHeader,
    /// Version of this structure, see [`Self::VERSION`].
    pub version: u32,
    /// Boot mode of the platform.
    pub boot_mode: BootMode,
    /// End of the memory used by the HOB producer phase.
    pub efi_memory_top: PhysicalAddress,
    /// Start of the memory used by the HOB producer phase.
    pub efi_memory_bottom: PhysicalAddress,
    /// End of the free memory of the HOB producer phase.
    pub efi_free_memory_top: PhysicalAddress,
    /// Start of the free memory of the HOB producer phase.
    pub efi_free_memory_bottom: PhysicalAddress,
    /// End of the HOB list.
    pub efi_end_of_hob_list: PhysicalAddress,
}

impl HobHandoffInfoTable {
    /// Version of this structure in PI 1.8.
    ///
    /// EDK2 defines it as `0x0009` for the same layout, so firmware may
    /// report that value instead.
    pub const VERSION: u32 = 0x000a;
}

const _: () = {
    assert!(offset_of!(HobHandoffInfoTable, efi_memory_top) == 16);
    assert!(size_of::<HobHandoffInfoTable>() == 56);
};

/// Describes a memory allocation (`EFI_HOB_MEMORY_ALLOCATION_HEADER`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct HobMemoryAllocationHeader {
    /// Purpose of the allocation, and format of any data that follows this
    /// header in the HOB.
    pub name: Guid,
    /// Start of the allocation, 4 KiB aligned.
    pub memory_base_address: PhysicalAddress,
    /// Size of the allocation in bytes, a multiple of 4 KiB.
    pub memory_length: u64,
    /// Memory type of the allocation in the UEFI memory map.
    pub memory_type: MemoryType,
    /// Reserved, must be zero.
    pub reserved: [u8; 4],
}

/// Memory allocation HOB (`EFI_HOB_MEMORY_ALLOCATION`).
///
/// Data defined by [`HobMemoryAllocationHeader::name`] may follow, up to
/// [`HobGenericHeader::hob_length`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct HobMemoryAllocation {
    /// Header with type [`HobType::MEMORY_ALLOCATION`].
    pub header: HobGenericHeader,
    /// Description of the allocation.
    pub alloc_descriptor: HobMemoryAllocationHeader,
}

/// Memory allocation HOB of the boot processor's stack
/// (`EFI_HOB_MEMORY_ALLOCATION_STACK`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct HobMemoryAllocationStack {
    /// Header with type [`HobType::MEMORY_ALLOCATION`].
    pub header: HobGenericHeader,
    /// Description of the allocation, named [`Self::GUID`].
    pub alloc_descriptor: HobMemoryAllocationHeader,
}

impl HobMemoryAllocationStack {
    /// Value of [`HobMemoryAllocationHeader::name`] for this HOB.
    pub const GUID: Guid = guid!("4ed4bf27-4092-42e9-807d-527b1d00c9bd");
}

/// Memory allocation HOB of the boot processor's register backing store
/// (`EFI_HOB_MEMORY_ALLOCATION_BSP_STORE`).
///
/// Only Itanium uses this HOB.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct HobMemoryAllocationBspStore {
    /// Header with type [`HobType::MEMORY_ALLOCATION`].
    pub header: HobGenericHeader,
    /// Description of the allocation, named [`Self::GUID`].
    pub alloc_descriptor: HobMemoryAllocationHeader,
}

impl HobMemoryAllocationBspStore {
    /// Value of [`HobMemoryAllocationHeader::name`] for this HOB.
    pub const GUID: Guid = guid!("564b33cd-c92a-4593-90bf-2473e43c6322");
}

/// Memory allocation HOB of the DXE core module
/// (`EFI_HOB_MEMORY_ALLOCATION_MODULE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct HobMemoryAllocationModule {
    /// Header with type [`HobType::MEMORY_ALLOCATION`].
    pub header: HobGenericHeader,
    /// Description of the allocation, named [`Self::GUID`].
    pub memory_allocation_header: HobMemoryAllocationHeader,
    /// File name of the module in its firmware volume.
    pub module_name: Guid,
    /// Entry point of the module.
    ///
    /// The spec text describes this as the address of the firmware volume,
    /// but firmware stores the entry point here, as the name says.
    pub entry_point: PhysicalAddress,
}

impl HobMemoryAllocationModule {
    /// Value of [`HobMemoryAllocationHeader::name`] for this HOB.
    pub const GUID: Guid = guid!("f8e21975-0899-4f58-a4be-5525a9c6d77a");
}

const _: () = {
    assert!(offset_of!(HobMemoryAllocationHeader, memory_type) == 32);
    assert!(size_of::<HobMemoryAllocationHeader>() == 40);
    assert!(size_of::<HobMemoryAllocation>() == 48);
    assert!(offset_of!(HobMemoryAllocationModule, module_name) == 48);
    assert!(size_of::<HobMemoryAllocationModule>() == 72);
};

newtype_enum! {
    /// Type of a resource (`EFI_RESOURCE_TYPE`).
    pub enum ResourceType: u32 => {
        /// System memory that is still used after the HOB producer phase.
        SYSTEM_MEMORY = 0x0000_0000,
        /// Memory-mapped I/O.
        MEMORY_MAPPED_IO = 0x0000_0001,
        /// Processor I/O space.
        IO = 0x0000_0002,
        /// Memory-mapped firmware device.
        FIRMWARE_DEVICE = 0x0000_0003,
        /// Memory that is decoded into I/O cycles.
        MEMORY_MAPPED_IO_PORT = 0x0000_0004,
        /// Reserved memory.
        MEMORY_RESERVED = 0x0000_0005,
        /// Reserved I/O space.
        IO_RESERVED = 0x0000_0006,
        /// Memory that must be accepted before it can be used.
        MEMORY_UNACCEPTED = 0x0000_0007,
        /// Number of defined types. This and higher values are invalid.
        MAX_MEMORY_TYPE = 0x0000_0008,
    }
}

bitflags! {
    /// Settings and capabilities of a resource
    /// (`EFI_RESOURCE_ATTRIBUTE_TYPE`).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[repr(transparent)]
    pub struct ResourceAttributeType: u32 {
        /// The memory exists.
        const PRESENT = 0x0000_0001;
        /// The memory is initialized.
        const INITIALIZED = 0x0000_0002;
        /// The memory is tested.
        const TESTED = 0x0000_0004;
        /// Supports single-bit ECC.
        const SINGLE_BIT_ECC = 0x0000_0008;
        /// Supports multi-bit ECC.
        const MULTIPLE_BIT_ECC = 0x0000_0010;
        /// Supports reserved ECC type 1.
        const ECC_RESERVED_1 = 0x0000_0020;
        /// Supports reserved ECC type 2.
        const ECC_RESERVED_2 = 0x0000_0040;
        /// Protected from reads.
        const READ_PROTECTED = 0x0000_0080;
        /// Write-protected cacheability.
        ///
        /// Since PI 1.4, [`Self::READ_ONLY_PROTECTED`] marks memory as
        /// protected from writes.
        const WRITE_PROTECTED = 0x0000_0100;
        /// Protected from execution.
        const EXECUTION_PROTECTED = 0x0000_0200;
        /// Supports being uncached.
        const UNCACHEABLE = 0x0000_0400;
        /// Supports write combining.
        const WRITE_COMBINEABLE = 0x0000_0800;
        /// Supports write-through caching.
        const WRITE_THROUGH_CACHEABLE = 0x0000_1000;
        /// Supports write-back caching.
        const WRITE_BACK_CACHEABLE = 0x0000_2000;
        /// Supports 16-bit I/O (`EFI_RESOURCE_ATTRIBUTE_16_BIT_IO`).
        const IO_16_BIT = 0x0000_4000;
        /// Supports 32-bit I/O (`EFI_RESOURCE_ATTRIBUTE_32_BIT_IO`).
        const IO_32_BIT = 0x0000_8000;
        /// Supports 64-bit I/O (`EFI_RESOURCE_ATTRIBUTE_64_BIT_IO`).
        const IO_64_BIT = 0x0001_0000;
        /// Supports being uncached and exported.
        const UNCACHED_EXPORTED = 0x0002_0000;
        /// Protected from writes.
        const READ_ONLY_PROTECTED = 0x0004_0000;
        /// Supports protection from writes.
        const READ_ONLY_PROTECTABLE = 0x0008_0000;
        /// Supports protection from reads.
        const READ_PROTECTABLE = 0x0010_0000;
        /// Supports write-protected cacheability.
        ///
        /// Since PI 1.4, [`Self::READ_ONLY_PROTECTABLE`] marks memory that
        /// supports protection from writes.
        const WRITE_PROTECTABLE = 0x0020_0000;
        /// Supports protection from execution.
        const EXECUTION_PROTECTABLE = 0x0040_0000;
        /// Byte-addressable non-volatile memory.
        const PERSISTENT = 0x0080_0000;
        /// Supports being configured as persistent memory.
        const PERSISTABLE = 0x0100_0000;
        /// More reliable than other memory.
        const MORE_RELIABLE = 0x0200_0000;
        /// Encrypted memory.
        const ENCRYPTED = 0x0400_0000;
        /// Memory for specific uses, see [`MemoryAttribute::SPECIAL_PURPOSE`].
        const SPECIAL_PURPOSE = 0x0800_0000;
        /// Hot-pluggable memory.
        ///
        /// This bit is newer than PI 1.8A, its value follows EDK2.
        const HOT_PLUGGABLE = 0x1000_0000;
    }
}

/// Resource descriptor HOB (`EFI_HOB_RESOURCE_DESCRIPTOR`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct HobResourceDescriptor {
    /// Header with type [`HobType::RESOURCE_DESCRIPTOR`].
    pub header: HobGenericHeader,
    /// Owner of the resource.
    pub owner: Guid,
    /// Type of the resource.
    pub resource_type: ResourceType,
    /// Settings and capabilities of the resource.
    pub resource_attribute: ResourceAttributeType,
    /// Physical start address of the resource.
    pub physical_start: PhysicalAddress,
    /// Size of the resource in bytes.
    pub resource_length: u64,
}

/// Resource descriptor HOB with memory attributes
/// (`EFI_HOB_RESOURCE_DESCRIPTOR2`).
///
/// It starts with the same fields as [`HobResourceDescriptor`]. This HOB is
/// newer than PI 1.8A, its layout follows EDK2.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct HobResourceDescriptor2 {
    /// Header with type [`HobType::RESOURCE_DESCRIPTOR2`].
    pub header: HobGenericHeader,
    /// Owner of the resource.
    pub owner: Guid,
    /// Type of the resource.
    pub resource_type: ResourceType,
    /// Settings and capabilities of the resource.
    pub resource_capabilities: ResourceAttributeType,
    /// Physical start address of the resource.
    pub physical_start: PhysicalAddress,
    /// Size of the resource in bytes.
    pub resource_length: u64,
    /// Paging and cache attributes of the resource.
    pub resource_memory_attributes: MemoryAttribute,
}

const _: () = {
    assert!(offset_of!(HobResourceDescriptor, resource_type) == 24);
    assert!(offset_of!(HobResourceDescriptor, physical_start) == 32);
    assert!(size_of::<HobResourceDescriptor>() == 48);
    assert!(offset_of!(HobResourceDescriptor2, resource_memory_attributes) == 48);
    assert!(size_of::<HobResourceDescriptor2>() == 56);
};

/// Firmware volume HOB (`EFI_HOB_FIRMWARE_VOLUME`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct HobFirmwareVolume {
    /// Header with type [`HobType::FV`].
    pub header: HobGenericHeader,
    /// Physical address of the memory-mapped firmware volume.
    pub base_address: PhysicalAddress,
    /// Size of the firmware volume in bytes.
    pub length: u64,
}

/// HOB of a firmware volume extracted from a file
/// (`EFI_HOB_FIRMWARE_VOLUME2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct HobFirmwareVolume2 {
    /// Header with type [`HobType::FV2`].
    pub header: HobGenericHeader,
    /// Physical address of the memory-mapped firmware volume.
    pub base_address: PhysicalAddress,
    /// Size of the firmware volume in bytes.
    pub length: u64,
    /// Name of the firmware volume.
    pub fv_name: Guid,
    /// Name of the file that contained the firmware volume.
    pub file_name: Guid,
}

/// Firmware volume HOB with authentication status
/// (`EFI_HOB_FIRMWARE_VOLUME3`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct HobFirmwareVolume3 {
    /// Header with type [`HobType::FV3`].
    pub header: HobGenericHeader,
    /// Physical address of the memory-mapped firmware volume.
    pub base_address: PhysicalAddress,
    /// Size of the firmware volume in bytes.
    pub length: u64,
    /// Authentication status of the firmware volume.
    pub authentication_status: u32,
    /// Whether the firmware volume was extracted from a file.
    pub extracted_fv: Boolean,
    /// Name of the firmware volume, only valid if `extracted_fv` is true.
    pub fv_name: Guid,
    /// Name of the file that contained the firmware volume, only valid if
    /// `extracted_fv` is true.
    pub file_name: Guid,
}

const _: () = {
    assert!(size_of::<HobFirmwareVolume>() == 24);
    assert!(offset_of!(HobFirmwareVolume2, fv_name) == 24);
    assert!(size_of::<HobFirmwareVolume2>() == 56);
    assert!(offset_of!(HobFirmwareVolume3, extracted_fv) == 28);
    assert!(offset_of!(HobFirmwareVolume3, fv_name) == 32);
    assert!(size_of::<HobFirmwareVolume3>() == 64);
};

/// GUID extension HOB (`EFI_HOB_GUID_TYPE`).
///
/// Data defined by [`Self::name`] follows, up to
/// [`HobGenericHeader::hob_length`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct HobGuidType {
    /// Header with type [`HobType::GUID_EXTENSION`].
    pub header: HobGenericHeader,
    /// Format of the data that follows.
    pub name: Guid,
}

/// CPU HOB (`EFI_HOB_CPU`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct HobCpu {
    /// Header with type [`HobType::CPU`].
    pub header: HobGenericHeader,
    /// Width of the physical memory address space in bits.
    pub size_of_memory_space: u8,
    /// Width of the I/O address space in bits.
    pub size_of_io_space: u8,
    /// Reserved, must be zero.
    pub reserved: [u8; 6],
}

/// Memory pool HOB (`EFI_HOB_MEMORY_POOL`).
///
/// The pool memory follows the header, up to
/// [`HobGenericHeader::hob_length`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct HobMemoryPool {
    /// Header with type [`HobType::MEMORY_POOL`].
    pub header: HobGenericHeader,
}

/// UEFI capsule HOB (`EFI_HOB_UEFI_CAPSULE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct HobUefiCapsule {
    /// Header with type [`HobType::UEFI_CAPSULE`].
    pub header: HobGenericHeader,
    /// Physical address of the contiguous capsule in memory.
    pub base_address: PhysicalAddress,
    /// Size of the capsule in bytes.
    pub length: u64,
}

const _: () = {
    assert!(size_of::<HobGuidType>() == 24);
    assert!(size_of::<HobCpu>() == 16);
    assert!(size_of::<HobMemoryPool>() == 8);
    assert!(size_of::<HobUefiCapsule>() == 24);
};
