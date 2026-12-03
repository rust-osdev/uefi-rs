// SPDX-License-Identifier: MIT OR Apache-2.0

//! USB Function I/O protocol. See UEFI 2.11 section 17.3.

use core::ffi::c_void;
use core::fmt::{self, Debug, Formatter};

use crate::{Boolean, Guid, Status, guid, newtype_enum};

use super::{
    ConfigDescriptor, DeviceDescriptor, DeviceRequest, EndpointDescriptor, InterfaceDescriptor,
};

newtype_enum! {
    /// Type of the port that the USB function is connected to, as defined by
    /// the USB Battery Charging Specification (`EFI_USBFN_PORT_TYPE`).
    pub enum UsbFunctionPortType: i32 => {
        UNKNOWN = 0,
        STANDARD_DOWNSTREAM = 1,
        CHARGING_DOWNSTREAM = 2,
        DEDICATED_CHARGING = 3,
        INVALID_DEDICATED_CHARGING = 4,
    }
}

/// An interface descriptor and its endpoint descriptors
/// (`EFI_USB_INTERFACE_INFO`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct InterfaceInfo {
    pub interface_descriptor: *const InterfaceDescriptor,
    /// Array with one entry per endpoint of the interface.
    pub endpoint_descriptor_table: *const *const EndpointDescriptor,
}

/// A configuration descriptor and its interfaces (`EFI_USB_CONFIG_INFO`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct ConfigInfo {
    pub config_descriptor: *const ConfigDescriptor,
    /// Array with one entry per interface of the configuration.
    pub interface_info_table: *const *const InterfaceInfo,
}

/// A device descriptor and its configurations (`EFI_USB_DEVICE_INFO`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct DeviceInfo {
    pub device_descriptor: *const DeviceDescriptor,
    /// Array with one entry per configuration of the device.
    pub config_info_table: *const *const ConfigInfo,
}

newtype_enum! {
    /// Endpoint type (`EFI_USB_ENDPOINT_TYPE`). The protocol supports only
    /// control and bulk endpoints.
    pub enum EndpointType: i32 => {
        CONTROL = 0x00,
        BULK = 0x02,
    }
}

newtype_enum! {
    /// String to query with [`UsbFunctionIoProtocol::get_device_info`]
    /// (`EFI_USBFN_DEVICE_INFO_ID`).
    pub enum UsbFunctionDeviceInfoId: i32 => {
        UNKNOWN = 0,
        SERIAL_NUMBER = 1,
        MANUFACTURER_NAME = 2,
        PRODUCT_NAME = 3,
    }
}

newtype_enum! {
    /// Direction of an endpoint, as seen from the host
    /// (`EFI_USBFN_ENDPOINT_DIRECTION`).
    pub enum UsbFunctionEndpointDirection: i32 => {
        HOST_OUT = 0,
        HOST_IN = 1,
    }
}

impl UsbFunctionEndpointDirection {
    /// The device transmits data to the host.
    pub const DEVICE_TX: Self = Self::HOST_IN;
    /// The device receives data from the host.
    pub const DEVICE_RX: Self = Self::HOST_OUT;
}

newtype_enum! {
    /// Event that [`UsbFunctionIoProtocol::event_handler`] reports
    /// (`EFI_USBFN_MESSAGE`).
    pub enum UsbFunctionMessage: i32 => {
        /// No event.
        NONE = 0,
        /// A SETUP packet was received. The payload is a [`DeviceRequest`].
        SETUP_PACKET = 1,
        /// Data was received. The payload is a [`UsbFunctionTransferResult`].
        ENDPOINT_STATUS_CHANGED_RX = 2,
        /// Data was sent. The payload is a [`UsbFunctionTransferResult`].
        ENDPOINT_STATUS_CHANGED_TX = 3,
        BUS_EVENT_DETACH = 4,
        BUS_EVENT_ATTACH = 5,
        BUS_EVENT_RESET = 6,
        BUS_EVENT_SUSPEND = 7,
        BUS_EVENT_RESUME = 8,
        /// The bus speed changed. The payload is a [`BusSpeed`].
        BUS_EVENT_SPEED = 9,
    }
}

newtype_enum! {
    /// Status of a transfer (`EFI_USBFN_TRANSFER_STATUS`).
    pub enum UsbFunctionTransferStatus: i32 => {
        UNKNOWN = 0,
        COMPLETE = 1,
        ABORTED = 2,
        ACTIVE = 3,
        NONE = 4,
    }
}

/// Result of a transfer, reported by [`UsbFunctionIoProtocol::event_handler`]
/// (`EFI_USBFN_TRANSFER_RESULT`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct UsbFunctionTransferResult {
    pub bytes_transferred: usize,
    pub transfer_status: UsbFunctionTransferStatus,
    pub endpoint_index: u8,
    pub direction: UsbFunctionEndpointDirection,
    /// The buffer passed to [`UsbFunctionIoProtocol::transfer`].
    pub buffer: *mut c_void,
}

newtype_enum! {
    /// USB bus speed (`EFI_USB_BUS_SPEED`).
    ///
    /// The values differ from [`Speed`](super::host_controller::Speed) of the
    /// USB2 Host Controller protocol.
    pub enum BusSpeed: i32 => {
        UNKNOWN = 0,
        LOW = 1,
        FULL = 2,
        HIGH = 3,
        SUPER = 4,
    }
}

impl BusSpeed {
    /// Highest supported bus speed.
    pub const MAXIMUM: Self = Self::SUPER;
}

/// Payload of a [`UsbFunctionMessage`] (`EFI_USBFN_MESSAGE_PAYLOAD`), whose
/// active field depends on the message.
#[derive(Clone, Copy)]
#[repr(C)]
pub union UsbFunctionMessagePayload {
    pub udr: DeviceRequest,
    pub utr: UsbFunctionTransferResult,
    pub ubs: BusSpeed,
}

impl Debug for UsbFunctionMessagePayload {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("UsbFunctionMessagePayload").finish()
    }
}

// Compile-time ABI check.
const _: () = {
    assert!(size_of::<UsbFunctionMessagePayload>() == size_of::<UsbFunctionTransferResult>());
};

newtype_enum! {
    /// Endpoint policy to get or set (`EFI_USBFN_POLICY_TYPE`).
    pub enum UsbFunctionPolicyType: i32 => {
        UNDEFINED = 0,
        /// Maximum transaction size as a `u32`. Only for getting.
        MAX_TRANSACTION_SIZE = 1,
        /// Zero-length termination support as a [`Boolean`]. Only for getting.
        ZERO_LENGTH_TERMINATION_SUPPORT = 2,
        /// Automatic zero-length termination as a [`Boolean`].
        ZERO_LENGTH_TERMINATION = 3,
    }
}

/// Drives a USB controller in function mode, where the platform is a USB
/// device (`EFI_USBFN_IO_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct UsbFunctionIoProtocol {
    pub revision: u32,
    pub detect_port:
        unsafe extern "efiapi" fn(this: *const Self, port_type: *mut UsbFunctionPortType) -> Status,
    pub configure_enable_endpoints:
        unsafe extern "efiapi" fn(this: *mut Self, device_info: *const DeviceInfo) -> Status,
    pub get_endpoint_max_packet_size: unsafe extern "efiapi" fn(
        this: *const Self,
        endpoint_type: EndpointType,
        bus_speed: BusSpeed,
        max_packet_size: *mut u16,
    ) -> Status,
    pub get_device_info: unsafe extern "efiapi" fn(
        this: *const Self,
        id: UsbFunctionDeviceInfoId,
        buffer_size: *mut usize,
        buffer: *mut c_void,
    ) -> Status,
    pub get_vendor_id_product_id:
        unsafe extern "efiapi" fn(this: *const Self, vid: *mut u16, pid: *mut u16) -> Status,
    pub abort_transfer: unsafe extern "efiapi" fn(
        this: *mut Self,
        endpoint_index: u8,
        direction: UsbFunctionEndpointDirection,
    ) -> Status,
    pub get_endpoint_stall_state: unsafe extern "efiapi" fn(
        this: *const Self,
        endpoint_index: u8,
        direction: UsbFunctionEndpointDirection,
        state: *mut Boolean,
    ) -> Status,
    pub set_endpoint_stall_state: unsafe extern "efiapi" fn(
        this: *mut Self,
        endpoint_index: u8,
        direction: UsbFunctionEndpointDirection,
        state: Boolean,
    ) -> Status,
    pub event_handler: unsafe extern "efiapi" fn(
        this: *mut Self,
        message: *mut UsbFunctionMessage,
        payload_size: *mut usize,
        payload: *mut UsbFunctionMessagePayload,
    ) -> Status,
    pub transfer: unsafe extern "efiapi" fn(
        this: *mut Self,
        endpoint_index: u8,
        direction: UsbFunctionEndpointDirection,
        buffer_size: *mut usize,
        buffer: *mut c_void,
    ) -> Status,
    pub get_max_transfer_size:
        unsafe extern "efiapi" fn(this: *const Self, max_transfer_size: *mut usize) -> Status,
    pub allocate_transfer_buffer:
        unsafe extern "efiapi" fn(this: *mut Self, size: usize, buffer: *mut *mut c_void) -> Status,
    pub free_transfer_buffer:
        unsafe extern "efiapi" fn(this: *mut Self, buffer: *mut c_void) -> Status,
    pub start_controller: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
    pub stop_controller: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
    pub set_endpoint_policy: unsafe extern "efiapi" fn(
        this: *mut Self,
        endpoint_index: u8,
        direction: UsbFunctionEndpointDirection,
        policy_type: UsbFunctionPolicyType,
        buffer_size: usize,
        buffer: *const c_void,
    ) -> Status,
    pub get_endpoint_policy: unsafe extern "efiapi" fn(
        this: *const Self,
        endpoint_index: u8,
        direction: UsbFunctionEndpointDirection,
        policy_type: UsbFunctionPolicyType,
        buffer_size: *mut usize,
        buffer: *mut c_void,
    ) -> Status,
}

impl UsbFunctionIoProtocol {
    pub const GUID: Guid = guid!("32d2963a-fe5d-4f30-b633-6e5dc55803cc");
    pub const REVISION: u32 = 0x0001_0001;
}
