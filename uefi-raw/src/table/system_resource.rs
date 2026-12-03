// SPDX-License-Identifier: MIT OR Apache-2.0

//! EFI System Resource Table (ESRT, UEFI 2.11 section 23.4).

use crate::capsule::CapsuleFlags;
use crate::protocol::firmware_management::LastAttemptStatus;
#[cfg(doc)]
use crate::table::configuration::ConfigurationTable;
use crate::{Guid, newtype_enum};
use core::mem::offset_of;

/// EFI System Resource Table (`EFI_SYSTEM_RESOURCE_TABLE`).
///
/// Lists the system and device firmware resources that can be updated with
/// capsules, together with the status of the last update attempt.
///
/// Its configuration table GUID is [`ConfigurationTable::ESRT_GUID`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct SystemResourceTable {
    /// Number of entries in [`entries`], must not be zero.
    ///
    /// [`entries`]: Self::entries
    pub fw_resource_count: u32,

    /// Maximum number of entries that fit into the table without
    /// reallocating it, must not be zero.
    pub fw_resource_count_max: u32,

    /// Version of the entries, see
    /// [`SystemResourceTable::FIRMWARE_RESOURCE_VERSION`].
    pub fw_resource_version: u64,

    /// Array of firmware resource entries.
    pub entries: [SystemResourceEntry; 0],
}

impl SystemResourceTable {
    /// Current version of [`SystemResourceEntry`].
    pub const FIRMWARE_RESOURCE_VERSION: u64 = 1;
}

const _: () = {
    assert!(offset_of!(SystemResourceTable, entries) == 16);
    assert!(size_of::<SystemResourceTable>() == 16);
};

/// Entry of the [`SystemResourceTable`] (`EFI_SYSTEM_RESOURCE_ENTRY`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct SystemResourceEntry {
    /// Identifies the firmware component. Unique within the table.
    pub fw_class: Guid,

    /// Type of the firmware resource.
    pub fw_type: EsrtFwType,

    /// Current version of the firmware resource. Larger is newer.
    pub fw_version: u32,

    /// Lowest version to which the firmware resource can be rolled back.
    pub lowest_supported_fw_version: u32,

    /// Capsule flags (bits `0..=15`) that will be set in the capsule header.
    pub capsule_flags: CapsuleFlags,

    /// Last firmware version for which an update was attempted.
    pub last_attempt_version: u32,

    /// Result of the last update attempt.
    pub last_attempt_status: LastAttemptStatus,
}

const _: () = {
    assert!(offset_of!(SystemResourceEntry, fw_type) == 16);
    assert!(offset_of!(SystemResourceEntry, last_attempt_status) == 36);
    assert!(size_of::<SystemResourceEntry>() == 40);
};

newtype_enum! {
    /// Type of a firmware resource in the [`SystemResourceTable`]
    /// (`ESRT_FW_TYPE_*`).
    #[derive(Default)]
    pub enum EsrtFwType: u32 => {
        /// Unknown firmware type.
        UNKNOWN = 0x0000_0000,
        /// System firmware.
        SYSTEM_FIRMWARE = 0x0000_0001,
        /// Device firmware.
        DEVICE_FIRMWARE = 0x0000_0002,
        /// UEFI driver.
        UEFI_DRIVER = 0x0000_0003,
    }
}
