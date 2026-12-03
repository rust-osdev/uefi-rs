// SPDX-License-Identifier: MIT OR Apache-2.0

//! UEFI update capsules.
//!
//! Capsules are used to pass information to the firmware, for example to
//! trigger a firmware update.

#[cfg(doc)]
use crate::protocol::firmware_management::{
    FirmwareManagementCapsuleHeader, FirmwareManagementCapsuleImageHeader,
};
use crate::table::boot::MemoryType;
use crate::time::Time;
use crate::{Char16, Guid, PhysicalAddress, Status, guid};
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

/// Header of a capsule processing result
/// (`EFI_CAPSULE_RESULT_VARIABLE_HEADER`).
///
/// The firmware stores the results in variables named `CapsuleNNNN`, where
/// `NNNN` is a four-digit hex number, with the vendor GUID
/// [`VariableVendor::CAPSULE_REPORT`]. Depending on [`capsule_guid`], the
/// header is followed by additional data, for example
/// [`CapsuleResultVariableFmp`] or [`CapsuleResultVariableJson`].
///
/// [`capsule_guid`]: Self::capsule_guid
/// [`VariableVendor::CAPSULE_REPORT`]: crate::table::runtime::VariableVendor::CAPSULE_REPORT
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct CapsuleResultVariableHeader {
    /// Size in bytes of the variable, including the additional data after the
    /// header.
    pub variable_total_size: u32,

    /// Reserved for alignment.
    pub reserved: u32,

    /// GUID from the [`CapsuleHeader`] of the processed capsule.
    pub capsule_guid: Guid,

    /// System time when the processing completed.
    pub capsule_processed: Time,

    /// Result of the capsule processing.
    pub capsule_status: Status,
}

const _: () = {
    assert!(offset_of!(CapsuleResultVariableHeader, capsule_guid) == 8);
    assert!(offset_of!(CapsuleResultVariableHeader, capsule_processed) == 24);
    assert!(offset_of!(CapsuleResultVariableHeader, capsule_status) == 40);
    assert!(size_of::<CapsuleResultVariableHeader>() == 40 + size_of::<usize>());
};

/// Additional capsule processing result data for firmware management capsules
/// (`EFI_CAPSULE_RESULT_VARIABLE_FMP`).
///
/// Follows a [`CapsuleResultVariableHeader`] whose `capsule_guid` is
/// [`FirmwareManagementCapsuleHeader::GUID`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct CapsuleResultVariableFmp {
    /// Version of this structure, currently 1.
    pub version: u16,

    /// Zero-based index of the processed payload within the capsule.
    pub payload_index: u8,

    /// [`FirmwareManagementCapsuleImageHeader::update_image_index`].
    pub update_image_index: u8,

    /// [`FirmwareManagementCapsuleImageHeader::update_image_type_id`].
    pub update_image_type_id: Guid,

    /// Null-terminated file name of the capsule, or an empty string if the
    /// capsule was not loaded from disk.
    ///
    /// It is followed by `CapsuleTarget`, a null-terminated string with the
    /// text representation of the device path of the device that publishes
    /// the firmware management protocol, or an empty string if unknown.
    pub capsule_file_name: [Char16; 0],
}

const _: () = {
    assert!(offset_of!(CapsuleResultVariableFmp, update_image_type_id) == 4);
    assert!(offset_of!(CapsuleResultVariableFmp, capsule_file_name) == 20);
    assert!(size_of::<CapsuleResultVariableFmp>() == 20);
};

/// Additional capsule processing result data for JSON capsules
/// (`EFI_CAPSULE_RESULT_VARIABLE_JSON`).
///
/// Follows a [`CapsuleResultVariableHeader`] whose `capsule_guid` is
/// [`JsonCapsuleHeader::GUID`]. Both together also form the configuration
/// table [`ConfigurationTable::JSON_CAPSULE_RESULT_GUID`].
///
/// [`ConfigurationTable::JSON_CAPSULE_RESULT_GUID`]: crate::table::configuration::ConfigurationTable::JSON_CAPSULE_RESULT_GUID
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct CapsuleResultVariableJson {
    /// Version of this structure, currently 1.
    pub version: u32,

    /// Identifier of the processed capsule.
    pub capsule_id: u32,

    /// Length in bytes of [`resp`].
    ///
    /// [`resp`]: Self::resp
    pub resp_length: u32,

    /// JSON payload of the reply.
    pub resp: [u8; 0],
}

const _: () = assert!(size_of::<CapsuleResultVariableJson>() == 12);

/// Header at the start of the body of a JSON capsule
/// (`EFI_JSON_CAPSULE_HEADER`).
///
/// Follows the [`CapsuleHeader`] of a capsule whose `capsule_guid` is
/// [`JsonCapsuleHeader::GUID`]. The firmware publishes the received JSON
/// capsules as configuration table
/// [`ConfigurationTable::JSON_CAPSULE_DATA_GUID`].
///
/// [`ConfigurationTable::JSON_CAPSULE_DATA_GUID`]: crate::table::configuration::ConfigurationTable::JSON_CAPSULE_DATA_GUID
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C, packed)]
pub struct JsonCapsuleHeader {
    /// Version of this structure, initially 1.
    pub version: u32,

    /// Identifier of this capsule.
    pub capsule_id: u32,

    /// Length in bytes of [`payload`].
    ///
    /// [`payload`]: Self::payload
    pub payload_length: u32,

    /// JSON payload to apply to the system.
    pub payload: [u8; 0],
}

impl JsonCapsuleHeader {
    /// GUID of the JSON capsule type (`EFI_JSON_CAPSULE_ID_GUID`).
    pub const GUID: Guid = guid!("67d6f4cd-d6b8-4573-bf4a-de5e252d61ae");
}

/// One group of configuration data in a [`JsonCapsuleConfigData`]
/// (`EFI_JSON_CONFIG_DATA_ITEM`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C, packed)]
pub struct JsonConfigDataItem {
    /// Length in bytes of [`config_data`].
    ///
    /// [`config_data`]: Self::config_data
    pub config_data_length: u32,

    /// JSON payload that describes the configuration data.
    pub config_data: [u8; 0],
}

/// Configuration data of the system in JSON format
/// (`EFI_JSON_CAPSULE_CONFIG_DATA`).
///
/// Its configuration table GUID is
/// [`ConfigurationTable::JSON_CONFIG_DATA_GUID`].
///
/// [`ConfigurationTable::JSON_CONFIG_DATA_GUID`]: crate::table::configuration::ConfigurationTable::JSON_CONFIG_DATA_GUID
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C, packed)]
pub struct JsonCapsuleConfigData {
    /// Version of this structure, initially 1.
    pub version: u32,

    /// Total length in bytes of this structure, including all items.
    pub total_length: u32,

    /// Variable-length items, each one directly after the previous one.
    pub config_data_list: [JsonConfigDataItem; 0],
}

const _: () = {
    assert!(size_of::<JsonCapsuleHeader>() == 12);
    assert!(size_of::<JsonConfigDataItem>() == 4);
    assert!(size_of::<JsonCapsuleConfigData>() == 8);
    assert!(align_of::<JsonCapsuleHeader>() == 1);
    assert!(align_of::<JsonConfigDataItem>() == 1);
    assert!(align_of::<JsonCapsuleConfigData>() == 1);
};
