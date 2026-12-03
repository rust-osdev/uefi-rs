// SPDX-License-Identifier: MIT OR Apache-2.0

//! Configuration table utilities.
//!
//! The configuration table is an array of GUIDs and pointers to extra system tables.
//!
//! For example, it can be used to find the ACPI tables.
//!
//! This module contains the actual entries of the configuration table,
//! as well as GUIDs for many known vendor tables.
//!
//! See <https://uefi.org/specs/UEFI/2.10/04_EFI_System_Table.html#efi-configuration-table-properties-table>.

use crate::Guid;
use bitflags::bitflags;
use core::ffi::c_void;
use uefi_raw::table::configuration::ConfigurationTable;

/// Contains a set of GUID / pointer for a vendor-specific table.
///
/// The UEFI standard guarantees each entry is unique.
///
/// See <https://uefi.org/specs/UEFI/2.10/04_EFI_System_Table.html#efi-configuration-table>.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct ConfigTableEntry {
    /// The GUID identifying this table.
    pub guid: Guid,
    /// The starting address of this table.
    ///
    /// Whether this is a physical or virtual address depends on the table.
    pub address: *const c_void,
}

impl ConfigTableEntry {
    /// Entry pointing to the old ACPI 1 RSDP.
    pub const ACPI_GUID: Guid = ConfigurationTable::ACPI_GUID;

    /// Entry pointing to the ACPI 2 RSDP.
    pub const ACPI2_GUID: Guid = ConfigurationTable::ACPI2_GUID;

    /// Entry pointing to the SMBIOS 1.0 table.
    pub const SMBIOS_GUID: Guid = ConfigurationTable::SMBIOS_GUID;

    /// Entry pointing to the SMBIOS 3.0 table.
    pub const SMBIOS3_GUID: Guid = ConfigurationTable::SMBIOS3_GUID;

    /// Entry pointing to the EFI System Resource table (ESRT).
    pub const ESRT_GUID: Guid = ConfigurationTable::ESRT_GUID;

    /// Hand-off Blocks are used to pass data from the early pre-UEFI environment to the UEFI drivers.
    ///
    /// Most OS loaders or applications should not mess with this.
    pub const HAND_OFF_BLOCK_LIST_GUID: Guid = ConfigurationTable::HAND_OFF_BLOCK_LIST_GUID;

    /// Table used in the early boot environment to record memory ranges.
    pub const MEMORY_TYPE_INFORMATION_GUID: Guid = ConfigurationTable::MEMORY_TYPE_INFORMATION_GUID;

    /// Used to identify Hand-off Blocks which store
    /// status codes reported during the pre-UEFI environment.
    pub const MEMORY_STATUS_CODE_RECORD_GUID: Guid =
        ConfigurationTable::MEMORY_STATUS_CODE_RECORD_GUID;

    /// Provides additional information about regions within the run-time memory blocks.
    /// See <https://uefi.org/specs/UEFI/2.10/04_EFI_System_Table.html#efi-memory-attributes-table>.
    pub const MEMORY_ATTRIBUTES_GUID: Guid = ConfigurationTable::MEMORY_ATTRIBUTES_GUID;

    /// Constants used for UEFI signature database variable access.
    /// See <https://uefi.org/specs/UEFI/2.11/32_Secure_Boot_and_Driver_Signing.html#uefi-image-variable-guid-variable-name>.
    pub const IMAGE_SECURITY_DATABASE_GUID: Guid = ConfigurationTable::IMAGE_SECURITY_DATABASE_GUID;

    /// Table which provides Driver eXecution Environment services.
    pub const DXE_SERVICES_GUID: Guid = ConfigurationTable::DXE_SERVICES_GUID;

    /// LZMA-compressed filesystem.
    pub const LZMA_COMPRESS_GUID: Guid = ConfigurationTable::LZMA_COMPRESS_GUID;

    /// A custom compressed filesystem used by the Tiano UEFI implementation.
    pub const TIANO_COMPRESS_GUID: Guid = ConfigurationTable::TIANO_COMPRESS_GUID;

    /// Pointer to the debug image info table.
    pub const DEBUG_IMAGE_INFO_GUID: Guid = ConfigurationTable::DEBUG_IMAGE_INFO_GUID;

    /// GUID of the UEFI properties table.
    ///
    /// The properties table is used to provide additional info
    /// about the UEFI implementation.
    pub const PROPERTIES_TABLE_GUID: Guid = ConfigurationTable::PROPERTIES_TABLE_GUID;

    /// Table that lists the runtime services that are still supported after
    /// `ExitBootServices()`.
    pub const RT_PROPERTIES_GUID: Guid = ConfigurationTable::RT_PROPERTIES_GUID;

    /// Table that lists the conformance profiles the platform complies with.
    pub const CONFORMANCE_PROFILES_GUID: Guid = ConfigurationTable::CONFORMANCE_PROFILES_GUID;

    /// Entry pointing to a flattened device tree blob (DTB).
    pub const DTB_GUID: Guid = ConfigurationTable::DTB_GUID;

    /// Table that reports the result of processing a memory range capsule.
    pub const MEMORY_RANGE_CAPSULE_GUID: Guid = ConfigurationTable::MEMORY_RANGE_CAPSULE_GUID;

    /// Table that holds JSON configuration data for firmware updates.
    pub const JSON_CONFIG_DATA_GUID: Guid = ConfigurationTable::JSON_CONFIG_DATA_GUID;

    /// Table that holds the JSON payloads of firmware update capsules.
    pub const JSON_CAPSULE_DATA_GUID: Guid = ConfigurationTable::JSON_CAPSULE_DATA_GUID;

    /// Table that holds the results of processing JSON capsules.
    pub const JSON_CAPSULE_RESULT_GUID: Guid = ConfigurationTable::JSON_CAPSULE_RESULT_GUID;

    /// Table of TCG2 events logged after `GetEventLog()` was called.
    pub const TCG2_FINAL_EVENTS_GUID: Guid = ConfigurationTable::TCG2_FINAL_EVENTS_GUID;

    /// Table of confidential computing events logged after `GetEventLog()` was
    /// called.
    pub const CC_FINAL_EVENTS_GUID: Guid = ConfigurationTable::CC_FINAL_EVENTS_GUID;
}

/// This table contains additional information about the UEFI implementation.
#[repr(C)]
#[derive(Debug)]
pub struct PropertiesTable {
    /// Version of the UEFI properties table.
    ///
    /// The only valid version currently is 0x10_000.
    pub version: u32,
    /// Length in bytes of this table.
    ///
    /// The initial version's length is 16.
    pub length: u32,
    /// Memory protection attributes.
    pub memory_protection: MemoryProtectionAttribute,
}

bitflags! {
    /// Flags describing memory protection.
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    pub struct MemoryProtectionAttribute: usize {
        /// If this bit is set, then the UEFI implementation will mark pages
        /// containing data as non-executable.
        const NON_EXECUTABLE_DATA = 1;
    }
}
