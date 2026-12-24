// SPDX-License-Identifier: MIT OR Apache-2.0

//! UDPv6 protocol. See UEFI 2.11 section 30.2.

use crate::protocol::network::ip6::Ip6ModeData;
use crate::protocol::network::managed_network::ManagedNetworkConfigData;
use crate::protocol::network::snp::NetworkMode;
use crate::time::Time;
use crate::{Boolean, Event, Guid, Ipv6Address, Status, guid};
use core::ffi::c_void;
use core::fmt::{self, Debug, Formatter};

/// Configuration of a [`Udp6Protocol`] instance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Udp6ConfigData {
    pub accept_promiscuous: Boolean,
    pub accept_any_port: Boolean,
    pub allow_duplicate_port: Boolean,
    pub traffic_class: u8,
    pub hop_limit: u8,
    /// Receive timeout in microseconds. Zero means no timeout.
    pub receive_timeout: u32,
    /// Transmit timeout in microseconds. Zero means no timeout.
    pub transmit_timeout: u32,
    pub station_address: Ipv6Address,
    pub station_port: u16,
    pub remote_address: Ipv6Address,
    pub remote_port: u16,
}

/// Addresses and ports of a packet (`EFI_UDP6_SESSION_DATA`).
///
/// When transmitting, only the destination fields are used.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Udp6SessionData {
    pub source_address: Ipv6Address,
    /// Source port in host byte order.
    pub source_port: u16,
    pub destination_address: Ipv6Address,
    /// Destination port in host byte order.
    pub destination_port: u16,
}

/// One buffer of a fragmented packet (`EFI_UDP6_FRAGMENT_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Udp6FragmentData {
    pub fragment_length: u32,
    pub fragment_buffer: *mut c_void,
}

/// Received packet, which the consumer releases by signaling `recycle_signal`.
#[derive(Debug)]
#[repr(C)]
pub struct Udp6ReceiveData {
    /// Time when the packet was accepted. Zero if unsupported.
    pub time_stamp: Time,
    pub recycle_signal: Event,
    pub udp_session: Udp6SessionData,
    /// Sum of the fragment lengths.
    pub data_length: u32,
    pub fragment_count: u32,

    /// Flexible array of `fragment_count` fragment descriptors.
    pub fragment_table: [Udp6FragmentData; 0],
}

/// Packet to transmit (`EFI_UDP6_TRANSMIT_DATA`).
#[derive(Debug)]
#[repr(C)]
pub struct Udp6TransmitData {
    /// Overrides the configured destination if not null.
    pub udp_session_data: *const Udp6SessionData,
    /// Sum of the fragment lengths.
    pub data_length: u32,
    pub fragment_count: u32,

    /// Flexible array of `fragment_count` fragment descriptors.
    pub fragment_table: [Udp6FragmentData; 0],
}

/// Token for [`Udp6Protocol::transmit`] and [`Udp6Protocol::receive`].
#[derive(Debug)]
#[repr(C)]
pub struct Udp6CompletionToken {
    pub event: Event,
    pub status: Status,
    pub packet: Udp6Packet,
}

/// The `Packet` union of a [`Udp6CompletionToken`].
#[derive(Clone, Copy)]
#[repr(C)]
pub union Udp6Packet {
    /// Filled in by the driver when receiving.
    pub rx_data: *mut Udp6ReceiveData,
    /// Filled in by the consumer when transmitting.
    pub tx_data: *const Udp6TransmitData,
}

impl Debug for Udp6Packet {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("Udp6Packet").finish_non_exhaustive()
    }
}

/// UDPv6 protocol (`EFI_UDP6_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct Udp6Protocol {
    pub get_mode_data: unsafe extern "efiapi" fn(
        this: *const Self,
        udp6_config_data: *mut Udp6ConfigData,
        ip6_mode_data: *mut Ip6ModeData,
        mnp_config_data: *mut ManagedNetworkConfigData,
        snp_mode_data: *mut NetworkMode,
    ) -> Status,
    pub configure: unsafe extern "efiapi" fn(
        this: *mut Self,
        udp_config_data: *const Udp6ConfigData,
    ) -> Status,
    pub groups: unsafe extern "efiapi" fn(
        this: *mut Self,
        join_flag: Boolean,
        multicast_address: *const Ipv6Address,
    ) -> Status,
    pub transmit:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Udp6CompletionToken) -> Status,
    pub receive:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Udp6CompletionToken) -> Status,
    pub cancel:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Udp6CompletionToken) -> Status,
    pub poll: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
}

impl Udp6Protocol {
    pub const GUID: Guid = guid!("4f948815-b4b9-43cb-8a33-90e060b34955");
    pub const SERVICE_BINDING_GUID: Guid = guid!("66ed4721-3c98-4d3e-81e3-d03dd39a7254");
}

// `EFI_IPv6_ADDRESS` is 1-byte aligned, so address fields are not padded.
const _: () = {
    assert!(size_of::<Udp6ConfigData>() == 52);
    assert!(size_of::<Udp6SessionData>() == 36);
};
