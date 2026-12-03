// SPDX-License-Identifier: MIT OR Apache-2.0

//! IPv4 Protocol.
//!
//! The IPv4 Protocol provides basic IPv4 packet I/O services. It is defined
//! in the UEFI Specification, Section 28.3.

use crate::protocol::network::managed_network::ManagedNetworkConfigData;
use crate::protocol::network::snp::NetworkMode;
use crate::time::Time;
use crate::{Boolean, Event, Guid, Ipv4Address, Status, guid};
use core::ffi::c_void;
use core::fmt::{self, Debug, Formatter};

#[derive(Debug)]
#[repr(C)]
pub struct Ip4Protocol {
    pub get_mode_data: unsafe extern "efiapi" fn(
        this: *const Self,
        ip4_mode_data: *mut Ip4ModeData,
        mnp_config_data: *mut ManagedNetworkConfigData,
        snp_mode_data: *mut NetworkMode,
    ) -> Status,

    /// Sets the operational parameters, or resets the instance if
    /// `ip_config_data` is null.
    pub configure:
        unsafe extern "efiapi" fn(this: *mut Self, ip_config_data: *const Ip4ConfigData) -> Status,

    /// Joins or leaves a multicast group. Leaves all groups if `join_flag`
    /// is false and `group_address` is null.
    pub groups: unsafe extern "efiapi" fn(
        this: *mut Self,
        join_flag: Boolean,
        group_address: *const Ipv4Address,
    ) -> Status,

    /// Adds or deletes a routing table entry.
    pub routes: unsafe extern "efiapi" fn(
        this: *mut Self,
        delete_route: Boolean,
        subnet_address: *const Ipv4Address,
        subnet_mask: *const Ipv4Address,
        gateway_address: *const Ipv4Address,
    ) -> Status,

    pub transmit:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Ip4CompletionToken) -> Status,

    pub receive:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Ip4CompletionToken) -> Status,

    /// Aborts a pending transmit or receive request, or all of them if
    /// `token` is null.
    pub cancel:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Ip4CompletionToken) -> Status,

    pub poll: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
}

impl Ip4Protocol {
    pub const GUID: Guid = guid!("41d94cd2-35b6-455a-8258-d4e51334aadd");
    pub const SERVICE_BINDING_GUID: Guid = guid!("c51711e7-b4bf-404a-bfb8-0a048ef1ffe4");
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct Ip4RouteTable {
    pub subnet_addr: Ipv4Address,
    pub subnet_mask: Ipv4Address,
    pub gateway_addr: Ipv4Address,
}

/// Defined in [UEFI Specification, Section 28.3.5](https://uefi.org/specs/UEFI/2.11/28_Network_Protocols_TCP_IP_and_Configuration.html#efi-ip4-protocol-getmodedata)
#[derive(Debug)]
#[repr(C)]
pub struct Ip4ModeData {
    /// Set to [`Boolean::TRUE`] after an associated [`Ip4Protocol`] instance
    /// has been successfully configured.
    pub is_started: Boolean,
    /// The maximum packet size, in bytes, of the packet which the
    /// upper layer driver could feed.
    pub max_packet_size: u32,
    /// Current configuration settings.
    pub config_data: Ip4ConfigData,
    /// Set to [`Boolean::TRUE`] when an associated [`Ip4Protocol`] instance
    /// has a station address and subnet mask.
    pub is_configured: Boolean,
    /// Number of joined multicast groups.
    pub group_count: u32,
    /// List of joined multicast group addresses.
    pub group_table: *mut Ipv4Address,
    /// Number of entries in the routing table.
    pub route_count: u32,
    /// Routing table entries.
    pub route_table: *mut Ip4RouteTable,
    /// Number of entries in the supported ICMP types list.
    pub icmp_type_count: u32,
    /// Array of ICMP types and codes that are supported.
    pub icmp_type_list: *mut Ip4IcmpType,
}

/// Defined in [UEFI Specification, Section 28.3.5](https://uefi.org/specs/UEFI/2.11/28_Network_Protocols_TCP_IP_and_Configuration.html#efi-ip4-protocol-getmodedata)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Ip4IcmpType {
    /// ICMP message type.
    pub type_: u8,
    /// ICMP message code.
    pub code: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Ip4ConfigData {
    /// Default protocol to be used.
    ///
    /// See <https://www.iana.org/assignments/protocol-numbers/protocol-numbers.xhtml>.
    pub default_protocol: u8,
    /// Set to `TRUE` to receive all IPv4 packets.
    pub accept_any_protocol: Boolean,
    /// Set to `TRUE` to receive ICMP error packets.
    pub accept_icmp_errors: Boolean,
    /// Set to `TRUE` to receive broadcast IPv4 packets.
    pub accept_broadcast: Boolean,
    /// Set to `TRUE` to receive all IPv4 packets in promiscuous mode.
    pub accept_promiscuous: Boolean,
    /// Set to `TRUE` to use the default IPv4 address and routing
    /// table.
    pub use_default_address: Boolean,
    /// Station IPv4 address.
    pub station_address: Ipv4Address,
    /// Subnet mask for the station address.
    pub subnet_mask: Ipv4Address,
    /// Type of service field in transmitted IPv4 packets.
    pub type_of_service: u8,
    /// Time to live field in transmitted IPv4 packets.
    pub time_to_live: u8,
    /// Set to `TRUE` to disable fragmentation.
    pub do_not_fragment: Boolean,
    /// Set to `TRUE` to enable raw data mode.
    pub raw_data: Boolean,
    /// Receive timeout in microseconds for each assembled packet. Zero
    /// means that assembled packets are never dropped.
    pub receive_timeout: u32,
    /// Transmit timeout in microseconds for each outgoing packet. Zero
    /// means that outgoing packets are never dropped.
    pub transmit_timeout: u32,
}

/// Token for [`Ip4Protocol::transmit`] and [`Ip4Protocol::receive`].
#[derive(Debug)]
#[repr(C)]
pub struct Ip4CompletionToken {
    /// Signaled after `status` was updated.
    pub event: Event,
    pub status: Status,
    pub packet: Ip4Packet,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub union Ip4Packet {
    /// Filled in by the driver for receive operations.
    pub rx_data: *mut Ip4ReceiveData,
    /// Filled in by the caller for transmit operations.
    pub tx_data: *const Ip4TransmitData,
}

impl Debug for Ip4Packet {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // This is a union type, so we can't access the internal data.
        f.debug_struct("Ip4Packet").finish_non_exhaustive()
    }
}

/// A received packet. It is owned by the driver and must not be accessed
/// after `recycle_signal` was signaled.
#[derive(Debug)]
#[repr(C)]
pub struct Ip4ReceiveData {
    /// Zero-filled if receive timestamps are disabled or unsupported.
    pub time_stamp: Time,
    /// Signal this event to return the packet to the driver.
    pub recycle_signal: Event,
    /// Zero in raw data mode.
    pub header_length: u32,
    /// Header of the first fragment. Null in raw data mode.
    pub header: *mut Ip4Header,
    pub options_length: u32,
    /// Options of the first fragment. May be null.
    pub options: *mut c_void,
    /// Sum of the lengths of all fragments.
    pub data_length: u32,
    pub fragment_count: u32,
    /// Flexible array member with `fragment_count` entries.
    pub fragment_table: [Ip4FragmentData; 0],
}

/// A packet to transmit, possibly split into multiple fragments.
#[derive(Debug)]
#[repr(C)]
pub struct Ip4TransmitData {
    /// Ignored in raw data mode.
    pub destination_address: Ipv4Address,
    /// Optional per-packet overrides. Ignored in raw data mode.
    pub override_data: *const Ip4OverrideData,
    /// Ignored in raw data mode.
    pub options_length: u32,
    /// Ignored if `options_length` is zero or in raw data mode.
    pub options_buffer: *const c_void,
    /// Sum of the lengths of all fragments.
    pub total_data_length: u32,
    pub fragment_count: u32,
    /// Flexible array member with `fragment_count` entries.
    pub fragment_table: [Ip4FragmentData; 0],
}

/// Overrides the configured parameters for a single
/// [`Ip4Protocol::transmit`] call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Ip4OverrideData {
    pub source_address: Ipv4Address,
    /// Overrides the gateway from the routing table, unless it is
    /// `0.0.0.0`.
    pub gateway_address: Ipv4Address,
    pub protocol: u8,
    pub type_of_service: u8,
    pub time_to_live: u8,
    pub do_not_fragment: Boolean,
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Ip4FragmentData {
    pub fragment_length: u32,
    pub fragment_buffer: *mut c_void,
}

/// IPv4 packet header. Multi-byte fields are in network byte order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C, packed)]
pub struct Ip4Header {
    /// Header length in 32-bit words (bits 0..4) and version (bits 4..8).
    ///
    /// The C definition uses the bit fields `HeaderLength:4` and
    /// `Version:4`.
    pub header_length_and_version: u8,
    pub type_of_service: u8,
    pub total_length: u16,
    pub identification: u16,
    pub fragmentation: u16,
    pub time_to_live: u8,
    pub protocol: u8,
    pub checksum: u16,
    pub source_address: Ipv4Address,
    pub destination_address: Ipv4Address,
}

const _: () = {
    assert!(size_of::<Ip4ConfigData>() == 28);
    assert!(align_of::<Ip4ConfigData>() == 4);
    assert!(size_of::<Ip4OverrideData>() == 12);
    // `EFI_IP4_HEADER` is declared inside `#pragma pack(1)`.
    assert!(size_of::<Ip4Header>() == 20);
    assert!(align_of::<Ip4Header>() == 1);
};
