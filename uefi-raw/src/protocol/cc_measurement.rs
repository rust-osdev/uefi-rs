// SPDX-License-Identifier: MIT OR Apache-2.0

//! Confidential Computing (CC) measurement protocol (UEFI 2.11, chapter 38).

use super::tcg::EventType;
#[cfg(doc)]
use crate::table::configuration::ConfigurationTable;
use crate::{Boolean, Guid, PhysicalAddress, Status, guid};
use bitflags::bitflags;

/// Version information (`EFI_CC_VERSION`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct CcVersion {
    pub major: u8,
    pub minor: u8,
}

/// Type of the confidential computing technology (`EFI_CC_TYPE`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct CcType {
    /// One of the `TYPE_*` constants. For the values that UEFI 2.11 leaves
    /// vendor specific, firmware uses the ACPI CC types.
    pub r#type: u8,
    /// Vendor-specific subtype.
    pub sub_type: u8,
}

impl CcType {
    /// No confidential computing technology.
    pub const TYPE_NONE: u8 = 0;
    /// AMD Secure Encrypted Virtualization (SEV), an ACPI CC type. Linux and
    /// GRUB use the same value.
    pub const TYPE_AMD_SEV: u8 = 1;
    /// Intel Trust Domain Extensions (TDX).
    pub const TYPE_INTEL_TDX: u8 = 2;
    /// RISC-V Application Processor Trusted Execution Environment (AP-TEE).
    pub const TYPE_RISCV_APTEE: u8 = 3;
    /// Arm Confidential Compute Architecture (CCA), an ACPI CC type.
    pub const TYPE_ARM_CCA: u8 = 4;
}

bitflags! {
    /// Hash algorithms of the protocol (`EFI_CC_EVENT_ALGORITHM_BITMAP`).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[repr(transparent)]
    pub struct CcEventAlgorithmBitmap: u32 {
        /// SHA-256, as defined by EDK2 (not in the UEFI spec).
        const SHA256 = 0x0000_0002;
        /// SHA-384.
        const SHA384 = 0x0000_0004;
        /// SHA-512, as defined by EDK2 (not in the UEFI spec).
        const SHA512 = 0x0000_0008;
    }
}

bitflags! {
    /// Event log formats (`EFI_CC_EVENT_LOG_BITMAP`).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[repr(transparent)]
    pub struct CcEventLogBitmap: u32 {
        /// TCG crypto-agile log format.
        const TCG_2 = 0x0000_0002;
    }
}

/// Event log format (`EFI_CC_EVENT_LOG_FORMAT`).
pub type CcEventLogFormat = CcEventLogBitmap;

/// Index of a CC measurement register (`EFI_CC_MR_INDEX`).
pub type CcMrIndex = u32;

/// Capabilities of the protocol (`EFI_CC_BOOT_SERVICE_CAPABILITY`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct CcBootServiceCapability {
    /// Size of this structure, set by the caller.
    pub size: u8,
    /// Version of this structure.
    pub structure_version: CcVersion,
    /// Version of the protocol.
    pub protocol_version: CcVersion,
    /// Supported hash algorithms.
    pub hash_algorithm_bitmap: CcEventAlgorithmBitmap,
    /// Supported event log formats.
    pub supported_event_logs: CcEventLogBitmap,
    /// Type of the CC technology.
    pub cc_type: CcType,
}

bitflags! {
    /// Flags of [`CcMeasurementProtocol::hash_log_extend_event`]
    /// (`EFI_CC_FLAG_*`).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[repr(transparent)]
    pub struct CcHashLogExtendEventFlags: u64 {
        /// Extend the measurement register without logging the event.
        const EXTEND_ONLY = 0x0000_0000_0000_0001;
        /// The data is a PE/COFF image.
        const PE_COFF_IMAGE = 0x0000_0000_0000_0010;
    }
}

/// Header of a [`CcEvent`] (`EFI_CC_EVENT_HEADER`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C, packed)]
pub struct CcEventHeader {
    /// Size of this header in bytes.
    pub header_size: u32,
    /// Version of this header, see [`Self::VERSION`].
    pub header_version: u16,
    /// Index of the measurement register to extend.
    pub mr_index: CcMrIndex,
    /// Type of the event.
    pub event_type: EventType,
}

impl CcEventHeader {
    /// Current value of [`Self::header_version`].
    pub const VERSION: u16 = 1;
}

/// Event to measure with [`CcMeasurementProtocol::hash_log_extend_event`]
/// (`EFI_CC_EVENT`).
#[derive(Debug)]
#[repr(C, packed)]
pub struct CcEvent {
    /// Size in bytes of the whole event, including the event data.
    pub size: u32,
    pub header: CcEventHeader,
    pub event: [u8; 0],
}

// Compile-time ABI check.
const _: () = {
    assert!(size_of::<CcBootServiceCapability>() == 20);
    assert!(size_of::<CcEventHeader>() == 14);
    // One byte less than `sizeof(EFI_CC_EVENT)`, which counts the first byte
    // of the `Event[1]` member.
    assert!(size_of::<CcEvent>() == 18);
};

/// CC measurement protocol (`EFI_CC_MEASUREMENT_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct CcMeasurementProtocol {
    pub get_capability: unsafe extern "efiapi" fn(
        this: *const Self,
        protocol_capability: *mut CcBootServiceCapability,
    ) -> Status,

    // `*mut Self`: after the first call, the firmware logs new events to the
    // final events table.
    pub get_event_log: unsafe extern "efiapi" fn(
        this: *mut Self,
        event_log_format: CcEventLogFormat,
        event_log_location: *mut PhysicalAddress,
        event_log_last_entry: *mut PhysicalAddress,
        event_log_truncated: *mut Boolean,
    ) -> Status,

    pub hash_log_extend_event: unsafe extern "efiapi" fn(
        this: *mut Self,
        flags: CcHashLogExtendEventFlags,
        data_to_hash: PhysicalAddress,
        data_to_hash_len: u64,
        cc_event: *const CcEvent,
    ) -> Status,

    pub map_pcr_to_mr_index: unsafe extern "efiapi" fn(
        this: *const Self,
        pcr_index: u32,
        mr_index: *mut CcMrIndex,
    ) -> Status,
}

impl CcMeasurementProtocol {
    pub const GUID: Guid = guid!("96751a3d-72f4-41a6-a794-ed5d0e67ae6b");
}

/// Header of the CC final events table (`EFI_CC_FINAL_EVENTS_TABLE`).
///
/// The events logged after the first [`CcMeasurementProtocol::get_event_log`]
/// call follow this header, in the crypto-agile format with MR instead of PCR
/// indices. Its configuration table GUID is
/// [`ConfigurationTable::CC_FINAL_EVENTS_GUID`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct CcFinalEventsTable {
    /// Version of this structure, see [`Self::VERSION`].
    pub version: u64,
    /// Number of events that follow this header.
    pub number_of_events: u64,
}

impl CcFinalEventsTable {
    /// Current value of [`Self::version`].
    pub const VERSION: u64 = 1;
}
