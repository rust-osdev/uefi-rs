// SPDX-License-Identifier: MIT OR Apache-2.0

//! DNSv4 Protocol.
//!
//! The DNSv4 Protocol resolves host names to IPv4 addresses and back, and
//! provides a pass-through interface to retrieve arbitrary resource records
//! from DNS servers. It is defined in the UEFI Specification, Section 29.4.
//!
//! All network addresses are stored in network byte order. All other
//! parameters are in host byte order.

use crate::{Boolean, Char8, Char16, Event, Guid, Ipv4Address, Status, guid};
use core::fmt::{self, Debug, Formatter};

/// DNSv4 Protocol (`EFI_DNS4_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct Dns4Protocol {
    /// Retrieve the current mode data of this DNS instance.
    pub get_mode_data:
        unsafe extern "efiapi" fn(this: *const Self, dns_mode_data: *mut Dns4ModeData) -> Status,

    /// Configure this DNS instance. If `dns_config_data` is null, the
    /// instance is reset to the unconfigured state.
    pub configure: unsafe extern "efiapi" fn(
        this: *mut Self,
        dns_config_data: *const Dns4ConfigData,
    ) -> Status,

    /// Translate a host name to one or more IPv4 addresses with a type A
    /// query.
    pub host_name_to_ip: unsafe extern "efiapi" fn(
        this: *mut Self,
        host_name: *const Char16,
        token: *mut Dns4CompletionToken,
    ) -> Status,

    /// Translate an IPv4 address to a host name with a type PTR query
    /// (reverse lookup). Support for this function is optional.
    pub ip_to_host_name: unsafe extern "efiapi" fn(
        this: *mut Self,
        ip_address: Ipv4Address,
        token: *mut Dns4CompletionToken,
    ) -> Status,

    /// Retrieve all resource records that match the given name, type, and
    /// class. Support for this function is optional.
    pub general_look_up: unsafe extern "efiapi" fn(
        this: *mut Self,
        q_name: *const Char8,
        q_type: u16,
        q_class: u16,
        token: *mut Dns4CompletionToken,
    ) -> Status,

    /// Add, delete, or modify an entry of the DNS cache.
    pub update_dns_cache: unsafe extern "efiapi" fn(
        this: *mut Self,
        delete_flag: Boolean,
        r#override: Boolean,
        dns_cache_entry: Dns4CacheEntry,
    ) -> Status,

    /// Poll for incoming data packets and process outgoing data packets.
    pub poll: unsafe extern "efiapi" fn(this: *mut Self) -> Status,

    /// Abort a pending asynchronous DNS operation. If `token` is null, all
    /// pending tokens are aborted.
    pub cancel:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Dns4CompletionToken) -> Status,
}

impl Dns4Protocol {
    pub const GUID: Guid = guid!("ae3d28cc-e05b-4fa1-a011-7eb55a3f1401");
    pub const SERVICE_BINDING_GUID: Guid = guid!("b625b186-e063-44f7-8905-6a74dc6f52b4");
}

/// Configuration data of a DNSv4 instance (`EFI_DNS4_CONFIG_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns4ConfigData {
    /// Number of entries in `dns_server_list`. If zero, the DNS servers
    /// are retrieved from DHCP.
    pub dns_server_list_count: usize,
    /// List of DNS servers in order of preference, or null. Returned by
    /// [`Dns4Protocol::get_mode_data`] in a buffer that the caller must
    /// free.
    pub dns_server_list: *mut Ipv4Address,
    /// Use the default IP address, subnet mask, and routing table.
    pub use_default_setting: Boolean,
    /// Enable the DNS cache for this instance.
    pub enable_dns_cache: Boolean,
    /// IANA protocol number. Only TCP and UDP are allowed.
    pub protocol: u8,
    /// Station address if `use_default_setting` is false.
    pub station_ip: Ipv4Address,
    /// Subnet mask if `use_default_setting` is false.
    pub subnet_mask: Ipv4Address,
    /// Local port number. Zero selects a port automatically.
    pub local_port: u16,
    /// Number of retries if no response arrives within `retry_interval`.
    pub retry_count: u32,
    /// Retry interval in seconds. Values below two seconds are treated as
    /// two seconds.
    pub retry_interval: u32,
}

/// An entry of the DNS cache (`EFI_DNS4_CACHE_ENTRY`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns4CacheEntry {
    /// Host name.
    pub host_name: *mut Char16,
    /// IP address of the host.
    pub ip_address: *mut Ipv4Address,
    /// Lifetime of the entry in seconds. Zero means permanent.
    pub timeout: u32,
}

/// Mode data of a DNSv4 instance (`EFI_DNS4_MODE_DATA`).
///
/// The caller must free `dns_server_list` and `dns_cache_list`. The cache
/// list is a shallow copy: the `host_name` and `ip_address` pointers of its
/// entries point into driver memory, so the caller must not free them.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns4ModeData {
    /// Configuration data of this instance.
    pub dns_config_data: Dns4ConfigData,
    /// Number of entries in `dns_server_list`.
    pub dns_server_count: u32,
    /// DNS servers configured by any DNSv4 instance.
    pub dns_server_list: *mut Ipv4Address,
    /// Number of entries in `dns_cache_list`.
    pub dns_cache_count: u32,
    /// Entries of the DNS cache, which all DNS instances share.
    pub dns_cache_list: *mut Dns4CacheEntry,
}

/// Result of [`Dns4Protocol::host_name_to_ip`] (`DNS_HOST_TO_ADDR_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct DnsHostToAddrData {
    /// Number of entries in `ip_list`.
    pub ip_count: u32,
    /// Returned IP addresses.
    pub ip_list: *mut Ipv4Address,
}

/// Result of [`Dns4Protocol::ip_to_host_name`] (`DNS_ADDR_TO_HOST_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct DnsAddrToHostData {
    /// Primary name of the host. The caller must free it.
    pub host_name: *mut Char16,
}

/// A DNS resource record (`DNS_RESOURCE_RECORD`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct DnsResourceRecord {
    /// Owner name.
    pub q_name: *mut Char8,
    /// Type code of this record.
    pub q_type: u16,
    /// Class code of this record.
    pub q_class: u16,
    /// Time in seconds that the record may be cached. Zero means that it
    /// must not be cached.
    pub ttl: u32,
    /// Length of `r_data` in bytes.
    pub data_length: u16,
    /// Resource data. Its format depends on `q_type` and `q_class`.
    pub r_data: *mut Char8,
}

/// Result of [`Dns4Protocol::general_look_up`] (`DNS_GENERAL_LOOKUP_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct DnsGeneralLookupData {
    /// Number of entries in `rr_list`.
    pub rr_count: usize,
    /// Matching resource records. The caller must free them.
    pub rr_list: *mut DnsResourceRecord,
}

/// Completion token of an asynchronous DNSv4 operation
/// (`EFI_DNS4_COMPLETION_TOKEN`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns4CompletionToken {
    /// Signaled after the driver updates `status`. Must be of type
    /// `EVT_NOTIFY_SIGNAL`.
    pub event: Event,
    /// Result of the operation.
    pub status: Status,
    /// Number of retries. Zero uses the configured value.
    pub retry_count: u32,
    /// Retry interval in seconds. Zero uses the configured value.
    pub retry_interval: u32,
    /// Response data, filled in by the driver.
    pub rsp_data: Dns4RspData,
}

/// Response data of a [`Dns4CompletionToken`]. Which field is valid depends
/// on the function that the token was passed to.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Dns4RspData {
    /// Result of [`Dns4Protocol::host_name_to_ip`].
    pub h2a_data: *mut DnsHostToAddrData,
    /// Result of [`Dns4Protocol::ip_to_host_name`].
    pub a2h_data: *mut DnsAddrToHostData,
    /// Result of [`Dns4Protocol::general_look_up`].
    pub g_lookup_data: *mut DnsGeneralLookupData,
}

impl Debug for Dns4RspData {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // This is a union type, so we can't access the internal data.
        f.debug_struct("Dns4RspData").finish()
    }
}

const _: () = {
    let ptr = size_of::<usize>();
    // Event, Status, two u32, and a pointer union, without padding.
    assert!(size_of::<Dns4CompletionToken>() == 3 * ptr + 8);
};
