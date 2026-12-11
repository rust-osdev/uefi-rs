// SPDX-License-Identifier: MIT OR Apache-2.0

//! Multi-processor management protocols.
//!
//! On any system with more than one logical processor we can categorize them as:
//!
//! * BSP — bootstrap processor, executes modules that are necessary for booting the system
//! * AP — application processor, any processor other than the bootstrap processor
//!
//! This module contains protocols that provide a generalized way of performing the following tasks on these logical processors:
//!
//! * retrieving information of multi-processor environment and MP-related status of specific processors
//! * dispatching user-provided function to APs
//! * maintaining MP-related processor status

use crate::data_types::Event;
use crate::proto::unsafe_protocol;
use crate::{Result, StatusExt};
use core::ffi::c_void;
use core::mem::MaybeUninit;
use core::ptr;
use core::time::Duration;
use uefi_raw::Boolean;
use uefi_raw::protocol::mp::{MpServicesProtocol, ProcessorStatusFlags};

pub use uefi_raw::protocol::mp::{CpuPhysicalLocation, CpuPhysicalLocation2};

/// Callback to be called on the AP.
pub type Procedure = extern "efiapi" fn(*mut c_void);

/// Information about number of logical processors on the platform.
#[derive(Default, Debug)]
pub struct ProcessorCount {
    /// Total number of processors (including BSP).
    pub total: usize,
    /// Number of processors (including BSP) that are currently enabled.
    pub enabled: usize,
}

/// Flag for [`MpServices::get_processor_info`] requesting the extended
/// topology in [`ProcessorInformation::extended_information`].
///
/// Corresponds to `CPU_V2_EXTENDED_TOPOLOGY` in the PI specification.
pub const CPU_V2_EXTENDED_TOPOLOGY: usize = MpServicesProtocol::CPU_V2_EXTENDED_TOPOLOGY;

/// Information about processor on the platform.
#[repr(C)]
#[derive(Default, Debug)]
pub struct ProcessorInformation {
    /// Unique processor ID determined by system hardware.
    pub processor_id: u64,
    /// Flags indicating BSP, enabled and healthy status.
    status_flag: ProcessorStatusFlags,
    /// Physical location of the processor.
    pub location: CpuPhysicalLocation,
    /// Extended physical location of the processor.
    ///
    /// Only filled by the firmware if [`CPU_V2_EXTENDED_TOPOLOGY`] is set in
    /// the processor number passed to [`MpServices::get_processor_info`].
    // The PI spec wraps this in EXTENDED_PROCESSOR_INFORMATION, a union with
    // Location2 as its only member; the wrapper is skipped here.
    pub extended_information: CpuPhysicalLocation2,
}

impl ProcessorInformation {
    /// Returns `true` if the processor is playing the role of BSP.
    #[must_use]
    pub const fn is_bsp(&self) -> bool {
        self.status_flag.contains(ProcessorStatusFlags::AS_BSP)
    }

    /// Returns `true` if the processor is enabled.
    #[must_use]
    pub const fn is_enabled(&self) -> bool {
        self.status_flag.contains(ProcessorStatusFlags::ENABLED)
    }

    /// Returns `true` if the processor is healthy.
    #[must_use]
    pub const fn is_healthy(&self) -> bool {
        self.status_flag
            .contains(ProcessorStatusFlags::HEALTH_STATUS)
    }
}

/// MP Services [`Protocol`].
///
/// Protocol that provides services needed for multi-processor management.
///
/// [`Protocol`]: uefi::proto::Protocol
#[derive(Debug)]
#[repr(transparent)]
#[unsafe_protocol(MpServicesProtocol::GUID)]
pub struct MpServices(MpServicesProtocol);

impl MpServices {
    /// Retrieves the number of logical processors and the number of enabled logical processors in the system.
    pub fn get_number_of_processors(&self) -> Result<ProcessorCount> {
        let mut total: usize = 0;
        let mut enabled: usize = 0;
        // SAFETY: `self.0` is a valid protocol instance, and both output
        // pointers are valid for writes.
        unsafe { (self.0.get_number_of_processors)(&self.0, &mut total, &mut enabled) }
            .to_result_with_val(|| ProcessorCount { total, enabled })
    }

    /// Gets detailed information on the requested processor at the instant this call is made.
    ///
    /// Set [`CPU_V2_EXTENDED_TOPOLOGY`] in `processor_number` to also
    /// retrieve [`ProcessorInformation::extended_information`].
    pub fn get_processor_info(&self, processor_number: usize) -> Result<ProcessorInformation> {
        // Zeroed, so that the extended information is initialized even if
        // the firmware does not fill it.
        let mut info = MaybeUninit::<uefi_raw::protocol::mp::ProcessorInformation>::zeroed();
        // SAFETY: `self.0` is a valid protocol instance, and `info` is valid
        // for writes.
        unsafe { (self.0.get_processor_info)(&self.0, processor_number, info.as_mut_ptr()) }
            .to_result_with_val(|| {
                // SAFETY: All fields are plain integers, so the zeroed or
                // firmware-filled value is fully initialized.
                let info = unsafe { info.assume_init() };
                ProcessorInformation {
                    processor_id: info.processor_id,
                    status_flag: info.status_flag,
                    location: info.location,
                    // SAFETY: `location2` is the only union member and
                    // initialized, see above.
                    extended_information: unsafe { info.extended_information.location2 },
                }
            })
    }

    /// Executes provided function on all APs.
    #[expect(
        clippy::not_unsafe_ptr_arg_deref,
        reason = "the firmware only passes `procedure_argument` on to `procedure`"
    )]
    pub fn startup_all_aps(
        &self,
        single_thread: bool,
        procedure: Procedure,
        procedure_argument: *mut c_void,
        event: Option<Event>,
        timeout: Option<Duration>,
    ) -> Result {
        let timeout_arg = match timeout {
            Some(timeout) => timeout.as_micros().try_into().unwrap(),
            None => 0,
        };

        let event_arg = match event {
            Some(event) => event.as_ptr(),
            None => ptr::null_mut(),
        };

        // SAFETY: `self.0` is a valid protocol instance, which the firmware
        // only reads. A null `failed_cpu_list` is allowed.
        unsafe {
            (self.0.startup_all_aps)(
                ptr::from_ref(&self.0).cast_mut(),
                procedure,
                Boolean::from(single_thread),
                event_arg,
                timeout_arg,
                procedure_argument,
                ptr::null_mut(),
            )
        }
        .to_result()
    }

    /// Executes provided function on a specific AP in blocking mode.
    #[expect(
        clippy::not_unsafe_ptr_arg_deref,
        reason = "the firmware only passes `procedure_argument` on to `procedure`"
    )]
    pub fn startup_this_ap(
        &self,
        processor_number: usize,
        procedure: Procedure,
        procedure_argument: *mut c_void,
        event: Option<Event>,
        timeout: Option<Duration>,
    ) -> Result {
        let timeout_arg = match timeout {
            Some(timeout) => timeout.as_micros().try_into().unwrap(),
            None => 0,
        };

        let event_arg = match event {
            Some(event) => event.as_ptr(),
            None => ptr::null_mut(),
        };

        // SAFETY: `self.0` is a valid protocol instance, which the firmware
        // only reads. A null `finished` is allowed.
        unsafe {
            (self.0.startup_this_ap)(
                ptr::from_ref(&self.0).cast_mut(),
                procedure,
                processor_number,
                event_arg,
                timeout_arg,
                procedure_argument,
                ptr::null_mut(),
            )
        }
        .to_result()
    }

    /// Switches the requested AP to be the BSP from that point onward.
    pub fn switch_bsp(&self, processor_number: usize, enable_old_bsp: bool) -> Result {
        // SAFETY: `self.0` is a valid protocol instance, which the firmware
        // only reads.
        unsafe {
            (self.0.switch_bsp)(
                ptr::from_ref(&self.0).cast_mut(),
                processor_number,
                Boolean::from(enable_old_bsp),
            )
        }
        .to_result()
    }

    /// Enables or disables an AP from this point onward.
    ///
    /// The `healthy` argument can be used to specify the new health status of the AP.
    pub fn enable_disable_ap(
        &self,
        processor_number: usize,
        enable_ap: bool,
        healthy: Option<bool>,
    ) -> Result {
        let health_flag = healthy.map(|healthy| {
            let mut flags = ProcessorStatusFlags::empty();
            flags.set(ProcessorStatusFlags::HEALTH_STATUS, healthy);
            flags
        });
        let health_flag_ptr = health_flag.as_ref().map_or(ptr::null(), ptr::from_ref);
        // SAFETY: `self.0` is a valid protocol instance, which the firmware
        // only reads. `health_flag_ptr` is null or valid for reads.
        unsafe {
            (self.0.enable_disable_ap)(
                ptr::from_ref(&self.0).cast_mut(),
                processor_number,
                Boolean::from(enable_ap),
                health_flag_ptr,
            )
        }
        .to_result()
    }

    /// Gets the handle number of the caller processor.
    pub fn who_am_i(&self) -> Result<usize> {
        let mut processor_number: usize = 0;
        // SAFETY: `self.0` is a valid protocol instance, and
        // `processor_number` is valid for writes.
        unsafe { (self.0.who_am_i)(&self.0, &mut processor_number) }
            .to_result_with_val(|| processor_number)
    }
}
