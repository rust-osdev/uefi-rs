// SPDX-License-Identifier: MIT OR Apache-2.0

//! MTFTPv6 Protocol.
//!
//! The MTFTPv6 Protocol provides client-side unicast and multicast TFTP
//! operations over IPv6. It is defined in the UEFI Specification, Section
//! 30.4.
//!
//! MTFTPv6 packets are in network byte order. All other parameters are in
//! host byte order.

use crate::{Event, Guid, Ipv6Address, Status, guid, newtype_enum};
use core::ffi::c_void;
use core::fmt::{self, Debug, Formatter};

/// MTFTPv6 Protocol (`EFI_MTFTP6_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct Mtftp6Protocol {
    /// Read the current operational settings.
    pub get_mode_data:
        unsafe extern "efiapi" fn(this: *const Self, mode_data: *mut Mtftp6ModeData) -> Status,

    /// Initialize, change, or reset the operational settings. If
    /// `mtftp_config_data` is null, the settings are reset to the startup
    /// defaults.
    pub configure: unsafe extern "efiapi" fn(
        this: *mut Self,
        mtftp_config_data: *const Mtftp6ConfigData,
    ) -> Status,

    /// Get information about a file from an MTFTPv6 server. The caller must
    /// free the returned `packet`.
    pub get_info: unsafe extern "efiapi" fn(
        this: *mut Self,
        override_data: *const Mtftp6OverrideData,
        filename: *const u8,
        mode_str: *const u8,
        option_count: u8,
        option_list: *const Mtftp6Option,
        packet_length: *mut u32,
        packet: *mut *mut Mtftp6Packet,
    ) -> Status,

    /// Parse the options in an MTFTPv6 OACK packet. The returned options
    /// point into `packet`. The caller must free the `option_list` array.
    pub parse_options: unsafe extern "efiapi" fn(
        this: *const Self,
        packet_len: u32,
        packet: *const Mtftp6Packet,
        option_count: *mut u32,
        option_list: *mut *mut Mtftp6Option,
    ) -> Status,

    /// Download a file from an MTFTPv6 server.
    pub read_file: unsafe extern "efiapi" fn(this: *mut Self, token: *mut Mtftp6Token) -> Status,

    /// Upload a file to an MTFTPv6 server. Support for this function is
    /// optional.
    pub write_file: unsafe extern "efiapi" fn(this: *mut Self, token: *mut Mtftp6Token) -> Status,

    /// Download a related file "directory" from an MTFTPv6 server. Support
    /// for this function is optional.
    pub read_directory:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Mtftp6Token) -> Status,

    /// Poll for incoming data packets and process outgoing data packets.
    pub poll: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
}

impl Mtftp6Protocol {
    pub const GUID: Guid = guid!("bf0a78ba-ec29-49cf-a1c9-7ae54eab6a51");
    pub const SERVICE_BINDING_GUID: Guid = guid!("d9760ff3-3cca-4267-80f9-7527fafa4223");
}

/// Configuration data of an MTFTPv6 instance (`EFI_MTFTP6_CONFIG_DATA`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct Mtftp6ConfigData {
    /// Local IP address. Zero lets the IPv6 driver choose a source address.
    pub station_ip: Ipv6Address,
    /// Local port number. Zero selects a port automatically.
    pub local_port: u16,
    /// Address of the MTFTPv6 server.
    pub server_ip: Ipv6Address,
    /// Initial server port for request packets. Zero means port 69.
    pub initial_server_port: u16,
    /// Number of times to send a request packet and wait for a response.
    pub try_count: u16,
    /// Number of seconds to wait for a response to a request packet.
    pub timeout_value: u16,
}

/// Mode data of an MTFTPv6 instance (`EFI_MTFTP6_MODE_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Mtftp6ModeData {
    /// Configuration data of this instance.
    pub config_data: Mtftp6ConfigData,
    /// Number of entries in `supported_options`.
    pub supported_option_count: u8,
    /// Null-terminated ASCII option strings that the driver supports. The
    /// caller must not free them.
    pub supported_options: *const *const u8,
}

/// Parameters that override the configuration data for one operation
/// (`EFI_MTFTP6_OVERRIDE_DATA`). Zero values keep the configured value.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct Mtftp6OverrideData {
    /// Address of the MTFTPv6 server.
    pub server_ip: Ipv6Address,
    /// Server port number.
    pub server_port: u16,
    /// Number of times to send a request packet and wait for a response.
    pub try_count: u16,
    /// Number of seconds to wait for a response to a request packet.
    pub timeout_value: u16,
}

/// An MTFTPv6 option/value string pair (`EFI_MTFTP6_OPTION`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Mtftp6Option {
    /// Null-terminated ASCII option string.
    pub option_str: *const u8,
    /// Null-terminated ASCII value string.
    pub value_str: *const u8,
}

/// Callback to inspect a received packet (`EFI_MTFTP6_CHECK_PACKET`). Any
/// status other than [`Status::SUCCESS`] aborts the transfer.
pub type Mtftp6CheckPacketFn = unsafe extern "efiapi" fn(
    this: *mut Mtftp6Protocol,
    token: *mut Mtftp6Token,
    packet_len: u16,
    packet: *const Mtftp6Packet,
) -> Status;

/// Callback on a timeout (`EFI_MTFTP6_TIMEOUT_CALLBACK`). Any status other
/// than [`Status::SUCCESS`] aborts the transfer.
pub type Mtftp6TimeoutCallbackFn =
    unsafe extern "efiapi" fn(this: *mut Mtftp6Protocol, token: *mut Mtftp6Token) -> Status;

/// Callback to provide data for [`Mtftp6Protocol::write_file`]
/// (`EFI_MTFTP6_PACKET_NEEDED`).
///
/// On input, `length` is the wanted number of bytes. The callback sets
/// `buffer` to its data and `length` to the available number of bytes. A
/// `length` of zero ends the session.
///
/// The driver frees `buffer` with `FreePool()`, so it must be allocated from
/// pool memory.
pub type Mtftp6PacketNeededFn = unsafe extern "efiapi" fn(
    this: *mut Mtftp6Protocol,
    token: *mut Mtftp6Token,
    length: *mut u16,
    buffer: *mut *mut c_void,
) -> Status;

/// Token for [`Mtftp6Protocol::read_file`],
/// [`Mtftp6Protocol::write_file`], and [`Mtftp6Protocol::read_directory`]
/// (`EFI_MTFTP6_TOKEN`).
#[derive(Debug)]
#[repr(C)]
pub struct Mtftp6Token {
    /// Result of the operation.
    pub status: Status,
    /// Signaled when the operation completes. If null, the function
    /// blocks until the operation completes.
    pub event: Event,
    /// Parameters that override the configuration data, or null.
    pub override_data: *const Mtftp6OverrideData,
    /// Null-terminated ASCII file name.
    pub filename: *const u8,
    /// Null-terminated ASCII mode string. If null, "octet" is used.
    pub mode_str: *const u8,
    /// Number of entries in `option_list`.
    pub option_count: u32,
    /// Option/value string pairs.
    pub option_list: *const Mtftp6Option,
    /// On input, the size of `buffer` in bytes. On output, the number of
    /// transferred bytes.
    pub buffer_size: u64,
    /// Data buffer for downloads and uploads.
    pub buffer: *mut c_void,
    /// Context passed to the callbacks.
    pub context: *mut c_void,
    /// Called for each received data, OACK, or error packet.
    pub check_packet: Option<Mtftp6CheckPacketFn>,
    /// Called on a timeout.
    pub timeout_callback: Option<Mtftp6TimeoutCallbackFn>,
    /// Called to get data to upload. Only used by
    /// [`Mtftp6Protocol::write_file`] if `buffer` is null.
    pub packet_needed: Option<Mtftp6PacketNeededFn>,
}

newtype_enum! {
    /// MTFTPv6 packet opcode (`EFI_MTFTP6_OPCODE_*`).
    pub enum Mtftp6Opcode: u16 => {
        /// Read request.
        RRQ = 1,
        /// Write request.
        WRQ = 2,
        /// Data packet.
        DATA = 3,
        /// Acknowledgement.
        ACK = 4,
        /// Error packet.
        ERROR = 5,
        /// Option acknowledgement.
        OACK = 6,
        /// Directory query.
        DIR = 7,
        /// Reserved: data packet with a big block number.
        DATA8 = 8,
        /// Reserved: acknowledgement with a big block number.
        ACK8 = 9,
    }
}

newtype_enum! {
    /// MTFTPv6 error packet code (`EFI_MTFTP6_ERRORCODE_*`).
    pub enum Mtftp6ErrorCode: u16 => {
        /// Not defined. See the error message in the packet, if any.
        NOT_DEFINED = 0,
        FILE_NOT_FOUND = 1,
        ACCESS_VIOLATION = 2,
        /// Disk full or allocation exceeded.
        DISK_FULL = 3,
        ILLEGAL_OPERATION = 4,
        UNKNOWN_TRANSFER_ID = 5,
        FILE_ALREADY_EXISTS = 6,
        NO_SUCH_USER = 7,
        /// Request denied due to option negotiation.
        REQUEST_DENIED = 8,
    }
}

/// Header of an MTFTPv6 read or write request (`EFI_MTFTP6_REQ_HEADER`).
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct Mtftp6ReqHeader {
    /// [`Mtftp6Opcode::RRQ`] or [`Mtftp6Opcode::WRQ`].
    pub op_code: u16,
    /// File name, as a variable-length array.
    pub filename: [u8; 0],
}

/// Header of an MTFTPv6 option acknowledgement (`EFI_MTFTP6_OACK_HEADER`).
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct Mtftp6OackHeader {
    /// [`Mtftp6Opcode::OACK`].
    pub op_code: u16,
    /// Option strings, as a variable-length array.
    pub data: [u8; 0],
}

/// Header of an MTFTPv6 data packet (`EFI_MTFTP6_DATA_HEADER`).
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct Mtftp6DataHeader {
    /// [`Mtftp6Opcode::DATA`].
    pub op_code: u16,
    /// Block number.
    pub block: u16,
    /// Content, as a variable-length array.
    pub data: [u8; 0],
}

/// Header of an MTFTPv6 acknowledgement (`EFI_MTFTP6_ACK_HEADER`).
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct Mtftp6AckHeader {
    /// [`Mtftp6Opcode::ACK`].
    pub op_code: u16,
    /// Block number of the acknowledged data packet.
    pub block: [u16; 1],
}

/// Reserved: header of an MTFTPv6 data packet with a big block number
/// (`EFI_MTFTP6_DATA8_HEADER`).
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct Mtftp6Data8Header {
    /// [`Mtftp6Opcode::DATA8`].
    pub op_code: u16,
    /// Block number.
    pub block: u64,
    /// Content, as a variable-length array.
    pub data: [u8; 0],
}

/// Reserved: header of an MTFTPv6 acknowledgement with a big block number
/// (`EFI_MTFTP6_ACK8_HEADER`).
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct Mtftp6Ack8Header {
    /// [`Mtftp6Opcode::ACK8`].
    pub op_code: u16,
    /// Block number of the acknowledged data packet.
    pub block: [u64; 1],
}

/// Header of an MTFTPv6 error packet (`EFI_MTFTP6_ERROR_HEADER`).
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct Mtftp6ErrorHeader {
    /// [`Mtftp6Opcode::ERROR`].
    pub op_code: u16,
    /// An [`Mtftp6ErrorCode`].
    pub error_code: u16,
    /// Error message, as a variable-length array.
    pub error_message: [u8; 0],
}

/// An MTFTPv6 packet (`EFI_MTFTP6_PACKET`).
///
/// All fields, including `op_code`, are in network byte order.
#[derive(Clone, Copy)]
#[repr(C, packed)]
pub union Mtftp6Packet {
    /// An [`Mtftp6Opcode`] that selects the valid field.
    pub op_code: u16,
    pub rrq: Mtftp6ReqHeader,
    pub wrq: Mtftp6ReqHeader,
    pub oack: Mtftp6OackHeader,
    pub data: Mtftp6DataHeader,
    pub ack: Mtftp6AckHeader,
    /// Reserved.
    pub data8: Mtftp6Data8Header,
    /// Reserved.
    pub ack8: Mtftp6Ack8Header,
    pub error: Mtftp6ErrorHeader,
}

impl Debug for Mtftp6Packet {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // This is a union type, so we can't access the internal data.
        f.debug_struct("Mtftp6Packet").finish()
    }
}

// Compile-time ABI checks.
//
// The spec and EDK2 declare the packet types inside `#pragma pack(1)`. The
// types that end in a variable-length byte array are smaller than their C
// counterparts by the one-element array that C uses as placeholder, so
// `Mtftp6Packet` is 10 instead of 11 bytes.
const _: () = {
    check_abi! {
        Mtftp6ReqHeader => 2,
        Mtftp6OackHeader => 2,
        Mtftp6DataHeader => 4,
        Mtftp6AckHeader => 4,
        Mtftp6Data8Header => 10,
        Mtftp6Ack8Header => 10,
        Mtftp6ErrorHeader => 4,
        Mtftp6Packet => 10,
    }
};
