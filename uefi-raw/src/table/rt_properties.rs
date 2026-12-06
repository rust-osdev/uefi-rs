// SPDX-License-Identifier: MIT OR Apache-2.0

//! Runtime properties table (UEFI 2.11 section 4.6.2).

#[cfg(doc)]
use crate::table::configuration::ConfigurationTable;
use bitflags::bitflags;

/// Runtime properties table (`EFI_RT_PROPERTIES_TABLE`).
///
/// A platform publishes this configuration table if it no longer supports all
/// runtime services after `ExitBootServices()`. It is only a hint: unsupported
/// services must still be callable and return [`Status::UNSUPPORTED`], or
/// simply return if they have no return value, like `ResetSystem()`.
///
/// Its configuration table GUID is [`ConfigurationTable::RT_PROPERTIES_GUID`].
///
/// [`Status::UNSUPPORTED`]: crate::Status::UNSUPPORTED
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct RtPropertiesTable {
    /// Version of the table, must be [`RtPropertiesTable::VERSION`].
    pub version: u16,

    /// Size in bytes of the entire table, must be 8.
    pub length: u16,

    /// Runtime services that are supported after `ExitBootServices()`.
    pub runtime_services_supported: RtSupported,
}

impl RtPropertiesTable {
    /// Current version of the table.
    pub const VERSION: u16 = 0x1;
}

const _: () = assert!(size_of::<RtPropertiesTable>() == 8);

bitflags! {
    /// Runtime services that are supported after `ExitBootServices()`, as
    /// reported in [`RtPropertiesTable::runtime_services_supported`].
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[repr(transparent)]
    pub struct RtSupported: u32 {
        /// `GetTime()` is supported.
        const GET_TIME = 0x0001;
        /// `SetTime()` is supported.
        const SET_TIME = 0x0002;
        /// `GetWakeupTime()` is supported.
        const GET_WAKEUP_TIME = 0x0004;
        /// `SetWakeupTime()` is supported.
        const SET_WAKEUP_TIME = 0x0008;
        /// `GetVariable()` is supported.
        const GET_VARIABLE = 0x0010;
        /// `GetNextVariableName()` is supported.
        const GET_NEXT_VARIABLE_NAME = 0x0020;
        /// `SetVariable()` is supported.
        const SET_VARIABLE = 0x0040;
        /// `SetVirtualAddressMap()` is supported.
        const SET_VIRTUAL_ADDRESS_MAP = 0x0080;
        /// `ConvertPointer()` is supported.
        const CONVERT_POINTER = 0x0100;
        /// `GetNextHighMonotonicCount()` is supported.
        const GET_NEXT_HIGH_MONOTONIC_COUNT = 0x0200;
        /// `ResetSystem()` is supported.
        const RESET_SYSTEM = 0x0400;
        /// `UpdateCapsule()` is supported.
        const UPDATE_CAPSULE = 0x0800;
        /// `QueryCapsuleCapabilities()` is supported.
        const QUERY_CAPSULE_CAPABILITIES = 0x1000;
        /// `QueryVariableInfo()` is supported.
        const QUERY_VARIABLE_INFO = 0x2000;
    }
}
