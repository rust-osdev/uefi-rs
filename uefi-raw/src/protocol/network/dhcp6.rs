// SPDX-License-Identifier: MIT OR Apache-2.0

//! DHCPv6 Protocol, defined in section 29.3 of the UEFI Specification.

use crate::{Boolean, Event, Guid, Ipv6Address, Status, guid, newtype_enum};
use core::ffi::c_void;

newtype_enum! {
    /// State of the IA that is configured in a [`Dhcp6Protocol`] instance.
    pub enum Dhcp6State: i32 => {
        INIT       = 0x0,
        SELECTING  = 0x1,
        REQUESTING = 0x2,
        DECLINING  = 0x3,
        CONFIRMING = 0x4,
        RELEASING  = 0x5,
        BOUND      = 0x6,
        RENEWING   = 0x7,
        REBINDING  = 0x8,
    }
}

newtype_enum! {
    /// Event in the DHCPv6 process that is passed to the [`Dhcp6CallbackFn`].
    ///
    /// EDK2 names the last two events `Dhcp6EnterRenewing` and
    /// `Dhcp6EnterRebinding`, with the same values.
    pub enum Dhcp6Event: i32 => {
        SEND_SOLICIT     = 0x0,
        RCVD_ADVERTISE   = 0x1,
        SELECT_ADVERTISE = 0x2,
        SEND_REQUEST     = 0x3,
        RCVD_REPLY       = 0x4,
        RCVD_RECONFIGURE = 0x5,
        SEND_DECLINE     = 0x6,
        SEND_CONFIRM     = 0x7,
        SEND_RELEASE     = 0x8,
        SEND_RENEW       = 0x9,
        SEND_REBIND      = 0xa,
    }
}

newtype_enum! {
    /// Type of an identity association (IA).
    pub enum Dhcp6IaType: u16 => {
        /// IA for non-temporary addresses.
        NA = 3,
        /// IA for temporary addresses.
        TA = 4,
    }
}

/// A DHCPv6 option inside the packed option data of a [`Dhcp6Packet`].
///
/// All fields are in network byte order.
#[derive(Debug)]
#[repr(C, packed)]
pub struct Dhcp6PacketOption {
    pub op_code: u16,
    /// Length of `data` in bytes.
    pub op_len: u16,

    /// Start of the DHCPv6 option data.
    ///
    /// Note that this field is actually a variable-length array.
    pub data: [u8; 0],
}

/// The header of a [`Dhcp6Packet`], as defined in RFC 3315.
///
/// The C definition is a 32-bit bit field. The spec lists `TransactionId`
/// first, but EDK2 lists `MessageType` first, which matches the wire
/// format: the message type is the first byte, followed by the 24-bit
/// transaction ID in network byte order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C, packed)]
pub struct Dhcp6Header {
    pub message_type: u8,
    pub transaction_id: [u8; 3],
}

/// A DHCPv6 packet, in network byte order.
///
/// The C definition nests `header` and `option` in an inner `Dhcp6`
/// struct. The layout is the same, because the struct is packed.
#[derive(Debug)]
#[repr(C, packed)]
pub struct Dhcp6Packet {
    /// Size of the whole packet buffer.
    pub size: u32,
    /// Length of the packet from the first byte of `header` to the last
    /// byte of `option`.
    pub length: u32,
    pub header: Dhcp6Header,

    /// Start of the DHCPv6 packed option data.
    ///
    /// Note that this field is actually a variable-length array.
    pub option: [u8; 0],
}

/// DHCPv6 unique identifier (DUID) of a client or server.
#[derive(Debug)]
#[repr(C)]
pub struct Dhcp6Duid {
    /// Length of `duid` in bytes.
    pub length: u16,

    /// The DUID octets.
    ///
    /// Note that this field is actually a variable-length array.
    pub duid: [u8; 0],
}

/// Retransmission parameters for DHCPv6 packets, as defined in RFC 3315.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Dhcp6Retransmission {
    /// Initial retransmission timeout.
    pub irt: u32,
    /// Maximum retransmission count. Zero means no limit.
    pub mrc: u32,
    /// Maximum retransmission timeout. Zero means no limit.
    pub mrt: u32,
    /// Maximum retransmission duration. Zero means no limit.
    pub mrd: u32,
}

/// An IPv6 address that is associated with an IA.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Dhcp6IaAddress {
    pub ip_address: Ipv6Address,
    /// Preferred lifetime in seconds.
    pub preferred_lifetime: u32,
    /// Valid lifetime in seconds.
    pub valid_lifetime: u32,
}

/// Type and identifier of an IA.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Dhcp6IaDescriptor {
    pub type_: Dhcp6IaType,
    pub ia_id: u32,
}

/// The IA that is configured in a [`Dhcp6Protocol`] instance.
#[derive(Debug)]
#[repr(C)]
pub struct Dhcp6Ia {
    pub descriptor: Dhcp6IaDescriptor,
    pub state: Dhcp6State,
    /// The latest Reply packet. May be null.
    pub reply_packet: *mut Dhcp6Packet,
    pub ia_address_count: u32,

    /// The IPv6 addresses of the IA.
    ///
    /// Note that this field is actually a variable-length array.
    pub ia_address: [Dhcp6IaAddress; 0],
}

/// Operational data of a [`Dhcp6Protocol`] instance.
///
/// The caller must free both buffers.
#[derive(Debug)]
#[repr(C)]
pub struct Dhcp6ModeData {
    pub client_id: *mut Dhcp6Duid,
    pub ia: *mut Dhcp6Ia,
}

/// Callback to intercept events in the DHCPv6 process.
///
/// Corresponds to `EFI_DHCP6_CALLBACK`.
pub type Dhcp6CallbackFn = unsafe extern "efiapi" fn(
    this: *mut Dhcp6Protocol,
    context: *const c_void,
    current_state: Dhcp6State,
    dhcp6_event: Dhcp6Event,
    packet: *const Dhcp6Packet,
    new_packet: *mut *mut Dhcp6Packet,
) -> Status;

/// Callback to receive the Reply packets of
/// [`Dhcp6Protocol::info_request`].
///
/// Corresponds to `EFI_DHCP6_INFO_CALLBACK`.
pub type Dhcp6InfoCallbackFn = unsafe extern "efiapi" fn(
    this: *mut Dhcp6Protocol,
    context: *const c_void,
    packet: *const Dhcp6Packet,
) -> Status;

/// Configuration of a [`Dhcp6Protocol`] instance.
///
/// When returned by [`Dhcp6Protocol::get_mode_data`], the caller must free
/// `option_list`, each option in it, and `solicit_retransmission`.
#[derive(Debug)]
#[repr(C)]
pub struct Dhcp6ConfigData {
    pub dhcp6_callback: Option<Dhcp6CallbackFn>,
    pub callback_context: *mut c_void,
    pub option_count: u32,
    pub option_list: *mut *mut Dhcp6PacketOption,
    pub ia_descriptor: Dhcp6IaDescriptor,
    pub ia_info_event: Event,
    pub reconfigure_accept: Boolean,
    pub rapid_commit: Boolean,
    pub solicit_retransmission: *mut Dhcp6Retransmission,
}

/// Gets IPv6 addresses and other configuration parameters from DHCPv6
/// servers.
#[derive(Debug)]
#[repr(C)]
pub struct Dhcp6Protocol {
    pub get_mode_data: unsafe extern "efiapi" fn(
        this: *const Self,
        dhcp6_mode_data: *mut Dhcp6ModeData,
        dhcp6_config_data: *mut Dhcp6ConfigData,
    ) -> Status,
    pub configure: unsafe extern "efiapi" fn(
        this: *mut Self,
        dhcp6_cfg_data: *const Dhcp6ConfigData,
    ) -> Status,
    pub start: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
    pub info_request: unsafe extern "efiapi" fn(
        this: *mut Self,
        send_client_id: Boolean,
        option_request: *const Dhcp6PacketOption,
        option_count: u32,
        option_list: *const *const Dhcp6PacketOption,
        retransmission: *const Dhcp6Retransmission,
        timeout_event: Event,
        reply_callback: Dhcp6InfoCallbackFn,
        callback_context: *const c_void,
    ) -> Status,
    pub renew_rebind: unsafe extern "efiapi" fn(this: *mut Self, rebind_request: Boolean) -> Status,
    pub decline: unsafe extern "efiapi" fn(
        this: *mut Self,
        address_count: u32,
        addresses: *const Ipv6Address,
    ) -> Status,
    pub release: unsafe extern "efiapi" fn(
        this: *mut Self,
        address_count: u32,
        addresses: *const Ipv6Address,
    ) -> Status,
    pub stop: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
    pub parse: unsafe extern "efiapi" fn(
        this: *const Self,
        packet: *const Dhcp6Packet,
        option_count: *mut u32,
        packet_option_list: *mut *mut Dhcp6PacketOption,
    ) -> Status,
}

impl Dhcp6Protocol {
    pub const GUID: Guid = guid!("87c8bad7-0595-4053-8297-dede395f5d5b");
    pub const SERVICE_BINDING_GUID: Guid = guid!("9fb9a8a1-2f4a-43a6-889c-d0f7b6c47ad5");
}

// Layout derived from the C definitions. The C sizes of the structs that
// end in a flexible array member are larger, because they declare it as
// an array of one element.
const _: () = {
    use core::mem::offset_of;

    assert!(size_of::<Dhcp6PacketOption>() == 4);
    assert!(size_of::<Dhcp6Header>() == 4);
    assert!(size_of::<Dhcp6Packet>() == 12);
    assert!(offset_of!(Dhcp6Packet, option) == 12);
    assert!(size_of::<Dhcp6Duid>() == 2);
    assert!(size_of::<Dhcp6IaAddress>() == 24);
    // `Type` is followed by two bytes of padding.
    assert!(size_of::<Dhcp6IaDescriptor>() == 8);
    assert!(offset_of!(Dhcp6IaDescriptor, ia_id) == 4);
    assert!(offset_of!(Dhcp6Ia, state) == 8);
    #[cfg(target_pointer_width = "64")]
    assert!(offset_of!(Dhcp6Ia, ia_address) == 28);
    #[cfg(target_pointer_width = "32")]
    assert!(offset_of!(Dhcp6Ia, ia_address) == 20);
};
