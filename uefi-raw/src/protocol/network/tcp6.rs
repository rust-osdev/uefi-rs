// SPDX-License-Identifier: MIT OR Apache-2.0

//! TCPv6 Protocol (`EFI_TCP6_PROTOCOL`).
//!
//! Defined in UEFI Specification Section 28.2.

use crate::protocol::network::ip6::Ip6ModeData;
use crate::protocol::network::managed_network::ManagedNetworkConfigData;
use crate::protocol::network::snp::NetworkMode;
use crate::{Boolean, Event, Guid, Handle, Ipv6Address, Status, guid, newtype_enum};
use core::ffi::c_void;
use core::fmt::{self, Debug, Formatter};

newtype_enum! {
    /// TCPv6 connection state (`EFI_TCP6_CONNECTION_STATE`).
    pub enum Tcp6ConnectionState: i32 => {
        CLOSED = 0,
        LISTEN = 1,
        SYN_SENT = 2,
        SYN_RECEIVED = 3,
        ESTABLISHED = 4,
        FIN_WAIT1 = 5,
        FIN_WAIT2 = 6,
        CLOSING = 7,
        TIME_WAIT = 8,
        CLOSE_WAIT = 9,
        LAST_ACK = 10,
    }
}

/// TCPv6 access point (`EFI_TCP6_ACCESS_POINT`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Tcp6AccessPoint {
    /// Local IPv6 address assigned to this TCPv6 instance.
    pub station_address: Ipv6Address,
    /// Local port number in host byte order.
    pub station_port: u16,
    /// Remote IPv6 address.
    pub remote_address: Ipv6Address,
    /// Remote port number in host byte order.
    pub remote_port: u16,
    /// Set to `TRUE` for active open, `FALSE` for passive open.
    pub active_flag: Boolean,
}

/// TCPv6 control options (`EFI_TCP6_OPTION`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Tcp6Option {
    /// Size of the TCP receive buffer in bytes.
    pub receive_buffer_size: u32,
    /// Size of the TCP send buffer in bytes.
    pub send_buffer_size: u32,
    /// Maximum number of pending connections for passive instances.
    pub max_syn_back_log: u32,
    /// Connection timeout in seconds.
    pub connection_timeout: u32,
    /// Number of data retransmission attempts.
    pub data_retries: u32,
    /// FIN timeout in seconds.
    pub fin_timeout: u32,
    /// TIME_WAIT timeout in seconds.
    pub time_wait_timeout: u32,
    /// Number of keep-alive probes.
    pub keep_alive_probes: u32,
    /// Time before sending keep-alive probes in seconds.
    pub keep_alive_time: u32,
    /// Interval between keep-alive probes in seconds.
    pub keep_alive_interval: u32,
    /// Set to `TRUE` to enable the Nagle algorithm.
    pub enable_nagle: Boolean,
    /// Set to `TRUE` to enable TCP timestamps.
    pub enable_time_stamp: Boolean,
    /// Set to `TRUE` to enable window scaling.
    pub enable_window_scaling: Boolean,
    /// Set to `TRUE` to enable selective acknowledgment.
    pub enable_selective_ack: Boolean,
    /// Set to `TRUE` to enable path MTU discovery.
    pub enable_path_mtu_discovery: Boolean,
}

/// TCPv6 configuration data (`EFI_TCP6_CONFIG_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Tcp6ConfigData {
    /// Traffic class field in transmitted IPv6 packets.
    pub traffic_class: u8,
    /// Hop limit field in transmitted IPv6 packets.
    pub hop_limit: u8,
    /// Access point configuration.
    pub access_point: Tcp6AccessPoint,
    /// Optional TCPv6 control parameters.
    pub control_option: *mut Tcp6Option,
}

/// Asynchronous completion token (`EFI_TCP6_COMPLETION_TOKEN`).
#[derive(Debug)]
#[repr(C)]
pub struct Tcp6CompletionToken {
    /// Event signaled when the operation completes.
    pub event: Event,
    /// Status of the completed operation.
    pub status: Status,
}

/// Active connection token (`EFI_TCP6_CONNECTION_TOKEN`).
#[derive(Debug)]
#[repr(C)]
pub struct Tcp6ConnectionToken {
    /// Completion token for the connection request.
    pub completion_token: Tcp6CompletionToken,
}

/// Passive listen token (`EFI_TCP6_LISTEN_TOKEN`).
#[derive(Debug)]
#[repr(C)]
pub struct Tcp6ListenToken {
    /// Completion token for the listen request.
    pub completion_token: Tcp6CompletionToken,
    /// Newly created child TCPv6 instance handle for the accepted connection.
    pub new_child_handle: Handle,
}

/// Buffer fragment descriptor (`EFI_TCP6_FRAGMENT_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Tcp6FragmentData {
    /// Length of the fragment buffer in bytes.
    pub fragment_length: u32,
    /// Pointer to contiguous fragment buffer bytes.
    pub fragment_buffer: *mut c_void,
}

/// Receive payload descriptor (`EFI_TCP6_RECEIVE_DATA`).
#[derive(Debug)]
#[repr(C)]
pub struct Tcp6ReceiveData {
    /// `TRUE` if the received data is urgent.
    pub urgent_flag: Boolean,
    /// Total byte capacity on input; total received byte count on completion.
    pub data_length: u32,
    /// Number of entries in `fragment_table`.
    pub fragment_count: u32,
    /// Variable-length flexible array member of fragment descriptors.
    pub fragment_table: [Tcp6FragmentData; 0],
}

/// Transmit payload descriptor (`EFI_TCP6_TRANSMIT_DATA`).
#[derive(Debug)]
#[repr(C)]
pub struct Tcp6TransmitData {
    /// If `TRUE`, data is transmitted promptly with the TCP PUSH bit set.
    pub push: Boolean,
    /// If `TRUE`, data in `fragment_table` is urgent.
    pub urgent: Boolean,
    /// Total number of bytes to transmit across all fragments.
    pub data_length: u32,
    /// Number of entries in `fragment_table`.
    pub fragment_count: u32,
    /// Variable-length flexible array member of fragment descriptors.
    pub fragment_table: [Tcp6FragmentData; 0],
}

/// Union of receive and transmit payload pointers in [`Tcp6IoToken`].
#[repr(C)]
pub union Tcp6Packet {
    /// Pointer to receive payload descriptor.
    pub rx_data: *mut Tcp6ReceiveData,
    /// Pointer to transmit payload descriptor.
    pub tx_data: *mut Tcp6TransmitData,
}

impl Debug for Tcp6Packet {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tcp6Packet").finish()
    }
}

/// I/O token passed to [`Tcp6Protocol::transmit`] and [`Tcp6Protocol::receive`].
#[derive(Debug)]
#[repr(C)]
pub struct Tcp6IoToken {
    /// Completion token for the I/O operation.
    pub completion_token: Tcp6CompletionToken,
    /// Receive or transmit packet payload pointer.
    pub packet: Tcp6Packet,
}

/// Close token passed to [`Tcp6Protocol::close`].
#[derive(Debug)]
#[repr(C)]
pub struct Tcp6CloseToken {
    /// Completion token for the close operation.
    pub completion_token: Tcp6CompletionToken,
    /// If `TRUE`, abort the connection with a TCP RST instead of graceful FIN.
    pub abort_on_close: Boolean,
}

/// `EFI_TCP6_PROTOCOL` (`46e44855-bd60-4ab7-ab0d-a679b9447d77`).
#[derive(Debug)]
#[repr(C)]
pub struct Tcp6Protocol {
    /// Get current operational status of this TCPv6 instance and underlying layers.
    pub get_mode_data: unsafe extern "efiapi" fn(
        this: *const Self,
        connection_state: *mut Tcp6ConnectionState,
        config_data: *mut Tcp6ConfigData,
        ip6_mode_data: *mut Ip6ModeData,
        managed_network_config_data: *mut ManagedNetworkConfigData,
        simple_network_mode: *mut NetworkMode,
    ) -> Status,
    /// Initialize or reset operational parameters for this TCPv6 instance.
    pub configure:
        unsafe extern "efiapi" fn(this: *mut Self, config_data: *const Tcp6ConfigData) -> Status,
    /// Initiate a nonblocking active TCPv6 connection request.
    pub connect: unsafe extern "efiapi" fn(
        this: *mut Self,
        connection_token: *mut Tcp6ConnectionToken,
    ) -> Status,
    /// Listen on a passive TCPv6 instance for an incoming connection.
    pub accept:
        unsafe extern "efiapi" fn(this: *mut Self, listen_token: *mut Tcp6ListenToken) -> Status,
    /// Queue outgoing data into the transmit queue.
    pub transmit: unsafe extern "efiapi" fn(this: *mut Self, token: *mut Tcp6IoToken) -> Status,
    /// Place an asynchronous receive request into the receive queue.
    pub receive: unsafe extern "efiapi" fn(this: *mut Self, token: *mut Tcp6IoToken) -> Status,
    /// Gracefully close or reset the TCPv6 connection.
    pub close:
        unsafe extern "efiapi" fn(this: *mut Self, close_token: *mut Tcp6CloseToken) -> Status,
    /// Abort one or all pending asynchronous tokens.
    pub cancel:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Tcp6CompletionToken) -> Status,
    /// Poll underlying network layers for incoming and outgoing segments.
    pub poll: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
}

impl Tcp6Protocol {
    /// The GUID for the TCPv6 protocol.
    pub const GUID: Guid = guid!("46e44855-bd60-4ab7-ab0d-a679b9447d77");

    /// The GUID for the TCPv6 service binding protocol.
    pub const SERVICE_BINDING_GUID: Guid = guid!("ec20eb79-6c1a-4664-9a0d-d2e4cc16d664");
}

// Compile-time ABI checks verified against EDK2 MdePkg/Include/Protocol/Tcp6.h.
const _: () = {
    use core::mem::offset_of;

    let fam_offset = if size_of::<usize>() == 8 { 16 } else { 12 };
    assert!(size_of::<Tcp6AccessPoint>() == 38);
    assert!(align_of::<Tcp6AccessPoint>() == 2);
    assert!(offset_of!(Tcp6AccessPoint, active_flag) == 36);
    assert!(size_of::<Tcp6Option>() == 48);
    assert!(align_of::<Tcp6Option>() == 4);
    assert!(offset_of!(Tcp6ConfigData, access_point) == 2);
    assert!(offset_of!(Tcp6ReceiveData, data_length) == 4);
    assert!(offset_of!(Tcp6ReceiveData, fragment_count) == 8);
    assert!(offset_of!(Tcp6ReceiveData, fragment_table) == fam_offset);
    assert!(size_of::<Tcp6ReceiveData>() == fam_offset);
    assert!(offset_of!(Tcp6TransmitData, data_length) == 4);
    assert!(offset_of!(Tcp6TransmitData, fragment_count) == 8);
    assert!(offset_of!(Tcp6TransmitData, fragment_table) == fam_offset);
    assert!(size_of::<Tcp6TransmitData>() == fam_offset);
};
