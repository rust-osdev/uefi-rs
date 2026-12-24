// SPDX-License-Identifier: MIT OR Apache-2.0

//! DNSv4 Protocol.
//!
//! See UEFI 2.11 section 29.4.

use crate::{Boolean, Char8, Char16, Event, Guid, Ipv4Address, Status, guid};
use core::fmt::{self, Debug, Formatter};

/// DNSv4 Protocol (`EFI_DNS4_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct Dns4Protocol {
    /// Get the current mode data.
    pub get_mode_data:
        unsafe extern "efiapi" fn(this: *const Self, dns_mode_data: *mut Dns4ModeData) -> Status,

    /// Configure the instance. Null `dns_config_data` resets it.
    pub configure: unsafe extern "efiapi" fn(
        this: *mut Self,
        dns_config_data: *const Dns4ConfigData,
    ) -> Status,

    /// Resolve a host name to IPv4 addresses (type A query).
    pub host_name_to_ip: unsafe extern "efiapi" fn(
        this: *mut Self,
        host_name: *const Char16,
        token: *mut Dns4CompletionToken,
    ) -> Status,

    /// Resolve an IPv4 address to a host name (type PTR query).
    pub ip_to_host_name: unsafe extern "efiapi" fn(
        this: *mut Self,
        ip_address: Ipv4Address,
        token: *mut Dns4CompletionToken,
    ) -> Status,

    /// Look up the resource records of a name, type, and class.
    pub general_look_up: unsafe extern "efiapi" fn(
        this: *mut Self,
        q_name: *const Char8,
        q_type: u16,
        q_class: u16,
        token: *mut Dns4CompletionToken,
    ) -> Status,

    /// Add, delete, or update a DNS cache entry.
    pub update_dns_cache: unsafe extern "efiapi" fn(
        this: *mut Self,
        delete_flag: Boolean,
        r#override: Boolean,
        dns_cache_entry: Dns4CacheEntry,
    ) -> Status,

    /// Process pending incoming and outgoing packets.
    pub poll: unsafe extern "efiapi" fn(this: *mut Self) -> Status,

    /// Abort a pending operation, or all of them if `token` is null.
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
    /// Number of entries in `dns_server_list`. Zero uses servers from DHCP.
    pub dns_server_list_count: usize,
    /// DNS servers by preference, or null. The caller frees the list that
    /// [`Dns4Protocol::get_mode_data`] returns.
    pub dns_server_list: *mut Ipv4Address,
    /// Use defaults instead of `station_ip` and `subnet_mask`.
    pub use_default_setting: Boolean,
    /// Enable the DNS cache.
    pub enable_dns_cache: Boolean,
    /// IANA protocol number of TCP or UDP.
    pub protocol: u8,
    /// Station address.
    pub station_ip: Ipv4Address,
    /// Subnet mask.
    pub subnet_mask: Ipv4Address,
    /// Local port, or zero to pick one automatically.
    pub local_port: u16,
    /// Number of retries.
    pub retry_count: u32,
    /// Retry interval in seconds. Values below two count as two.
    pub retry_interval: u32,
}

/// DNS cache entry (`EFI_DNS4_CACHE_ENTRY`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns4CacheEntry {
    /// Host name.
    pub host_name: *mut Char16,
    /// IP address of the host.
    pub ip_address: *mut Ipv4Address,
    /// Lifetime in seconds, or zero for a permanent entry.
    pub timeout: u32,
}

/// Mode data of a DNSv4 instance (`EFI_DNS4_MODE_DATA`).
///
/// The caller frees `dns_server_list` and `dns_cache_list`, but not the
/// memory that the cache entries point to.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns4ModeData {
    /// Configuration data.
    pub dns_config_data: Dns4ConfigData,
    /// Number of entries in `dns_server_list`.
    pub dns_server_count: u32,
    /// DNS servers of all DNSv4 instances.
    pub dns_server_list: *mut Ipv4Address,
    /// Number of entries in `dns_cache_list`.
    pub dns_cache_count: u32,
    /// Entries of the shared DNS cache.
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
    /// Primary host name. The caller frees it.
    pub host_name: *mut Char16,
}

/// DNS resource record (`DNS_RESOURCE_RECORD`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct DnsResourceRecord {
    /// Owner name.
    pub q_name: *mut Char8,
    /// Record type.
    pub q_type: u16,
    /// Record class.
    pub q_class: u16,
    /// Cache lifetime in seconds. Zero means not cacheable.
    pub ttl: u32,
    /// Length of `r_data` in bytes.
    pub data_length: u16,
    /// Resource data, formatted according to `q_type` and `q_class`.
    pub r_data: *mut Char8,
}

/// Result of [`Dns4Protocol::general_look_up`] (`DNS_GENERAL_LOOKUP_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct DnsGeneralLookupData {
    /// Number of entries in `rr_list`.
    pub rr_count: usize,
    /// Matching resource records. The caller frees them.
    pub rr_list: *mut DnsResourceRecord,
}

/// Completion token of an asynchronous DNSv4 operation
/// (`EFI_DNS4_COMPLETION_TOKEN`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns4CompletionToken {
    /// `EVT_NOTIFY_SIGNAL` event, signaled after `status` is set.
    pub event: Event,
    /// Result of the operation.
    pub status: Status,
    /// Number of retries, or zero for the configured value.
    pub retry_count: u32,
    /// Retry interval in seconds, or zero for the configured value.
    pub retry_interval: u32,
    /// Response data.
    pub rsp_data: Dns4RspData,
}

/// Response data of a [`Dns4CompletionToken`].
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
