// SPDX-License-Identifier: MIT OR Apache-2.0

//! UDPv4 protocol. See UEFI 2.11 section 30.1.

use crate::protocol::network::ip4::Ip4ModeData;
use crate::protocol::network::managed_network::ManagedNetworkConfigData;
use crate::protocol::network::snp::NetworkMode;
use crate::time::Time;
use crate::{Boolean, Event, Guid, Ipv4Address, Status, guid};
use core::ffi::c_void;
use core::fmt::{self, Debug, Formatter};

/// Configuration of a [`Udp4Protocol`] instance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Udp4ConfigData {
    pub accept_broadcast: Boolean,
    pub accept_promiscuous: Boolean,
    pub accept_any_port: Boolean,
    pub allow_duplicate_port: Boolean,
    pub type_of_service: u8,
    pub time_to_live: u8,
    pub do_not_fragment: Boolean,
    /// Receive timeout in microseconds. Zero means no timeout.
    pub receive_timeout: u32,
    /// Transmit timeout in microseconds. Zero means no timeout.
    pub transmit_timeout: u32,
    pub use_default_address: Boolean,
    pub station_address: Ipv4Address,
    pub subnet_mask: Ipv4Address,
    pub station_port: u16,
    pub remote_address: Ipv4Address,
    pub remote_port: u16,
}

/// Addresses and ports of a packet (`EFI_UDP4_SESSION_DATA`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Udp4SessionData {
    pub source_address: Ipv4Address,
    /// Source port in host byte order.
    pub source_port: u16,
    pub destination_address: Ipv4Address,
    /// Destination port in host byte order.
    pub destination_port: u16,
}

/// One buffer of a fragmented packet (`EFI_UDP4_FRAGMENT_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Udp4FragmentData {
    pub fragment_length: u32,
    pub fragment_buffer: *mut c_void,
}

/// Received packet, which the consumer releases by signaling `recycle_signal`.
#[derive(Debug)]
#[repr(C)]
pub struct Udp4ReceiveData {
    /// Time when the packet was accepted. Zero if unsupported.
    pub time_stamp: Time,
    pub recycle_signal: Event,
    pub udp_session: Udp4SessionData,
    /// Sum of the fragment lengths.
    pub data_length: u32,
    pub fragment_count: u32,

    /// Flexible array of `fragment_count` fragment descriptors.
    pub fragment_table: [Udp4FragmentData; 0],
}

/// Packet to transmit (`EFI_UDP4_TRANSMIT_DATA`).
#[derive(Debug)]
#[repr(C)]
pub struct Udp4TransmitData {
    /// Overrides the configured addresses and ports if not null.
    pub udp_session_data: *const Udp4SessionData,
    /// Overrides the next hop from the routing table if not null.
    pub gateway_address: *const Ipv4Address,
    /// Sum of the fragment lengths.
    pub data_length: u32,
    pub fragment_count: u32,

    /// Flexible array of `fragment_count` fragment descriptors.
    pub fragment_table: [Udp4FragmentData; 0],
}

/// Token for [`Udp4Protocol::transmit`] and [`Udp4Protocol::receive`].
#[derive(Debug)]
#[repr(C)]
pub struct Udp4CompletionToken {
    pub event: Event,
    pub status: Status,
    pub packet: Udp4Packet,
}

/// The `Packet` union of a [`Udp4CompletionToken`].
#[derive(Clone, Copy)]
#[repr(C)]
pub union Udp4Packet {
    /// Filled in by the driver when receiving.
    pub rx_data: *mut Udp4ReceiveData,
    /// Filled in by the consumer when transmitting.
    pub tx_data: *const Udp4TransmitData,
}

impl Debug for Udp4Packet {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("Udp4Packet").finish_non_exhaustive()
    }
}

/// UDPv4 protocol (`EFI_UDP4_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct Udp4Protocol {
    pub get_mode_data: unsafe extern "efiapi" fn(
        this: *const Self,
        udp4_config_data: *mut Udp4ConfigData,
        ip4_mode_data: *mut Ip4ModeData,
        mnp_config_data: *mut ManagedNetworkConfigData,
        snp_mode_data: *mut NetworkMode,
    ) -> Status,
    pub configure: unsafe extern "efiapi" fn(
        this: *mut Self,
        udp_config_data: *const Udp4ConfigData,
    ) -> Status,
    pub groups: unsafe extern "efiapi" fn(
        this: *mut Self,
        join_flag: Boolean,
        multicast_address: *const Ipv4Address,
    ) -> Status,
    pub routes: unsafe extern "efiapi" fn(
        this: *mut Self,
        delete_route: Boolean,
        subnet_address: *const Ipv4Address,
        subnet_mask: *const Ipv4Address,
        gateway_address: *const Ipv4Address,
    ) -> Status,
    pub transmit:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Udp4CompletionToken) -> Status,
    pub receive:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Udp4CompletionToken) -> Status,
    pub cancel:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Udp4CompletionToken) -> Status,
    pub poll: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
}

impl Udp4Protocol {
    pub const GUID: Guid = guid!("3ad9df29-4501-478d-b1f8-7f7fe70e50f3");
    pub const SERVICE_BINDING_GUID: Guid = guid!("83f01464-99bd-45e5-b383-af6305d8e9e6");
}

// `EFI_IPv4_ADDRESS` is 1-byte aligned, so address fields are not padded.
const _: () = {
    assert!(size_of::<Udp4ConfigData>() == 36);
    assert!(size_of::<Udp4SessionData>() == 12);
};
