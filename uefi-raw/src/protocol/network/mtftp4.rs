// SPDX-License-Identifier: MIT OR Apache-2.0

//! MTFTPv4 Protocol.
//!
//! The MTFTPv4 Protocol provides client-side unicast and multicast TFTP
//! operations over IPv4. It is defined in the UEFI Specification, Section
//! 30.3.
//!
//! MTFTPv4 packets are in network byte order. All other parameters are in
//! host byte order.

use crate::{Boolean, Event, Guid, Ipv4Address, Status, guid, newtype_enum};
use core::ffi::c_void;
use core::fmt::{self, Debug, Formatter};

/// MTFTPv4 Protocol (`EFI_MTFTP4_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct Mtftp4Protocol {
    /// Read the current operational settings.
    pub get_mode_data:
        unsafe extern "efiapi" fn(this: *const Self, mode_data: *mut Mtftp4ModeData) -> Status,

    /// Initialize, change, or reset the operational settings. If
    /// `mtftp_config_data` is null, the settings are reset to the startup
    /// defaults.
    pub configure: unsafe extern "efiapi" fn(
        this: *mut Self,
        mtftp_config_data: *const Mtftp4ConfigData,
    ) -> Status,

    /// Get information about a file from an MTFTPv4 server. The caller must
    /// free the returned `packet`.
    pub get_info: unsafe extern "efiapi" fn(
        this: *mut Self,
        override_data: *const Mtftp4OverrideData,
        filename: *const u8,
        mode_str: *const u8,
        option_count: u8,
        option_list: *const Mtftp4Option,
        packet_length: *mut u32,
        packet: *mut *mut Mtftp4Packet,
    ) -> Status,

    /// Parse the options in an MTFTPv4 OACK packet. The returned options
    /// point into `packet`. The caller must free the `option_list` array.
    pub parse_options: unsafe extern "efiapi" fn(
        this: *const Self,
        packet_len: u32,
        packet: *const Mtftp4Packet,
        option_count: *mut u32,
        option_list: *mut *mut Mtftp4Option,
    ) -> Status,

    /// Download a file from an MTFTPv4 server.
    pub read_file: unsafe extern "efiapi" fn(this: *mut Self, token: *mut Mtftp4Token) -> Status,

    /// Upload a file to an MTFTPv4 server. Support for this function is
    /// optional.
    pub write_file: unsafe extern "efiapi" fn(this: *mut Self, token: *mut Mtftp4Token) -> Status,

    /// Download a related file "directory" from an MTFTPv4 server. Support
    /// for this function is optional.
    pub read_directory:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Mtftp4Token) -> Status,

    /// Poll for incoming data packets and process outgoing data packets.
    pub poll: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
}

impl Mtftp4Protocol {
    pub const GUID: Guid = guid!("78247c57-63db-4708-99c2-a8b4a9a61f6b");

    /// The GUID of the MTFTPv4 service binding protocol.
    ///
    /// The UEFI 2.11 spec gives the first field as `0x2e800be`, which is a
    /// typo. This is the value from EDK2, which firmware actually installs.
    pub const SERVICE_BINDING_GUID: Guid = guid!("2fe800be-8f01-4aa6-946b-d71388e1833f");
}

/// Configuration data of an MTFTPv4 instance (`EFI_MTFTP4_CONFIG_DATA`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct Mtftp4ConfigData {
    /// Use the default station address, subnet mask, and routing table.
    pub use_default_setting: Boolean,
    /// Station address if `use_default_setting` is false.
    pub station_ip: Ipv4Address,
    /// Subnet mask if `use_default_setting` is false.
    pub subnet_mask: Ipv4Address,
    /// Local port number. Zero selects a port automatically.
    pub local_port: u16,
    /// Gateway address if `use_default_setting` is false.
    pub gateway_ip: Ipv4Address,
    /// Address of the MTFTPv4 server.
    pub server_ip: Ipv4Address,
    /// Initial server port for request packets. Zero means port 69.
    pub initial_server_port: u16,
    /// Number of times to send a request packet and wait for a response.
    pub try_count: u16,
    /// Number of seconds to wait for a response to a request packet.
    pub timeout_value: u16,
}

/// Mode data of an MTFTPv4 instance (`EFI_MTFTP4_MODE_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Mtftp4ModeData {
    /// Configuration data of this instance.
    pub config_data: Mtftp4ConfigData,
    /// Number of entries in `supported_options`.
    pub supported_option_count: u8,
    /// Null-terminated ASCII option strings that the driver supports.
    pub supported_options: *const *const u8,
    /// Number of entries in `unsupported_options`.
    pub unsupported_option_count: u8,
    /// Null-terminated ASCII option strings that the driver recognizes but
    /// does not support.
    pub unsupported_options: *const *const u8,
}

/// Parameters that override the configuration data for one operation
/// (`EFI_MTFTP4_OVERRIDE_DATA`). Zero values keep the configured value.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct Mtftp4OverrideData {
    /// Gateway address.
    pub gateway_ip: Ipv4Address,
    /// Address of the MTFTPv4 server.
    pub server_ip: Ipv4Address,
    /// Server port number.
    pub server_port: u16,
    /// Number of times to send a request packet and wait for a response.
    pub try_count: u16,
    /// Number of seconds to wait for a response to a request packet.
    pub timeout_value: u16,
}

/// An MTFTPv4 option/value string pair (`EFI_MTFTP4_OPTION`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Mtftp4Option {
    /// Null-terminated ASCII option string.
    pub option_str: *const u8,
    /// Null-terminated ASCII value string.
    pub value_str: *const u8,
}

/// Callback to inspect a received packet (`EFI_MTFTP4_CHECK_PACKET`). Any
/// status other than [`Status::SUCCESS`] aborts the transfer.
pub type Mtftp4CheckPacketFn = unsafe extern "efiapi" fn(
    this: *mut Mtftp4Protocol,
    token: *mut Mtftp4Token,
    packet_len: u16,
    packet: *const Mtftp4Packet,
) -> Status;

/// Callback on a timeout (`EFI_MTFTP4_TIMEOUT_CALLBACK`). Any status other
/// than [`Status::SUCCESS`] aborts the transfer.
pub type Mtftp4TimeoutCallbackFn =
    unsafe extern "efiapi" fn(this: *mut Mtftp4Protocol, token: *mut Mtftp4Token) -> Status;

/// Callback to provide data for [`Mtftp4Protocol::write_file`]
/// (`EFI_MTFTP4_PACKET_NEEDED`).
///
/// On input, `length` is the wanted number of bytes. The callback sets
/// `buffer` to its data and `length` to the available number of bytes. A
/// `length` of zero ends the session.
///
/// The driver frees `buffer` with `FreePool()`, so it must be allocated from
/// pool memory.
pub type Mtftp4PacketNeededFn = unsafe extern "efiapi" fn(
    this: *mut Mtftp4Protocol,
    token: *mut Mtftp4Token,
    length: *mut u16,
    buffer: *mut *mut c_void,
) -> Status;

/// Token for [`Mtftp4Protocol::read_file`],
/// [`Mtftp4Protocol::write_file`], and [`Mtftp4Protocol::read_directory`]
/// (`EFI_MTFTP4_TOKEN`).
#[derive(Debug)]
#[repr(C)]
pub struct Mtftp4Token {
    /// Result of the operation.
    pub status: Status,
    /// Signaled when the operation completes. If null, the function
    /// blocks until the operation completes.
    pub event: Event,
    /// Parameters that override the configuration data, or null.
    pub override_data: *const Mtftp4OverrideData,
    /// Null-terminated ASCII file name.
    pub filename: *const u8,
    /// Null-terminated ASCII mode string. If null, "octet" is used.
    pub mode_str: *const u8,
    /// Number of entries in `option_list`.
    pub option_count: u32,
    /// Option/value string pairs.
    pub option_list: *const Mtftp4Option,
    /// On input, the size of `buffer` in bytes. On output, the number of
    /// transferred bytes.
    pub buffer_size: u64,
    /// Data buffer for downloads and uploads.
    pub buffer: *mut c_void,
    /// Context passed to the callbacks.
    pub context: *mut c_void,
    /// Called for each received data, OACK, or error packet.
    pub check_packet: Option<Mtftp4CheckPacketFn>,
    /// Called on a timeout.
    pub timeout_callback: Option<Mtftp4TimeoutCallbackFn>,
    /// Called to get data to upload. Only used by
    /// [`Mtftp4Protocol::write_file`] if `buffer` is null.
    pub packet_needed: Option<Mtftp4PacketNeededFn>,
}

newtype_enum! {
    /// MTFTPv4 packet opcode (`EFI_MTFTP4_OPCODE_*`).
    pub enum Mtftp4Opcode: u16 => {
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
    /// MTFTPv4 error packet code (`EFI_MTFTP4_ERRORCODE_*`).
    pub enum Mtftp4ErrorCode: u16 => {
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

/// Header of an MTFTPv4 read or write request (`EFI_MTFTP4_REQ_HEADER`).
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct Mtftp4ReqHeader {
    /// [`Mtftp4Opcode::RRQ`] or [`Mtftp4Opcode::WRQ`].
    pub op_code: u16,
    /// File name, as a variable-length array.
    pub filename: [u8; 0],
}

/// Header of an MTFTPv4 option acknowledgement (`EFI_MTFTP4_OACK_HEADER`).
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct Mtftp4OackHeader {
    /// [`Mtftp4Opcode::OACK`].
    pub op_code: u16,
    /// Option strings, as a variable-length array.
    pub data: [u8; 0],
}

/// Header of an MTFTPv4 data packet (`EFI_MTFTP4_DATA_HEADER`).
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct Mtftp4DataHeader {
    /// [`Mtftp4Opcode::DATA`].
    pub op_code: u16,
    /// Block number.
    pub block: u16,
    /// Content, as a variable-length array.
    pub data: [u8; 0],
}

/// Header of an MTFTPv4 acknowledgement (`EFI_MTFTP4_ACK_HEADER`).
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct Mtftp4AckHeader {
    /// [`Mtftp4Opcode::ACK`].
    pub op_code: u16,
    /// Block number of the acknowledged data packet.
    pub block: [u16; 1],
}

/// Reserved: header of an MTFTPv4 data packet with a big block number
/// (`EFI_MTFTP4_DATA8_HEADER`).
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct Mtftp4Data8Header {
    /// [`Mtftp4Opcode::DATA8`].
    pub op_code: u16,
    /// Block number.
    pub block: u64,
    /// Content, as a variable-length array.
    pub data: [u8; 0],
}

/// Reserved: header of an MTFTPv4 acknowledgement with a big block number
/// (`EFI_MTFTP4_ACK8_HEADER`).
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct Mtftp4Ack8Header {
    /// [`Mtftp4Opcode::ACK8`].
    pub op_code: u16,
    /// Block number of the acknowledged data packet.
    pub block: [u64; 1],
}

/// Header of an MTFTPv4 error packet (`EFI_MTFTP4_ERROR_HEADER`).
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct Mtftp4ErrorHeader {
    /// [`Mtftp4Opcode::ERROR`].
    pub op_code: u16,
    /// An [`Mtftp4ErrorCode`].
    pub error_code: u16,
    /// Error message, as a variable-length array.
    pub error_message: [u8; 0],
}

/// An MTFTPv4 packet (`EFI_MTFTP4_PACKET`).
///
/// All fields, including `op_code`, are in network byte order.
#[derive(Clone, Copy)]
#[repr(C, packed)]
pub union Mtftp4Packet {
    /// An [`Mtftp4Opcode`] that selects the valid field.
    pub op_code: u16,
    pub rrq: Mtftp4ReqHeader,
    pub wrq: Mtftp4ReqHeader,
    pub oack: Mtftp4OackHeader,
    pub data: Mtftp4DataHeader,
    pub ack: Mtftp4AckHeader,
    /// Reserved.
    pub data8: Mtftp4Data8Header,
    /// Reserved.
    pub ack8: Mtftp4Ack8Header,
    pub error: Mtftp4ErrorHeader,
}

impl Debug for Mtftp4Packet {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // This is a union type, so we can't access the internal data.
        f.debug_struct("Mtftp4Packet").finish()
    }
}

// Compile-time ABI checks.
//
// The spec and EDK2 declare the packet types inside `#pragma pack(1)`. The
// types that end in a variable-length byte array are smaller than their C
// counterparts by the one-element array that C uses as placeholder, so
// `Mtftp4Packet` is 10 instead of 11 bytes.
const _: () = {
    check_abi! {
        Mtftp4ReqHeader => 2,
        Mtftp4OackHeader => 2,
        Mtftp4DataHeader => 4,
        Mtftp4AckHeader => 4,
        Mtftp4Data8Header => 10,
        Mtftp4Ack8Header => 10,
        Mtftp4ErrorHeader => 4,
        Mtftp4Packet => 10,
    }
};
