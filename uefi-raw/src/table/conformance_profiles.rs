// SPDX-License-Identifier: MIT OR Apache-2.0

//! Conformance profiles table (UEFI 2.11 section 4.6.4).

#[cfg(doc)]
use crate::table::configuration::ConfigurationTable;
use crate::{Guid, guid};
use core::mem::offset_of;

/// Conformance profiles table (`EFI_CONFORMANCE_PROFILES_TABLE`).
///
/// Lists the conformance profiles that the platform supports. The absence of
/// this table is equivalent to a table that only contains
/// [`ConformanceProfilesTable::UEFI_SPEC_GUID`].
///
/// Its configuration table GUID is
/// [`ConfigurationTable::CONFORMANCE_PROFILES_GUID`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct ConformanceProfilesTable {
    /// Version of the table, must be [`ConformanceProfilesTable::VERSION`].
    pub version: u16,

    /// Number of GUIDs in [`conformance_profiles`].
    ///
    /// [`conformance_profiles`]: Self::conformance_profiles
    pub number_of_profiles: u16,

    /// Array of supported conformance profile GUIDs.
    pub conformance_profiles: [Guid; 0],
}

impl ConformanceProfilesTable {
    /// Current version of the table.
    pub const VERSION: u16 = 0x1;

    /// Conformance profile defined by the UEFI specification (section 2.6).
    pub const UEFI_SPEC_GUID: Guid = guid!("523c91af-a195-4382-818d-295fe4006465");
}

const _: () = {
    assert!(offset_of!(ConformanceProfilesTable, conformance_profiles) == 4);
    assert!(size_of::<ConformanceProfilesTable>() == 4);
};
