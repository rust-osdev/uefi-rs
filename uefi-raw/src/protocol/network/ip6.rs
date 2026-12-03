// SPDX-License-Identifier: MIT OR Apache-2.0

//! IPv6 Protocol.
//!
//! The IPv6 Protocol provides basic IPv6 packet I/O services, including
//! Neighbor Discovery, Multicast Listener Discovery, and a subset of ICMPv6.
//! It is defined in the UEFI Specification, Section 28.5.

use crate::protocol::network::managed_network::ManagedNetworkConfigData;
use crate::protocol::network::snp::NetworkMode;
use crate::time::Time;
use crate::{Boolean, Event, Guid, Ipv6Address, MacAddress, Status, guid, newtype_enum};
use core::ffi::c_void;
use core::fmt::{self, Debug, Formatter};

#[derive(Debug)]
#[repr(C)]
pub struct Ip6Protocol {
    pub get_mode_data: unsafe extern "efiapi" fn(
        this: *const Self,
        ip6_mode_data: *mut Ip6ModeData,
        mnp_config_data: *mut ManagedNetworkConfigData,
        snp_mode_data: *mut NetworkMode,
    ) -> Status,

    /// Sets the operational parameters, or resets the instance if
    /// `ip6_config_data` is null.
    pub configure:
        unsafe extern "efiapi" fn(this: *mut Self, ip6_config_data: *const Ip6ConfigData) -> Status,

    /// Joins or leaves a multicast group. Leaves all groups if `join_flag`
    /// is false and `group_address` is null.
    pub groups: unsafe extern "efiapi" fn(
        this: *mut Self,
        join_flag: Boolean,
        group_address: *const Ipv6Address,
    ) -> Status,

    /// Adds or deletes a routing table entry. All instances share one
    /// routing table.
    pub routes: unsafe extern "efiapi" fn(
        this: *mut Self,
        delete_route: Boolean,
        destination: *const Ipv6Address,
        prefix_length: u8,
        gateway_address: *const Ipv6Address,
    ) -> Status,

    /// Adds, updates, or deletes a neighbor cache entry.
    ///
    /// `timeout` is in 100 ns units. Zero means that the entry is permanent.
    pub neighbors: unsafe extern "efiapi" fn(
        this: *mut Self,
        delete_flag: Boolean,
        target_ip6_address: *const Ipv6Address,
        target_link_address: *const MacAddress,
        timeout: u32,
        override_: Boolean,
    ) -> Status,

    pub transmit:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Ip6CompletionToken) -> Status,

    pub receive:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Ip6CompletionToken) -> Status,

    /// Aborts a pending transmit or receive request, or all of them if
    /// `token` is null.
    pub cancel:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Ip6CompletionToken) -> Status,

    pub poll: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
}

impl Ip6Protocol {
    pub const GUID: Guid = guid!("2c8759d5-5c2d-66ef-925f-b66c101957e2");
    pub const SERVICE_BINDING_GUID: Guid = guid!("ec835dd3-fe0f-617b-a621-b350c3e13388");
}

/// Operational state of an [`Ip6Protocol`] instance.
///
/// The caller must free all buffers that the pointers in this structure
/// point to.
#[derive(Debug)]
#[repr(C)]
pub struct Ip6ModeData {
    /// All other fields are undefined until this is true.
    pub is_started: Boolean,
    /// Maximum packet size, in bytes, that the upper layer may transmit.
    pub max_packet_size: u32,
    pub config_data: Ip6ConfigData,
    /// True if the instance has a station address and prefix length.
    pub is_configured: Boolean,
    pub address_count: u32,
    pub address_list: *mut Ip6AddressInfo,
    pub group_count: u32,
    pub group_table: *mut Ipv6Address,
    pub route_count: u32,
    pub route_table: *mut Ip6RouteTable,
    pub neighbor_count: u32,
    pub neighbor_cache: *mut Ip6NeighborCache,
    pub prefix_count: u32,
    /// On-link prefix table.
    pub prefix_table: *mut Ip6AddressInfo,
    pub icmp_type_count: u32,
    /// ICMP types and codes that the driver supports.
    pub icmp_type_list: *mut Ip6IcmpType,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Ip6ConfigData {
    /// Default value of the "Next Header" field of transmitted and received
    /// packets.
    pub default_protocol: u8,
    pub accept_any_protocol: Boolean,
    pub accept_icmp_errors: Boolean,
    pub accept_promiscuous: Boolean,
    /// Destination of transmitted packets. Ignored if unspecified.
    pub destination_address: Ipv6Address,
    /// If unspecified, the driver selects a source address.
    pub station_address: Ipv6Address,
    pub traffic_class: u8,
    pub hop_limit: u8,
    pub flow_label: u32,
    /// Receive timeout in microseconds for each assembled packet. Zero
    /// means that assembled packets are never dropped.
    pub receive_timeout: u32,
    /// Transmit timeout in microseconds for each outgoing packet. Zero
    /// means that outgoing packets are never dropped.
    pub transmit_timeout: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Ip6AddressInfo {
    pub address: Ipv6Address,
    pub prefix_length: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Ip6RouteTable {
    /// Next hop for packets to `destination`. All zeros means that the
    /// prefix is on-link.
    pub gateway: Ipv6Address,
    pub destination: Ipv6Address,
    pub prefix_length: u8,
}

newtype_enum! {
    /// State of an [`Ip6NeighborCache`] entry, as defined in RFC 4861.
    pub enum Ip6NeighborState: i32 => {
        /// Address resolution is in progress (`EfiNeighborInComplete`).
        INCOMPLETE = 0,
        REACHABLE = 1,
        STALE = 2,
        DELAY = 3,
        PROBE = 4,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Ip6NeighborCache {
    /// On-link unicast or anycast address of the neighbor.
    pub neighbor: Ipv6Address,
    pub link_address: MacAddress,
    pub state: Ip6NeighborState,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Ip6IcmpType {
    /// ICMPv6 message type.
    pub type_: u8,
    /// ICMPv6 message code.
    pub code: u8,
}

impl Ip6IcmpType {
    // Types of error messages.
    pub const DEST_UNREACHABLE: u8 = 0x1;
    pub const PACKET_TOO_BIG: u8 = 0x2;
    pub const TIME_EXCEEDED: u8 = 0x3;
    pub const PARAMETER_PROBLEM: u8 = 0x4;

    // Types of informational messages.
    pub const ECHO_REQUEST: u8 = 0x80;
    pub const ECHO_REPLY: u8 = 0x81;
    pub const LISTENER_QUERY: u8 = 0x82;
    pub const LISTENER_REPORT: u8 = 0x83;
    pub const LISTENER_DONE: u8 = 0x84;
    pub const ROUTER_SOLICIT: u8 = 0x85;
    pub const ROUTER_ADVERTISE: u8 = 0x86;
    pub const NEIGHBOR_SOLICIT: u8 = 0x87;
    pub const NEIGHBOR_ADVERTISE: u8 = 0x88;
    pub const REDIRECT: u8 = 0x89;
    pub const LISTENER_REPORT_2: u8 = 0x8f;

    // Codes for `DEST_UNREACHABLE`.
    pub const NO_ROUTE_TO_DEST: u8 = 0x0;
    pub const COMM_PROHIBITED: u8 = 0x1;
    pub const BEYOND_SCOPE: u8 = 0x2;
    pub const ADDR_UNREACHABLE: u8 = 0x3;
    pub const PORT_UNREACHABLE: u8 = 0x4;
    pub const SOURCE_ADDR_FAILED: u8 = 0x5;
    pub const ROUTE_REJECTED: u8 = 0x6;

    // Codes for `TIME_EXCEEDED`.
    pub const TIMEOUT_HOP_LIMIT: u8 = 0x0;
    pub const TIMEOUT_REASSEMBLE: u8 = 0x1;

    // Codes for `PARAMETER_PROBLEM`.
    pub const ERRONEOUS_HEADER: u8 = 0x0;
    pub const UNRECOGNIZE_NEXT_HDR: u8 = 0x1;
    pub const UNRECOGNIZE_OPTION: u8 = 0x2;
}

/// Token for [`Ip6Protocol::transmit`] and [`Ip6Protocol::receive`].
#[derive(Debug)]
#[repr(C)]
pub struct Ip6CompletionToken {
    /// Signaled after `status` was updated.
    pub event: Event,
    pub status: Status,
    pub packet: Ip6Packet,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub union Ip6Packet {
    /// Filled in by the driver for receive operations.
    pub rx_data: *mut Ip6ReceiveData,
    /// Filled in by the caller for transmit operations.
    pub tx_data: *const Ip6TransmitData,
}

impl Debug for Ip6Packet {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // This is a union type, so we can't access the internal data.
        f.debug_struct("Ip6Packet").finish_non_exhaustive()
    }
}

/// A received packet. It is owned by the driver and must not be accessed
/// after `recycle_signal` was signaled.
#[derive(Debug)]
#[repr(C)]
pub struct Ip6ReceiveData {
    /// Zero-filled if receive timestamps are disabled or unsupported.
    pub time_stamp: Time,
    /// Signal this event to return the packet to the driver.
    pub recycle_signal: Event,
    /// Length of the IPv6 header plus all extension headers.
    pub header_length: u32,
    /// Header of the first fragment.
    pub header: *mut Ip6Header,
    /// Sum of the lengths of all fragments.
    pub data_length: u32,
    pub fragment_count: u32,
    /// Flexible array member with `fragment_count` entries.
    pub fragment_table: [Ip6FragmentData; 0],
}

/// A packet to transmit, possibly split into multiple fragments.
#[derive(Debug)]
#[repr(C)]
pub struct Ip6TransmitData {
    /// If unspecified, the configured destination address is used.
    pub destination_address: Ipv6Address,
    /// Optional per-packet overrides.
    pub override_data: *const Ip6OverrideData,
    /// Total length of `ext_hdrs` in bytes.
    pub ext_hdrs_length: u32,
    /// Extension headers. Ignored if `ext_hdrs_length` is zero.
    pub ext_hdrs: *const c_void,
    /// Protocol of the first extension header. Ignored if
    /// `ext_hdrs_length` is zero.
    pub next_header: u8,
    /// Sum of the lengths of all fragments.
    pub data_length: u32,
    pub fragment_count: u32,
    /// Flexible array member with `fragment_count` entries.
    pub fragment_table: [Ip6FragmentData; 0],
}

/// Overrides the configured parameters for a single
/// [`Ip6Protocol::transmit`] call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Ip6OverrideData {
    pub protocol: u8,
    pub hop_limit: u8,
    pub flow_label: u32,
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Ip6FragmentData {
    pub fragment_length: u32,
    pub fragment_buffer: *mut c_void,
}

/// IPv6 packet header. Multi-byte fields are in network byte order.
///
/// The C definition splits the first four bytes into the bit fields
/// `TrafficClassH:4`, `Version:4`, `FlowLabelH:4`, `TrafficClassL:4`, and
/// `FlowLabelL:16`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C, packed)]
pub struct Ip6Header {
    /// High bits of the traffic class (bits 0..4) and version (bits 4..8).
    pub traffic_class_h_and_version: u8,
    /// High bits of the flow label (bits 0..4) and low bits of the traffic
    /// class (bits 4..8).
    pub flow_label_h_and_traffic_class_l: u8,
    pub flow_label_l: u16,
    pub payload_length: u16,
    pub next_header: u8,
    pub hop_limit: u8,
    pub source_address: Ipv6Address,
    pub destination_address: Ipv6Address,
}

const _: () = {
    assert!(size_of::<Ip6ConfigData>() == 52);
    assert!(align_of::<Ip6ConfigData>() == 4);
    assert!(size_of::<Ip6AddressInfo>() == 17);
    assert!(size_of::<Ip6RouteTable>() == 33);
    assert!(size_of::<Ip6NeighborCache>() == 52);
    assert!(size_of::<Ip6OverrideData>() == 8);
    // `EFI_IP6_HEADER` is declared inside `#pragma pack(1)`.
    assert!(size_of::<Ip6Header>() == 40);
    assert!(align_of::<Ip6Header>() == 1);
};
