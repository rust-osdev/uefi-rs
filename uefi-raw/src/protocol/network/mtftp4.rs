// SPDX-License-Identifier: MIT OR Apache-2.0

//! MTFTPv4 Protocol.
//!
//! See UEFI 2.11 section 30.3.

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

    /// Configure the instance. Null `mtftp_config_data` resets it.
    pub configure: unsafe extern "efiapi" fn(
        this: *mut Self,
        mtftp_config_data: *const Mtftp4ConfigData,
    ) -> Status,

    /// Query file information from the server. The caller frees `packet`.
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

    /// Parse the options of an OACK packet. The caller frees `option_list`,
    /// but its entries point into `packet`.
    pub parse_options: unsafe extern "efiapi" fn(
        this: *const Self,
        packet_len: u32,
        packet: *const Mtftp4Packet,
        option_count: *mut u32,
        option_list: *mut *mut Mtftp4Option,
    ) -> Status,

    /// Download a file.
    pub read_file: unsafe extern "efiapi" fn(this: *mut Self, token: *mut Mtftp4Token) -> Status,

    /// Upload a file.
    pub write_file: unsafe extern "efiapi" fn(this: *mut Self, token: *mut Mtftp4Token) -> Status,

    /// Download the list of files related to `filename` in the token.
    pub read_directory:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Mtftp4Token) -> Status,

    /// Process pending incoming and outgoing packets.
    pub poll: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
}

impl Mtftp4Protocol {
    pub const GUID: Guid = guid!("78247c57-63db-4708-99c2-a8b4a9a61f6b");

    /// Service binding GUID, with the value that firmware installs. The
    /// spec has a typo in the first field (`0x2e800be`).
    pub const SERVICE_BINDING_GUID: Guid = guid!("2fe800be-8f01-4aa6-946b-d71388e1833f");
}

/// Configuration data of an MTFTPv4 instance (`EFI_MTFTP4_CONFIG_DATA`).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct Mtftp4ConfigData {
    /// Use defaults instead of `station_ip`, `subnet_mask`, and `gateway_ip`.
    pub use_default_setting: Boolean,
    /// Station address.
    pub station_ip: Ipv4Address,
    /// Subnet mask.
    pub subnet_mask: Ipv4Address,
    /// Local port, or zero to pick one automatically.
    pub local_port: u16,
    /// Gateway address.
    pub gateway_ip: Ipv4Address,
    /// Server address.
    pub server_ip: Ipv4Address,
    /// Initial server port, or zero for port 69.
    pub initial_server_port: u16,
    /// Number of attempts per request.
    pub try_count: u16,
    /// Response timeout in seconds.
    pub timeout_value: u16,
}

/// Mode data of an MTFTPv4 instance (`EFI_MTFTP4_MODE_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Mtftp4ModeData {
    /// Configuration data.
    pub config_data: Mtftp4ConfigData,
    /// Number of entries in `supported_options`.
    pub supported_option_count: u8,
    /// Supported options, as null-terminated ASCII strings.
    pub supported_options: *const *const u8,
    /// Number of entries in `unsupported_options`.
    pub unsupported_option_count: u8,
    /// Recognized but unsupported options, as null-terminated ASCII strings.
    pub unsupported_options: *const *const u8,
}

/// Per-operation override of the configuration data
/// (`EFI_MTFTP4_OVERRIDE_DATA`). Zero fields keep the configured value.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct Mtftp4OverrideData {
    /// Gateway address.
    pub gateway_ip: Ipv4Address,
    /// Server address.
    pub server_ip: Ipv4Address,
    /// Server port.
    pub server_port: u16,
    /// Number of attempts per request.
    pub try_count: u16,
    /// Response timeout in seconds.
    pub timeout_value: u16,
}

/// MTFTPv4 option and its value (`EFI_MTFTP4_OPTION`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Mtftp4Option {
    /// Null-terminated ASCII option name.
    pub option_str: *const u8,
    /// Null-terminated ASCII option value.
    pub value_str: *const u8,
}

/// Callback for received packets (`EFI_MTFTP4_CHECK_PACKET`). Returning
/// anything but [`Status::SUCCESS`] aborts the transfer.
pub type Mtftp4CheckPacketFn = unsafe extern "efiapi" fn(
    this: *mut Mtftp4Protocol,
    token: *mut Mtftp4Token,
    packet_len: u16,
    packet: *const Mtftp4Packet,
) -> Status;

/// Callback on timeouts (`EFI_MTFTP4_TIMEOUT_CALLBACK`). Returning
/// anything but [`Status::SUCCESS`] aborts the transfer.
pub type Mtftp4TimeoutCallbackFn =
    unsafe extern "efiapi" fn(this: *mut Mtftp4Protocol, token: *mut Mtftp4Token) -> Status;

/// Callback that provides upload data (`EFI_MTFTP4_PACKET_NEEDED`).
///
/// `length` is the requested size on input and the provided size on output,
/// where zero ends the upload. The driver frees `buffer` with `FreePool()`.
pub type Mtftp4PacketNeededFn = unsafe extern "efiapi" fn(
    this: *mut Mtftp4Protocol,
    token: *mut Mtftp4Token,
    length: *mut u16,
    buffer: *mut *mut c_void,
) -> Status;

/// Token of a file or directory transfer (`EFI_MTFTP4_TOKEN`).
#[derive(Debug)]
#[repr(C)]
pub struct Mtftp4Token {
    /// Result of the operation.
    pub status: Status,
    /// Signaled on completion, or null to make the call blocking.
    pub event: Event,
    /// Configuration overrides, or null.
    pub override_data: *const Mtftp4OverrideData,
    /// Null-terminated ASCII file name.
    pub filename: *const u8,
    /// Null-terminated ASCII transfer mode, or null for "octet".
    pub mode_str: *const u8,
    /// Number of entries in `option_list`.
    pub option_count: u32,
    /// Options to send.
    pub option_list: *const Mtftp4Option,
    /// Size of `buffer` in bytes, updated to the bytes transferred.
    pub buffer_size: u64,
    /// Transfer data.
    pub buffer: *mut c_void,
    /// Context for the callbacks.
    pub context: *mut c_void,
    /// Called for each received packet.
    pub check_packet: Option<Mtftp4CheckPacketFn>,
    /// Called on a timeout.
    pub timeout_callback: Option<Mtftp4TimeoutCallbackFn>,
    /// Provides upload data if `buffer` is null.
    pub packet_needed: Option<Mtftp4PacketNeededFn>,
}

newtype_enum! {
    /// MTFTPv4 packet opcode (`EFI_MTFTP4_OPCODE_*`).
    pub enum Mtftp4Opcode: u16 => {
        /// Read request.
        RRQ = 1,
        /// Write request.
        WRQ = 2,
        DATA = 3,
        ACK = 4,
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
        /// Undefined error, described by the error message.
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

/// Reserved header of an MTFTPv4 DATA8 packet (`EFI_MTFTP4_DATA8_HEADER`).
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

/// Reserved header of an MTFTPv4 ACK8 packet (`EFI_MTFTP4_ACK8_HEADER`).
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

/// MTFTPv4 packet (`EFI_MTFTP4_PACKET`), with all fields in network byte order.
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
    pub data8: Mtftp4Data8Header,
    pub ack8: Mtftp4Ack8Header,
    pub error: Mtftp4ErrorHeader,
}

impl Debug for Mtftp4Packet {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // This is a union type, so we can't access the internal data.
        f.debug_struct("Mtftp4Packet").finish()
    }
}

// The packet types are packed. Types that end in a variable-length array
// are one byte smaller than in C, which uses a one-element placeholder.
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
