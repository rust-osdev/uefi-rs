// SPDX-License-Identifier: MIT OR Apache-2.0

//! IPv6 Configuration Protocol.
//!
//! This protocol sets and gets the configuration of the IPv6 network stack
//! of a communication device. It is defined in the UEFI Specification,
//! Section 28.6.

use crate::protocol::network::ip6::{Ip6AddressInfo, Ip6RouteTable};
use crate::{Boolean, Char16, Event, Guid, Ipv6Address, MacAddress, Status, guid, newtype_enum};
use core::ffi::c_void;

#[derive(Debug)]
#[repr(C)]
pub struct Ip6ConfigProtocol {
    pub set_data: unsafe extern "efiapi" fn(
        this: *mut Self,
        data_type: Ip6ConfigDataType,
        data_size: usize,
        data: *const c_void,
    ) -> Status,

    pub get_data: unsafe extern "efiapi" fn(
        this: *const Self,
        data_type: Ip6ConfigDataType,
        data_size: *mut usize,
        data: *mut c_void,
    ) -> Status,

    pub register_data_notify: unsafe extern "efiapi" fn(
        this: *mut Self,
        data_type: Ip6ConfigDataType,
        event: Event,
    ) -> Status,

    pub unregister_data_notify: unsafe extern "efiapi" fn(
        this: *mut Self,
        data_type: Ip6ConfigDataType,
        event: Event,
    ) -> Status,
}

impl Ip6ConfigProtocol {
    pub const GUID: Guid = guid!("937fe521-95ae-4d1a-8929-48bcd90ad31a");
}

newtype_enum! {
    /// Type of the data passed to [`Ip6ConfigProtocol::set_data`] and
    /// [`Ip6ConfigProtocol::get_data`].
    pub enum Ip6ConfigDataType: i32 => {
        /// Read-only [`Ip6ConfigInterfaceInfo`].
        INTERFACE_INFO = 0,
        /// [`Ip6ConfigInterfaceId`].
        ALT_INTERFACE_ID = 1,
        /// [`Ip6ConfigPolicy`].
        POLICY = 2,
        /// [`Ip6ConfigDupAddrDetectTransmits`].
        DUP_ADDR_DETECT_TRANSMITS = 3,
        /// Array of [`Ip6ConfigManualAddress`].
        ///
        /// The spec describes this data as an array of [`Ipv6Address`] here,
        /// but as [`Ip6ConfigManualAddress`] in the description of that
        /// structure.
        MANUAL_ADDRESS = 4,
        /// Array of [`Ipv6Address`].
        GATEWAY = 5,
        /// Array of [`Ipv6Address`].
        DNS_SERVER = 6,
        MAXIMUM = 7,
    }
}

/// Operational state of the interface.
///
/// [`Ip6ConfigProtocol::get_data`] returns it at the start of the
/// caller-allocated buffer, followed by the arrays that `address_info` and
/// `route_table` point to.
#[derive(Debug)]
#[repr(C)]
pub struct Ip6ConfigInterfaceInfo {
    /// Null-terminated name of the interface.
    pub name: [Char16; 32],
    pub if_type: u8,
    pub hw_address_size: u32,
    pub hw_address: MacAddress,
    pub address_info_count: u32,
    /// Null if `address_info_count` is zero.
    pub address_info: *mut Ip6AddressInfo,
    pub route_count: u32,
    /// Null if `route_count` is zero.
    pub route_table: *mut Ip6RouteTable,
}

/// 64-bit interface ID.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Ip6ConfigInterfaceId {
    pub id: [u8; 8],
}

newtype_enum! {
    pub enum Ip6ConfigPolicy: i32 => {
        /// Addresses, gateways, and DNS servers must be set manually.
        MANUAL = 0,
        /// Addresses, gateways, and DNS servers are configured
        /// automatically.
        AUTOMATIC = 1,
    }
}

/// Number of consecutive Neighbor Solicitation messages sent during
/// Duplicate Address Detection. Zero disables it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Ip6ConfigDupAddrDetectTransmits {
    pub dup_addr_detect_transmits: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Ip6ConfigManualAddress {
    pub address: Ipv6Address,
    pub is_anycast: Boolean,
    pub prefix_length: u8,
}

const _: () = {
    assert!(size_of::<Ip6ConfigInterfaceId>() == 8);
    assert!(size_of::<Ip6ConfigManualAddress>() == 18);
    assert!(align_of::<Ip6ConfigManualAddress>() == 1);
};
