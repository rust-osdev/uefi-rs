// SPDX-License-Identifier: MIT OR Apache-2.0

//! UEFI configuration table

use crate::{Guid, guid};
use core::ffi::c_void;

/// UEFI configuration table.
///
/// Each table is uniquely identified by a GUID. The type of data pointed to by
/// `vendor_table`, as well as whether that address is physical or virtual,
/// depends on the GUID.
#[derive(Debug, Eq, PartialEq)]
#[repr(C)]
#[expect(missing_docs)]
pub struct ConfigurationTable {
    pub vendor_guid: Guid,
    pub vendor_table: *mut c_void,
}

impl ConfigurationTable {
    /// Entry pointing to the old ACPI 1 RSDP.
    pub const ACPI_GUID: Guid = guid!("eb9d2d30-2d88-11d3-9a16-0090273fc14d");

    /// Entry pointing to the ACPI 2 RSDP.
    pub const ACPI2_GUID: Guid = guid!("8868e871-e4f1-11d3-bc22-0080c73c8881");

    /// Entry pointing to the SMBIOS 1.0 table.
    pub const SMBIOS_GUID: Guid = guid!("eb9d2d31-2d88-11d3-9a16-0090273fc14d");

    /// Entry pointing to the SMBIOS 3.0 table.
    pub const SMBIOS3_GUID: Guid = guid!("f2fd1544-9794-4a2c-992e-e5bbcf20e394");

    /// Entry pointing to the EFI System Resource Table (ESRT).
    pub const ESRT_GUID: Guid = guid!("b122a263-3661-4f68-9929-78f8b0d62180");

    /// Hand-off Blocks list GUID.
    pub const HAND_OFF_BLOCK_LIST_GUID: Guid = guid!("7739f24c-93d7-11d4-9a3a-0090273fc14d");

    /// Memory type information table GUID.
    pub const MEMORY_TYPE_INFORMATION_GUID: Guid = guid!("4c19049f-4137-4dd3-9c10-8b97a83ffdfa");

    /// Memory status code record HOB GUID.
    pub const MEMORY_STATUS_CODE_RECORD_GUID: Guid = guid!("060cc026-4c0d-4dda-8f41-595fef00a502");

    /// UEFI Memory Attributes Table GUID.
    pub const MEMORY_ATTRIBUTES_GUID: Guid = guid!("dcfa911d-26eb-469f-a220-38b7dc461220");

    /// UEFI Image Security Database GUID.
    pub const IMAGE_SECURITY_DATABASE_GUID: Guid = guid!("d719b2cb-3d3a-4596-a3bc-dad00e67656f");

    /// DXE Services Table GUID.
    pub const DXE_SERVICES_GUID: Guid = guid!("05ad34ba-6f02-4214-952e-4da0398e2bb9");

    /// LZMA-compressed firmware volume GUID.
    pub const LZMA_COMPRESS_GUID: Guid = guid!("ee4e5898-3914-4259-9d6e-dc7bd79403cf");

    /// Tiano-compressed firmware volume GUID.
    pub const TIANO_COMPRESS_GUID: Guid = guid!("a31280ad-481e-41b6-95e8-127f4c984779");

    /// Debug Image Info Table GUID.
    pub const DEBUG_IMAGE_INFO_GUID: Guid = guid!("49152e77-1ada-4764-b7a2-7afefed95e8b");

    /// UEFI Properties Table GUID.
    pub const PROPERTIES_TABLE_GUID: Guid = guid!("880aaca3-4adc-4a04-9079-b747340825e5");

    /// Entry pointing to the [`RtPropertiesTable`]
    /// (`EFI_RT_PROPERTIES_TABLE_GUID`).
    ///
    /// [`RtPropertiesTable`]: crate::table::rt_properties::RtPropertiesTable
    pub const RT_PROPERTIES_GUID: Guid = guid!("eb66918a-7eef-402a-842e-931d21c38ae9");

    /// Entry pointing to the [`ConformanceProfilesTable`]
    /// (`EFI_CONFORMANCE_PROFILES_TABLE_GUID`).
    ///
    /// [`ConformanceProfilesTable`]: crate::table::conformance_profiles::ConformanceProfilesTable
    pub const CONFORMANCE_PROFILES_GUID: Guid = guid!("36122546-f7e7-4c8f-bd9b-eb8525b50c0b");

    /// Entry pointing to the Devicetree in Flattened Devicetree Blob (DTB)
    /// format (`EFI_DTB_TABLE_GUID`).
    ///
    /// The DTB is located in memory of type [`MemoryType::ACPI_RECLAIM`], and
    /// its address is physical.
    ///
    /// [`MemoryType::ACPI_RECLAIM`]: crate::table::boot::MemoryType::ACPI_RECLAIM
    pub const DTB_GUID: Guid = guid!("b1b621d5-f19c-41a5-830b-d9152c69aae0");

    /// Entry pointing to the [`MemoryRangeCapsuleResult`]
    /// (`EFI_MEMORY_RANGE_CAPSULE_GUID`).
    ///
    /// This is the same GUID as [`MemoryRangeCapsule::GUID`].
    ///
    /// [`MemoryRangeCapsule::GUID`]: crate::capsule::MemoryRangeCapsule::GUID
    /// [`MemoryRangeCapsuleResult`]: crate::capsule::MemoryRangeCapsuleResult
    pub const MEMORY_RANGE_CAPSULE_GUID: Guid = guid!("0de9f0ec-88b6-428f-977a-258f1d0e5e72");

    /// Entry pointing to the [`JsonCapsuleConfigData`]
    /// (`EFI_JSON_CONFIG_DATA_TABLE_GUID`). Its address is virtual.
    ///
    /// [`JsonCapsuleConfigData`]: crate::capsule::JsonCapsuleConfigData
    pub const JSON_CONFIG_DATA_GUID: Guid = guid!("87367f87-1119-41ce-aaec-8be0111f558a");

    /// Entry pointing to the received JSON capsules
    /// (`EFI_JSON_CAPSULE_DATA_TABLE_GUID`).
    ///
    /// For a single capsule, the table points to its [`CapsuleHeader`],
    /// followed by a [`JsonCapsuleHeader`]. For multiple capsules, it points
    /// to a `usize` count followed by that many pointers to capsules. Its
    /// address is physical.
    ///
    /// [`CapsuleHeader`]: crate::capsule::CapsuleHeader
    /// [`JsonCapsuleHeader`]: crate::capsule::JsonCapsuleHeader
    pub const JSON_CAPSULE_DATA_GUID: Guid = guid!("35e7a725-8dd2-4cac-8011-33cda8109056");

    /// Entry pointing to the processing result of a JSON capsule
    /// (`EFI_JSON_CAPSULE_RESULT_TABLE_GUID`).
    ///
    /// The table consists of a [`CapsuleResultVariableHeader`] followed by a
    /// [`CapsuleResultVariableJson`]. Its address is virtual.
    ///
    /// [`CapsuleResultVariableHeader`]: crate::capsule::CapsuleResultVariableHeader
    /// [`CapsuleResultVariableJson`]: crate::capsule::CapsuleResultVariableJson
    pub const JSON_CAPSULE_RESULT_GUID: Guid = guid!("dbc461c3-b3de-422a-b9b4-9886fd49a1e5");

    /// Entry pointing to the [`Tcg2FinalEventsTable`]
    /// (`EFI_TCG2_FINAL_EVENTS_TABLE_GUID`).
    ///
    /// [`Tcg2FinalEventsTable`]: crate::protocol::tcg::v2::Tcg2FinalEventsTable
    pub const TCG2_FINAL_EVENTS_GUID: Guid = guid!("1e2ed096-30e2-4254-bd89-863bbef82325");

    /// Entry pointing to the [`CcFinalEventsTable`]
    /// (`EFI_CC_FINAL_EVENTS_TABLE_GUID`).
    ///
    /// [`CcFinalEventsTable`]: crate::protocol::cc_measurement::CcFinalEventsTable
    pub const CC_FINAL_EVENTS_GUID: Guid = guid!("dd4a4648-2de7-4665-964d-21d9ef5fb446");
}
