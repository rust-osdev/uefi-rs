// SPDX-License-Identifier: MIT OR Apache-2.0

//! I2C protocol stack. See PI 1.8 volume 5 section 17.2.

use crate::{Event, Guid, Status, guid};

bitflags::bitflags! {
    /// Flags of an [`I2cOperation`] (`I2C_FLAG_*`).
    ///
    /// The SMBus flags are only valid in the first operation of a request
    /// packet and are ignored in later operations.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[repr(transparent)]
    pub struct I2cOperationFlags: u32 {
        /// Read from the device. Without this flag, the operation writes.
        const READ = 0x0000_0001;
        /// SMBus operation.
        const SMBUS_OPERATION = 0x0001_0000;
        /// SMBus block operation. The first byte read is the number of bytes
        /// that follow, and the firmware updates `length_in_bytes` with the
        /// number of bytes actually transferred.
        const SMBUS_BLOCK = 0x0002_0000;
        /// SMBus process call.
        const SMBUS_PROCESS_CALL = 0x0004_0000;
        /// Use an SMBus packet error code (PEC). The firmware clears this flag
        /// if the hardware checked the PEC and did not append it to the data.
        const SMBUS_PEC = 0x0008_0000;
    }
}

/// One read or write part of an I2C transaction (`EFI_I2C_OPERATION`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct I2cOperation {
    pub flags: I2cOperationFlags,
    /// Size of `buffer` in bytes. Zero sends only the slave address (ping).
    pub length_in_bytes: u32,
    /// Data to send, or the buffer that receives the data for reads.
    pub buffer: *mut u8,
}

/// An I2C transaction (`EFI_I2C_REQUEST_PACKET`).
///
/// Followed by `operation_count` [`I2cOperation`]s. The operations are
/// separated by repeated start conditions on the bus.
#[derive(Debug)]
#[repr(C)]
pub struct I2cRequestPacket {
    /// Number of entries in `operation`.
    pub operation_count: usize,
    pub operation: [I2cOperation; 0],
}

/// Platform description of a device on an I2C bus (`EFI_I2C_DEVICE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct I2cDevice {
    /// Vendor-assigned GUID that identifies the part.
    pub device_guid: *const Guid,
    /// Index that makes the part unique within the system.
    pub device_index: u32,
    /// Hardware revision, in the format of the ACPI `_HRV` object.
    pub hardware_revision: u32,
    /// Bus configuration that gives access to the device.
    pub i2c_bus_configuration: u32,
    /// Number of entries in `slave_address_array`.
    pub slave_address_count: u32,
    pub slave_address_array: *const u32,
}

impl I2cDevice {
    /// Marks a slave address as a 10-bit address (`I2C_ADDRESSING_10_BIT`).
    ///
    /// Without it, an address is a 7-bit address in bits 0-6. With it, bits
    /// 0-9 hold the 10-bit address. This applies to all slave addresses of
    /// the I2C protocols.
    pub const ADDRESSING_10_BIT: u32 = 0x8000_0000;
}

/// Limits of an I2C host controller (`EFI_I2C_CONTROLLER_CAPABILITIES`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct I2cControllerCapabilities {
    /// Size of this structure in bytes.
    pub structure_size_in_bytes: u32,
    pub maximum_receive_bytes: u32,
    pub maximum_transmit_bytes: u32,
    /// Maximum number of bytes in one transaction.
    pub maximum_total_bytes: u32,
}

/// I2C master protocol (`EFI_I2C_MASTER_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct I2cMasterProtocol {
    /// Sets the bus clock in Hertz and returns the frequency in use.
    pub set_bus_frequency:
        unsafe extern "efiapi" fn(this: *mut Self, bus_clock_hertz: *mut usize) -> Status,
    pub reset: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
    /// Starts a transaction, synchronously if `event` is null.
    pub start_request: unsafe extern "efiapi" fn(
        this: *mut Self,
        slave_address: usize,
        request_packet: *mut I2cRequestPacket,
        event: Event,
        i2c_status: *mut Status,
    ) -> Status,
    pub i2c_controller_capabilities: *const I2cControllerCapabilities,
}

impl I2cMasterProtocol {
    pub const GUID: Guid = guid!("cd72881f-45b5-4feb-98c8-313da8117462");
}

/// I2C host protocol (`EFI_I2C_HOST_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct I2cHostProtocol {
    /// Queues a transaction, synchronously if `event` is null.
    pub queue_request: unsafe extern "efiapi" fn(
        this: *mut Self,
        i2c_bus_configuration: usize,
        slave_address: usize,
        event: Event,
        request_packet: *mut I2cRequestPacket,
        i2c_status: *mut Status,
    ) -> Status,
    pub i2c_controller_capabilities: *const I2cControllerCapabilities,
}

impl I2cHostProtocol {
    pub const GUID: Guid = guid!("a5aab9e3-c727-48cd-8bbf-427233854948");
}

/// I2C I/O protocol (`EFI_I2C_IO_PROTOCOL`), the interface to a single
/// device on an I2C bus.
#[derive(Debug)]
#[repr(C)]
pub struct I2cIoProtocol {
    /// Queues a transaction, synchronously if `event` is null.
    /// `slave_address_index` selects one of the slave addresses of the device.
    pub queue_request: unsafe extern "efiapi" fn(
        this: *mut Self,
        slave_address_index: usize,
        event: Event,
        request_packet: *mut I2cRequestPacket,
        i2c_status: *mut Status,
    ) -> Status,
    /// Vendor-assigned GUID that identifies the part.
    pub device_guid: *const Guid,
    /// Index that makes the part unique within the system.
    pub device_index: u32,
    /// Hardware revision, in the format of the ACPI `_HRV` object.
    pub hardware_revision: u32,
    pub i2c_controller_capabilities: *const I2cControllerCapabilities,
}

impl I2cIoProtocol {
    pub const GUID: Guid = guid!("b60a3e6b-18c4-46e5-a29a-c9a10665a28e");
}

/// I2C bus configuration management protocol
/// (`EFI_I2C_BUS_CONFIGURATION_MANAGEMENT_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct I2cBusConfigurationManagementProtocol {
    /// Sets up the switches, multiplexers, and clock of the bus for a bus
    /// configuration, synchronously if `event` is null.
    pub enable_i2c_bus_configuration: unsafe extern "efiapi" fn(
        this: *mut Self,
        i2c_bus_configuration: usize,
        event: Event,
        i2c_status: *mut Status,
    ) -> Status,
}

impl I2cBusConfigurationManagementProtocol {
    pub const GUID: Guid = guid!("55b71fb5-17c6-410e-b5bd-5fa2e3d4466b");
}

/// I2C enumerate protocol (`EFI_I2C_ENUMERATE_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct I2cEnumerateProtocol {
    /// Replaces `*device` with the next device on the bus. Start with null.
    ///
    /// The returned [`I2cDevice`] is owned by the firmware.
    pub enumerate:
        unsafe extern "efiapi" fn(this: *const Self, device: *mut *const I2cDevice) -> Status,
    /// Gets the requested bus clock of a bus configuration in Hertz.
    pub get_bus_frequency: unsafe extern "efiapi" fn(
        this: *const Self,
        i2c_bus_configuration: usize,
        bus_clock_hertz: *mut usize,
    ) -> Status,
}

impl I2cEnumerateProtocol {
    pub const GUID: Guid = guid!("da8cd7c4-1c00-49e2-803e-5214e701894c");
}

// Compile-time ABI check.
const _: () = {
    use core::mem::offset_of;
    const PTR: usize = size_of::<usize>();

    assert!(size_of::<I2cOperation>() == 8 + PTR);
    assert!(size_of::<I2cRequestPacket>() == PTR);
    assert!(offset_of!(I2cRequestPacket, operation) == PTR);
    assert!(size_of::<I2cDevice>() == 2 * PTR + 16);
    assert!(offset_of!(I2cDevice, slave_address_array) == PTR + 16);
    assert!(size_of::<I2cControllerCapabilities>() == 16);
};
