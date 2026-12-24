// SPDX-License-Identifier: MIT OR Apache-2.0

//! DNSv6 Protocol.
//!
//! See UEFI 2.11 section 29.5.

use crate::{Boolean, Char8, Char16, Event, Guid, Ipv6Address, Status, guid};
use core::fmt::{self, Debug, Formatter};

/// DNSv6 Protocol (`EFI_DNS6_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct Dns6Protocol {
    /// Get the current mode data.
    pub get_mode_data:
        unsafe extern "efiapi" fn(this: *const Self, dns_mode_data: *mut Dns6ModeData) -> Status,

    /// Configure the instance. Null `dns_config_data` resets it.
    pub configure: unsafe extern "efiapi" fn(
        this: *mut Self,
        dns_config_data: *const Dns6ConfigData,
    ) -> Status,

    /// Resolve a host name to IPv6 addresses (type AAAA query).
    pub host_name_to_ip: unsafe extern "efiapi" fn(
        this: *mut Self,
        host_name: *const Char16,
        token: *mut Dns6CompletionToken,
    ) -> Status,

    /// Resolve an IPv6 address to a host name (type PTR query).
    pub ip_to_host_name: unsafe extern "efiapi" fn(
        this: *mut Self,
        ip_address: Ipv6Address,
        token: *mut Dns6CompletionToken,
    ) -> Status,

    /// Look up the resource records of a name, type, and class.
    pub general_look_up: unsafe extern "efiapi" fn(
        this: *mut Self,
        q_name: *const Char8,
        q_type: u16,
        q_class: u16,
        token: *mut Dns6CompletionToken,
    ) -> Status,

    /// Add, delete, or update a DNS cache entry.
    pub update_dns_cache: unsafe extern "efiapi" fn(
        this: *mut Self,
        delete_flag: Boolean,
        r#override: Boolean,
        dns_cache_entry: Dns6CacheEntry,
    ) -> Status,

    /// Process pending incoming and outgoing packets.
    pub poll: unsafe extern "efiapi" fn(this: *mut Self) -> Status,

    /// Abort a pending operation, or all of them if `token` is null.
    pub cancel:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut Dns6CompletionToken) -> Status,
}

impl Dns6Protocol {
    pub const GUID: Guid = guid!("ca37bc1f-a327-4ae9-828a-8c40d8506a17");
    pub const SERVICE_BINDING_GUID: Guid = guid!("7f1647c8-b76e-44b2-a565-f70ff19cd19e");
}

/// Configuration data of a DNSv6 instance (`EFI_DNS6_CONFIG_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns6ConfigData {
    /// Enable the DNS cache.
    pub enable_dns_cache: Boolean,
    /// IANA protocol number of TCP or UDP.
    pub protocol: u8,
    /// Local address, or zero to let the IPv6 driver choose one.
    pub station_ip: Ipv6Address,
    /// Local port, or zero to pick one automatically.
    pub local_port: u16,
    /// Number of entries in `dns_server_list`. Zero uses servers from DHCP.
    pub dns_server_count: u32,
    /// DNS servers by preference, or null. The caller frees the list that
    /// [`Dns6Protocol::get_mode_data`] returns.
    pub dns_server_list: *mut Ipv6Address,
    /// Number of retries.
    pub retry_count: u32,
    /// Retry interval in seconds. Values below two count as two.
    pub retry_interval: u32,
}

/// DNS cache entry (`EFI_DNS6_CACHE_ENTRY`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns6CacheEntry {
    /// Host name.
    pub host_name: *mut Char16,
    /// IP address of the host.
    pub ip_address: *mut Ipv6Address,
    /// Lifetime in seconds, or zero for a permanent entry.
    pub timeout: u32,
}

/// Mode data of a DNSv6 instance (`EFI_DNS6_MODE_DATA`).
///
/// The caller frees `dns_server_list` and `dns_cache_list`, but not the
/// memory that the cache entries point to.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns6ModeData {
    /// Configuration data.
    pub dns_config_data: Dns6ConfigData,
    /// Number of entries in `dns_server_list`.
    pub dns_server_count: u32,
    /// DNS servers of all DNSv6 instances.
    pub dns_server_list: *mut Ipv6Address,
    /// Number of entries in `dns_cache_list`.
    pub dns_cache_count: u32,
    /// Entries of the shared DNS cache.
    pub dns_cache_list: *mut Dns6CacheEntry,
}

/// Result of [`Dns6Protocol::host_name_to_ip`] (`DNS6_HOST_TO_ADDR_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns6HostToAddrData {
    /// Number of entries in `ip_list`.
    pub ip_count: u32,
    /// Returned IP addresses.
    pub ip_list: *mut Ipv6Address,
}

/// Result of [`Dns6Protocol::ip_to_host_name`] (`DNS6_ADDR_TO_HOST_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns6AddrToHostData {
    /// Primary host name. The caller frees it.
    pub host_name: *mut Char16,
}

/// DNS resource record (`DNS6_RESOURCE_RECORD`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns6ResourceRecord {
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

/// Result of [`Dns6Protocol::general_look_up`] (`DNS6_GENERAL_LOOKUP_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns6GeneralLookupData {
    /// Number of entries in `rr_list`.
    pub rr_count: usize,
    /// Matching resource records. The caller frees them.
    pub rr_list: *mut Dns6ResourceRecord,
}

/// Completion token of an asynchronous DNSv6 operation
/// (`EFI_DNS6_COMPLETION_TOKEN`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns6CompletionToken {
    /// `EVT_NOTIFY_SIGNAL` event, signaled after `status` is set.
    pub event: Event,
    /// Result of the operation.
    pub status: Status,
    /// Number of retries.
    pub retry_count: u32,
    /// Retry interval in seconds.
    pub retry_interval: u32,
    /// Response data.
    pub rsp_data: Dns6RspData,
}

/// Response data of a [`Dns6CompletionToken`].
#[derive(Clone, Copy)]
#[repr(C)]
pub union Dns6RspData {
    /// Result of [`Dns6Protocol::host_name_to_ip`].
    pub h2a_data: *mut Dns6HostToAddrData,
    /// Result of [`Dns6Protocol::ip_to_host_name`].
    pub a2h_data: *mut Dns6AddrToHostData,
    /// Result of [`Dns6Protocol::general_look_up`].
    pub g_lookup_data: *mut Dns6GeneralLookupData,
}

impl Debug for Dns6RspData {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // This is a union type, so we can't access the internal data.
        f.debug_struct("Dns6RspData").finish()
    }
}

const _: () = {
    let ptr = size_of::<usize>();
    // Event, Status, two u32, and a pointer union, without padding.
    assert!(size_of::<Dns6CompletionToken>() == 3 * ptr + 8);
};
