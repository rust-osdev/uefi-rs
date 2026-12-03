// SPDX-License-Identifier: MIT OR Apache-2.0

//! Managed Network Protocol (MNP).
//!
//! MNP lets multiple drivers and applications share one network device for
//! raw, asynchronous packet I/O. It is defined in the UEFI Specification,
//! Section 25.1.

use crate::protocol::network::snp::NetworkMode;
use crate::time::Time;
use crate::{Boolean, Event, Guid, IpAddress, MacAddress, Status, guid};
use core::ffi::c_void;
use core::fmt::{self, Debug, Formatter};

#[derive(Debug)]
#[repr(C)]
pub struct ManagedNetworkProtocol {
    pub get_mode_data: unsafe extern "efiapi" fn(
        this: *const Self,
        mnp_config_data: *mut ManagedNetworkConfigData,
        snp_mode_data: *mut NetworkMode,
    ) -> Status,

    /// Sets the operational parameters, or resets the instance if
    /// `mnp_config_data` is null.
    pub configure: unsafe extern "efiapi" fn(
        this: *mut Self,
        mnp_config_data: *const ManagedNetworkConfigData,
    ) -> Status,

    pub mcast_ip_to_mac: unsafe extern "efiapi" fn(
        this: *const Self,
        ipv6_flag: Boolean,
        ip_address: *const IpAddress,
        mac_address: *mut MacAddress,
    ) -> Status,

    /// Joins or leaves a multicast MAC address group. Leaves all groups
    /// if `join_flag` is false and `mac_address` is null.
    pub groups: unsafe extern "efiapi" fn(
        this: *mut Self,
        join_flag: Boolean,
        mac_address: *const MacAddress,
    ) -> Status,

    pub transmit: unsafe extern "efiapi" fn(
        this: *mut Self,
        token: *mut ManagedNetworkCompletionToken,
    ) -> Status,

    pub receive: unsafe extern "efiapi" fn(
        this: *mut Self,
        token: *mut ManagedNetworkCompletionToken,
    ) -> Status,

    /// Aborts a pending transmit or receive request, or all of them if
    /// `token` is null.
    pub cancel: unsafe extern "efiapi" fn(
        this: *mut Self,
        token: *mut ManagedNetworkCompletionToken,
    ) -> Status,

    pub poll: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
}

impl ManagedNetworkProtocol {
    pub const GUID: Guid = guid!("7ab33a91-ace5-4326-b572-e7ee33d39f16");
    pub const SERVICE_BINDING_GUID: Guid = guid!("f36ff770-a7e1-42cf-9ed2-56f0f271f44c");
}

/// Operational parameters of an MNP child instance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ManagedNetworkConfigData {
    /// Timeout in microseconds after which a packet that was not removed
    /// from the receive queue is dropped. Zero means no timeout.
    pub received_queue_timeout_value: u32,
    /// Timeout in microseconds after which a packet that was not removed
    /// from the transmit queue is dropped. Zero means no timeout.
    pub transmit_queue_timeout_value: u32,
    /// Ethernet type II protocol type in host byte order. Valid values are
    /// zero (any protocol type) and 1500 to 65535.
    pub protocol_type_filter: u16,
    pub enable_unicast_receive: Boolean,
    pub enable_multicast_receive: Boolean,
    pub enable_broadcast_receive: Boolean,
    pub enable_promiscuous_receive: Boolean,
    /// Drop queued packets when the configuration changes.
    pub flush_queues_on_reset: Boolean,
    pub enable_receive_timestamps: Boolean,
    pub disable_background_polling: Boolean,
}

/// Token for [`ManagedNetworkProtocol::transmit`] and
/// [`ManagedNetworkProtocol::receive`].
#[derive(Debug)]
#[repr(C)]
pub struct ManagedNetworkCompletionToken {
    /// Signaled after `status` was updated.
    pub event: Event,
    pub status: Status,
    pub packet: ManagedNetworkPacket,
}

#[derive(Clone, Copy)]
#[repr(C)]
pub union ManagedNetworkPacket {
    /// Filled in by the driver for receive operations.
    pub rx_data: *mut ManagedNetworkReceiveData,
    /// Filled in by the caller for transmit operations.
    pub tx_data: *const ManagedNetworkTransmitData,
}

impl Debug for ManagedNetworkPacket {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // This is a union type, so we can't access the internal data.
        f.debug_struct("ManagedNetworkPacket")
            .finish_non_exhaustive()
    }
}

/// A received packet. It is owned by the driver and must not be accessed
/// after `recycle_event` was signaled.
#[derive(Debug)]
#[repr(C)]
pub struct ManagedNetworkReceiveData {
    /// Zero-filled if receive timestamps are disabled or unsupported.
    pub timestamp: Time,
    /// Signal this event to return the packet to the driver.
    pub recycle_event: Event,
    /// Length of the whole packet, including the media header.
    pub packet_length: u32,
    /// Length of the media header.
    pub header_length: u32,
    /// Length of each of the destination and source addresses.
    pub address_length: u32,
    /// Length of the payload after the media header.
    pub data_length: u32,
    pub broadcast_flag: Boolean,
    pub multicast_flag: Boolean,
    pub promiscuous_flag: Boolean,
    /// Protocol type in host byte order, or zero if the media header has
    /// no protocol type field.
    pub protocol_type: u16,
    pub destination_address: *mut c_void,
    pub source_address: *mut c_void,
    pub media_header: *mut c_void,
    pub packet_data: *mut c_void,
}

/// A packet to transmit, possibly split into multiple fragments.
///
/// `data_length + header_length` must equal the sum of all fragment lengths.
#[derive(Debug)]
#[repr(C)]
pub struct ManagedNetworkTransmitData {
    /// If null, the media header is already part of the fragment table.
    pub destination_address: *const MacAddress,
    /// Ignored if `destination_address` is null.
    pub source_address: *const MacAddress,
    /// Ignored if `destination_address` is null.
    pub protocol_type: u16,
    /// Length of the payload, without the media header.
    pub data_length: u32,
    /// Length of the media header in the fragment table. Must be zero if
    /// `destination_address` is not null.
    pub header_length: u16,
    pub fragment_count: u16,
    /// Flexible array member with `fragment_count` entries.
    pub fragment_table: [ManagedNetworkFragmentData; 0],
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct ManagedNetworkFragmentData {
    pub fragment_length: u32,
    pub fragment_buffer: *const c_void,
}

const _: () = {
    assert!(size_of::<ManagedNetworkConfigData>() == 20);
    assert!(align_of::<ManagedNetworkConfigData>() == 4);
};
