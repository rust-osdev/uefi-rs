// SPDX-License-Identifier: MIT OR Apache-2.0

//! SPI protocol stack. See PI 1.8 volume 5 section 18.2.

use crate::protocol::device_path::DevicePathProtocol;
use crate::{Boolean, Char16, Guid, Status, guid, newtype_enum};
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
    /// GUID under which the SPI bus layer installs the [`SpiIoProtocol`] for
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

newtype_enum! {
    /// Direction of the data flow of a SPI transaction
    /// (`EFI_SPI_TRANSACTION_TYPE`).
    pub enum SpiTransactionType: i32 => {
        /// Write and read the same number of bytes at the same time.
        FULL_DUPLEX = 0,
        WRITE_ONLY = 1,
        READ_ONLY = 2,
        /// Write control data such as an opcode, then read.
        WRITE_THEN_READ = 3,
    }
}

/// A SPI transaction for the host controller (`EFI_SPI_BUS_TRANSACTION`).
///
/// Each frame in the buffers takes 1, 2, or 4 bytes for frame sizes of up to
/// 8, 16, or 32 bits, with the frame in the least significant bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct SpiBusTransaction {
    pub spi_peripheral: *const SpiPeripheral,
    pub transaction_type: SpiTransactionType,
    /// Enables debug output for this transaction only.
    pub debug_transaction: Boolean,
    /// Bus width in bits: 1, 2, or 4.
    pub bus_width: u32,
    /// Frame size in bits: 1 to 32.
    pub frame_size: u32,
    /// Size of `write_buffer` in bytes.
    pub write_bytes: u32,
    pub write_buffer: *const u8,
    /// Size of `read_buffer` in bytes.
    pub read_bytes: u32,
    pub read_buffer: *mut u8,
}

bitflags! {
    /// Capabilities of a SPI I/O instance ([`SpiIoProtocol::attributes`]).
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct SpiIoAttributes: u32 {
        const SUPPORTS_2_BIT_DATA_BUS_WIDTH = 0x0000_0001;
        const SUPPORTS_4_BIT_DATA_BUS_WIDTH = 0x0000_0002;
        const SUPPORTS_8_BIT_DATA_BUS_WIDTH = 0x0000_0004;
        /// `maximum_transfer_bytes` includes the opcode byte.
        const TRANSFER_SIZE_INCLUDES_OPCODE = 0x0000_0008;
        /// `maximum_transfer_bytes` includes the 3 address bytes.
        const TRANSFER_SIZE_INCLUDES_ADDRESS = 0x0000_0010;
    }
}

/// Performs transactions with one SPI peripheral (`EFI_SPI_IO_PROTOCOL`).
///
/// The protocol has no fixed GUID. The SPI bus layer installs it under the
/// [`SpiPeripheral::spi_peripheral_driver_guid`] of the peripheral.
#[derive(Debug)]
#[repr(C)]
pub struct SpiIoProtocol {
    pub spi_peripheral: *const SpiPeripheral,
    pub original_spi_peripheral: *const SpiPeripheral,
    /// Bit `n - 1` is set if frames of `n` bits are supported.
    pub frame_size_support_mask: u32,
    pub maximum_transfer_bytes: u32,
    pub attributes: SpiIoAttributes,
    pub legacy_spi_protocol: *const LegacySpiControllerProtocol,
    /// See [`SpiBusTransaction`] for the parameters. A `clock_hz` of 0
    /// selects the highest frequency that the controller and part support.
    pub transaction: unsafe extern "efiapi" fn(
        this: *mut Self,
        transaction_type: SpiTransactionType,
        debug_transaction: Boolean,
        clock_hz: u32,
        bus_width: u32,
        frame_size: u32,
        write_bytes: u32,
        write_buffer: *const u8,
        read_bytes: u32,
        read_buffer: *mut u8,
    ) -> Status,
    pub update_spi_peripheral:
        unsafe extern "efiapi" fn(this: *mut Self, spi_peripheral: *const SpiPeripheral) -> Status,
}

bitflags! {
    /// Capabilities of a SPI host controller ([`SpiHcProtocol::attributes`]).
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct SpiHcAttributes: u32 {
        const SUPPORTS_WRITE_ONLY_OPERATIONS = 0x0000_0001;
        const SUPPORTS_READ_ONLY_OPERATIONS = 0x0000_0002;
        const SUPPORTS_WRITE_THEN_READ_OPERATIONS = 0x0000_0004;
        /// The controller expects transmit frames in the most significant
        /// bits.
        const TX_FRAME_IN_MOST_SIGNIFICANT_BITS = 0x0000_0008;
        /// The controller returns receive frames in the most significant
        /// bits.
        const RX_FRAME_IN_MOST_SIGNIFICANT_BITS = 0x0000_0010;
        const SUPPORTS_2_BIT_DATA_BUS_WIDTH = 0x0000_0020;
        const SUPPORTS_4_BIT_DATA_BUS_WIDTH = 0x0000_0040;
        const SUPPORTS_8_BIT_DATA_BUS_WIDTH = 0x0000_0080;
        /// `maximum_transfer_bytes` includes the opcode byte.
        const TRANSFER_SIZE_INCLUDES_OPCODE = 0x0000_0100;
        /// `maximum_transfer_bytes` includes the 3 address bytes.
        const TRANSFER_SIZE_INCLUDES_ADDRESS = 0x0000_0200;
    }
}

/// Low-level access to a SPI host controller for the SPI bus layer
/// (`EFI_SPI_HC_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct SpiHcProtocol {
    pub attributes: SpiHcAttributes,
    /// Bit `n - 1` is set if frames of `n` bits are supported.
    pub frame_size_support_mask: u32,
    pub maximum_transfer_bytes: u32,
    pub chip_select: unsafe extern "efiapi" fn(
        this: *mut Self,
        spi_peripheral: *const SpiPeripheral,
        pin_value: Boolean,
    ) -> Status,
    /// Writes the selected frequency back to `clock_hz`.
    pub clock: unsafe extern "efiapi" fn(
        this: *mut Self,
        spi_peripheral: *const SpiPeripheral,
        clock_hz: *mut u32,
    ) -> Status,
    pub transaction: unsafe extern "efiapi" fn(
        this: *mut Self,
        bus_transaction: *const SpiBusTransaction,
    ) -> Status,
}

impl SpiHcProtocol {
    pub const GUID: Guid = guid!("c74e5db2-fa96-4ae2-b399-15977fe3002d");
}

/// Reads, writes, and erases a SPI NOR flash chip
/// (`EFI_SPI_NOR_FLASH_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct SpiNorFlashProtocol {
    pub spi_peripheral: *const SpiPeripheral,
    /// Flash size in bytes.
    pub flash_size: u32,
    /// Manufacturer ID and device ID.
    pub device_id: [u8; 3],
    /// Erase block size in bytes.
    pub erase_block_bytes: u32,
    /// Reads the manufacturer ID and device ID into a 3-byte buffer.
    pub get_flash_id: unsafe extern "efiapi" fn(this: *const Self, buffer: *mut u8) -> Status,
    pub read_data: unsafe extern "efiapi" fn(
        this: *const Self,
        flash_address: u32,
        length_in_bytes: u32,
        buffer: *mut u8,
    ) -> Status,
    /// Like `read_data`, but at a low clock frequency.
    pub lf_read_data: unsafe extern "efiapi" fn(
        this: *const Self,
        flash_address: u32,
        length_in_bytes: u32,
        buffer: *mut u8,
    ) -> Status,
    pub read_status: unsafe extern "efiapi" fn(
        this: *const Self,
        length_in_bytes: u32,
        flash_status: *mut u8,
    ) -> Status,
    pub write_status: unsafe extern "efiapi" fn(
        this: *mut Self,
        length_in_bytes: u32,
        flash_status: *const u8,
    ) -> Status,
    pub write_data: unsafe extern "efiapi" fn(
        this: *mut Self,
        flash_address: u32,
        length_in_bytes: u32,
        buffer: *const u8,
    ) -> Status,
    /// Erases `block_count` 4 KiB blocks, starting with the block that
    /// contains `flash_address`.
    pub erase:
        unsafe extern "efiapi" fn(this: *mut Self, flash_address: u32, block_count: u32) -> Status,
}

impl SpiNorFlashProtocol {
    pub const GUID: Guid = guid!("b57ec3fe-f833-4ba6-8578-2a7d6a87444b");
}

/// [`SpiNorFlashProtocol`] with the security features of a legacy SPI flash
/// controller (`EFI_LEGACY_SPI_FLASH_PROTOCOL`).
///
/// The `blocks_to_protect` parameters count 4 KiB blocks.
#[derive(Debug)]
#[repr(C)]
pub struct LegacySpiFlashProtocol {
    pub flash_protocol: SpiNorFlashProtocol,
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

impl LegacySpiFlashProtocol {
    pub const GUID: Guid = guid!("f01bed57-04bc-4f3f-9660-d6f2ea228259");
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
        assert!(size_of::<SpiBusTransaction>() == 56);
        assert!(offset_of!(SpiBusTransaction, debug_transaction) == 12);
        assert!(offset_of!(SpiBusTransaction, write_buffer) == 32);
        assert!(offset_of!(SpiBusTransaction, read_buffer) == 48);
        assert!(size_of::<SpiIoProtocol>() == 56);
        assert!(offset_of!(SpiIoProtocol, legacy_spi_protocol) == 32);
        assert!(size_of::<SpiHcProtocol>() == 40);
        assert!(offset_of!(SpiHcProtocol, chip_select) == 16);
        assert!(size_of::<SpiNorFlashProtocol>() == 80);
        assert!(offset_of!(SpiNorFlashProtocol, device_id) == 12);
        assert!(offset_of!(SpiNorFlashProtocol, erase_block_bytes) == 16);
        assert!(offset_of!(SpiNorFlashProtocol, get_flash_id) == 24);
        assert!(size_of::<LegacySpiFlashProtocol>() == 120);
        assert!(offset_of!(LegacySpiFlashProtocol, bios_base_address) == 80);
    }
    #[cfg(target_pointer_width = "32")]
    {
        assert!(size_of::<SpiPart>() == 20);
        assert!(offset_of!(SpiPart, chip_select_polarity) == 16);
        assert!(size_of::<SpiPeripheral>() == 44);
        assert!(offset_of!(SpiPeripheral, clock_phase) == 21);
        assert!(offset_of!(SpiPeripheral, attributes) == 24);
        assert!(offset_of!(SpiPeripheral, chip_select) == 36);
        assert!(size_of::<SpiBusTransaction>() == 36);
        assert!(offset_of!(SpiBusTransaction, debug_transaction) == 8);
        assert!(offset_of!(SpiBusTransaction, write_buffer) == 24);
        assert!(offset_of!(SpiBusTransaction, read_buffer) == 32);
        assert!(size_of::<SpiIoProtocol>() == 32);
        assert!(offset_of!(SpiIoProtocol, legacy_spi_protocol) == 20);
        assert!(size_of::<SpiHcProtocol>() == 24);
        assert!(offset_of!(SpiHcProtocol, chip_select) == 12);
        assert!(size_of::<SpiNorFlashProtocol>() == 44);
        assert!(offset_of!(SpiNorFlashProtocol, device_id) == 8);
        assert!(offset_of!(SpiNorFlashProtocol, erase_block_bytes) == 12);
        assert!(offset_of!(SpiNorFlashProtocol, get_flash_id) == 16);
        assert!(size_of::<LegacySpiFlashProtocol>() == 64);
        assert!(offset_of!(LegacySpiFlashProtocol, bios_base_address) == 44);
    }
};
