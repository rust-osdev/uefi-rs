// SPDX-License-Identifier: MIT OR Apache-2.0

//! MP Services protocol. See PI 1.8 volume 2 section 13.4.

use crate::{Boolean, Event, Guid, Status, guid};
use core::ffi::c_void;
use core::fmt::{self, Debug, Formatter};
use core::mem::offset_of;

/// Function that runs on an AP (`EFI_AP_PROCEDURE`).
pub type ApProcedure = unsafe extern "efiapi" fn(procedure_argument: *mut c_void);

bitflags::bitflags! {
    /// Role and state of a processor (`StatusFlag` of
    /// `EFI_PROCESSOR_INFORMATION`).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[repr(transparent)]
    pub struct ProcessorStatusFlags: u32 {
        /// The processor is the BSP. Otherwise, it is an AP.
        const AS_BSP = 0x0000_0001;
        /// The processor is enabled.
        const ENABLED = 0x0000_0002;
        /// The processor is healthy.
        const HEALTH_STATUS = 0x0000_0004;
    }
}

/// Physical location of a processor (`EFI_CPU_PHYSICAL_LOCATION`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct CpuPhysicalLocation {
    /// Zero-based package number.
    pub package: u32,
    /// Zero-based core number within the package.
    pub core: u32,
    /// Zero-based thread number within the core.
    pub thread: u32,
}

/// Six-level physical location of a processor
/// (`EFI_CPU_PHYSICAL_LOCATION2`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct CpuPhysicalLocation2 {
    /// Zero-based package number.
    pub package: u32,
    /// Zero-based module number within the package.
    pub module: u32,
    /// Zero-based tile number within the module.
    pub tile: u32,
    /// Zero-based die number within the tile.
    pub die: u32,
    /// Zero-based core number within the die.
    pub core: u32,
    /// Zero-based thread number within the core.
    pub thread: u32,
}

/// Extended processor information (`EXTENDED_PROCESSOR_INFORMATION`).
#[derive(Clone, Copy)]
#[repr(C)]
pub union ExtendedProcessorInformation {
    /// Six-level physical location of the processor.
    pub location2: CpuPhysicalLocation2,
}

impl Debug for ExtendedProcessorInformation {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // The firmware fills the union only on request, so it may be
        // uninitialized.
        f.debug_struct("ExtendedProcessorInformation")
            .finish_non_exhaustive()
    }
}

/// MP-related information about a processor (`EFI_PROCESSOR_INFORMATION`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct ProcessorInformation {
    /// Unique processor ID assigned by the hardware.
    pub processor_id: u64,
    /// Role and state of the processor.
    pub status_flag: ProcessorStatusFlags,
    /// Physical location of the processor.
    pub location: CpuPhysicalLocation,
    /// Extended information of the processor.
    ///
    /// Only filled if [`MpServicesProtocol::CPU_V2_EXTENDED_TOPOLOGY`] is set
    /// in the processor number passed to `get_processor_info`.
    pub extended_information: ExtendedProcessorInformation,
}

const _: () = {
    assert!(size_of::<CpuPhysicalLocation>() == 12);
    assert!(size_of::<CpuPhysicalLocation2>() == 24);
    assert!(size_of::<ExtendedProcessorInformation>() == 24);
    assert!(size_of::<ProcessorInformation>() == 48);
    assert!(offset_of!(ProcessorInformation, status_flag) == 8);
    assert!(offset_of!(ProcessorInformation, location) == 12);
    assert!(offset_of!(ProcessorInformation, extended_information) == 24);
};

/// MP Services protocol (`EFI_MP_SERVICES_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct MpServicesProtocol {
    pub get_number_of_processors: unsafe extern "efiapi" fn(
        this: *const Self,
        number_of_processors: *mut usize,
        number_of_enabled_processors: *mut usize,
    ) -> Status,
    /// Gets information about a processor.
    ///
    /// `processor_number` is a value, as in the spec text and in firmware.
    /// Only the spec prototype declares it as a pointer.
    pub get_processor_info: unsafe extern "efiapi" fn(
        this: *const Self,
        processor_number: usize,
        processor_info_buffer: *mut ProcessorInformation,
    ) -> Status,
    /// Runs `procedure` on all enabled APs.
    ///
    /// If `failed_cpu_list` is not null, the firmware may store a pool
    /// allocation in it that the caller must free. The list ends with
    /// [`MpServicesProtocol::END_OF_CPU_LIST`].
    pub startup_all_aps: unsafe extern "efiapi" fn(
        this: *mut Self,
        procedure: ApProcedure,
        single_thread: Boolean,
        wait_event: Event,
        timeout_in_micro_seconds: usize,
        procedure_argument: *mut c_void,
        failed_cpu_list: *mut *mut usize,
    ) -> Status,
    pub startup_this_ap: unsafe extern "efiapi" fn(
        this: *mut Self,
        procedure: ApProcedure,
        processor_number: usize,
        wait_event: Event,
        timeout_in_microseconds: usize,
        procedure_argument: *mut c_void,
        finished: *mut Boolean,
    ) -> Status,
    pub switch_bsp: unsafe extern "efiapi" fn(
        this: *mut Self,
        processor_number: usize,
        enable_old_bsp: Boolean,
    ) -> Status,
    /// Enables or disables an AP.
    ///
    /// `health_flag` may be null. Only its
    /// [`ProcessorStatusFlags::HEALTH_STATUS`] bit is used.
    pub enable_disable_ap: unsafe extern "efiapi" fn(
        this: *mut Self,
        processor_number: usize,
        enable_ap: Boolean,
        health_flag: *const ProcessorStatusFlags,
    ) -> Status,
    pub who_am_i:
        unsafe extern "efiapi" fn(this: *const Self, processor_number: *mut usize) -> Status,
}

impl MpServicesProtocol {
    pub const GUID: Guid = guid!("3fdda605-a76e-4f46-ad29-12f4531b3d08");

    /// Flag for the processor number of `get_processor_info` to request
    /// [`ProcessorInformation::extended_information`].
    pub const CPU_V2_EXTENDED_TOPOLOGY: usize = 1 << 24;

    /// End marker of the failed CPU list of `startup_all_aps`.
    pub const END_OF_CPU_LIST: usize = 0xffff_ffff;
}
