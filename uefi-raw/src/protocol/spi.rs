// SPDX-License-Identifier: MIT OR Apache-2.0

//! SPI protocol stack. See PI 1.8 volume 5 section 18.2.

use crate::protocol::device_path::DevicePathProtocol;
use crate::{Boolean, Char16, Guid, Status, guid};
use bitflags::bitflags;
use core::ffi::c_void;

/// Sets the chip select pin of a SPI peripheral (`EFI_SPI_CHIP_SELECT`).
pub type SpiChipSelectFn =
    unsafe extern "efiapi" fn(spi_peripheral: *const SpiPeripheral, pin_value: Boolean) -> Status;

/// Sets up the clock generator for a SPI peripheral (`EFI_SPI_CLOCK`).
///
/// The spec declares `clock_hz` as `IN`, but the function writes the clock
/// frequency that it actually selected back to it.
pub type SpiClockFn =
    unsafe extern "efiapi" fn(spi_peripheral: *const SpiPeripheral, clock_hz: *mut u32) -> Status;

/// Datasheet properties of a SPI chip (`EFI_SPI_PART`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct SpiPart {
    pub vendor: *const Char16,
    pub part_number: *const Char16,
    /// Minimum bus clock frequency in Hz, or 0 if unspecified.
    pub min_clock_hz: u32,
    /// Maximum bus clock frequency in Hz.
    pub max_clock_hz: u32,
    /// True if a high level asserts the chip select.
    pub chip_select_polarity: Boolean,
}

bitflags! {
    /// Bus widths that a SPI peripheral is wired for
    /// (`SPI_PART_SUPPORTS_*` values of [`SpiPeripheral::attributes`]).
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct SpiPeripheralAttributes: u32 {
        const SUPPORTS_2_BIT_DATA_BUS_WIDTH = 0x0000_0001;
        const SUPPORTS_4_BIT_DATA_BUS_WIDTH = 0x0000_0002;
        const SUPPORTS_8_BIT_DATA_BUS_WIDTH = 0x0000_0004;
    }
}

/// Board-specific properties of a SPI chip (`EFI_SPI_PERIPHERAL`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct SpiPeripheral {
    /// Next peripheral on the same bus, or null for the last one.
    pub next_spi_peripheral: *const Self,
    pub friendly_name: *const Char16,
    /// GUID under which the SPI bus layer installs the `SpiIoProtocol` for
    /// this peripheral.
    pub spi_peripheral_driver_guid: *const Guid,
    pub spi_part: *const SpiPart,
    /// Maximum clock frequency in Hz if lower than the one of `spi_part`,
    /// or 0.
    pub max_clock_hz: u32,
    /// Clock level when idle: false for low, true for high.
    pub clock_polarity: Boolean,
    /// Clock delay after chip select: false for a full, true for a half
    /// clock cycle.
    pub clock_phase: Boolean,
    pub attributes: SpiPeripheralAttributes,
    /// Vendor-specific configuration data.
    pub configuration_data: *const c_void,
    pub spi_bus: *const SpiBus,
    /// Board-specific chip select function, or `None` to use the one of the
    /// SPI host controller.
    pub chip_select: Option<SpiChipSelectFn>,
    /// Context for the chip select function.
    pub chip_select_parameter: *mut c_void,
}

/// Board-specific description of a SPI bus (`EFI_SPI_BUS`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct SpiBus {
    pub friendly_name: *const Char16,
    /// First peripheral on the bus, or null if there is none.
    pub peripheral_list: *const SpiPeripheral,
    /// Device path of the SPI host controller.
    pub controller_path: *const DevicePathProtocol,
    /// Board-specific clock function, or `None` to use the one of the SPI
    /// host controller.
    pub clock: Option<SpiClockFn>,
    /// Context for the clock function.
    pub clock_parameter: *mut c_void,
}

/// Board database of all SPI buses (`EFI_SPI_CONFIGURATION_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct SpiConfigurationProtocol {
    pub bus_count: u32,
    /// Array of `bus_count` bus pointers.
    pub bus_list: *const *const SpiBus,
}

impl SpiConfigurationProtocol {
    pub const GUID: Guid = guid!("85a6d3e6-b65b-4afc-b38f-c6d54af6ddc8");
}

/// Security features of a legacy SPI flash controller
/// (`EFI_LEGACY_SPI_CONTROLLER_PROTOCOL`).
///
/// The `blocks_to_protect` parameters count 4 KiB blocks.
#[derive(Debug)]
#[repr(C)]
pub struct LegacySpiControllerProtocol {
    /// Highest offset above the BIOS base address that protection can cover.
    pub maximum_offset: u32,
    /// Maximum number of bytes that one range register can protect.
    pub maximum_range_bytes: u32,
    pub range_register_count: u32,
    pub erase_block_opcode:
        unsafe extern "efiapi" fn(this: *mut Self, erase_block_opcode: u8) -> Status,
    pub write_status_prefix:
        unsafe extern "efiapi" fn(this: *mut Self, write_status_prefix: u8) -> Status,
    pub bios_base_address:
        unsafe extern "efiapi" fn(this: *mut Self, bios_base_address: u32) -> Status,
    pub clear_spi_protect: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
    pub is_range_protected: unsafe extern "efiapi" fn(
        this: *const Self,
        bios_address: u32,
        blocks_to_protect: u32,
    ) -> Boolean,
    pub protect_next_range: unsafe extern "efiapi" fn(
        this: *mut Self,
        bios_address: u32,
        blocks_to_protect: u32,
    ) -> Status,
    pub lock_controller: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
}

impl LegacySpiControllerProtocol {
    pub const GUID: Guid = guid!("39136fc7-1a11-49de-bf35-0e78ddb524fc");
}

// Compile-time ABI checks, derived from the C definitions.
const _: () = {
    use core::mem::offset_of;

    #[cfg(target_pointer_width = "64")]
    {
        assert!(size_of::<SpiPart>() == 32);
        assert!(offset_of!(SpiPart, chip_select_polarity) == 24);
        assert!(size_of::<SpiPeripheral>() == 80);
        assert!(offset_of!(SpiPeripheral, clock_phase) == 37);
        assert!(offset_of!(SpiPeripheral, attributes) == 40);
        assert!(offset_of!(SpiPeripheral, chip_select) == 64);
    }
    #[cfg(target_pointer_width = "32")]
    {
        assert!(size_of::<SpiPart>() == 20);
        assert!(offset_of!(SpiPart, chip_select_polarity) == 16);
        assert!(size_of::<SpiPeripheral>() == 44);
        assert!(offset_of!(SpiPeripheral, clock_phase) == 21);
        assert!(offset_of!(SpiPeripheral, attributes) == 24);
        assert!(offset_of!(SpiPeripheral, chip_select) == 36);
    }
};
