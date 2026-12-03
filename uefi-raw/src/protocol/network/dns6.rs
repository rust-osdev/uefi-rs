// SPDX-License-Identifier: MIT OR Apache-2.0

//! DNSv6 Protocol.
//!
//! The DNSv6 Protocol resolves host names to IPv6 addresses and back, and
//! provides a pass-through interface to retrieve arbitrary resource records
//! from DNS servers. It is defined in the UEFI Specification, Section 29.5.
//!
//! All network addresses are stored in network byte order. All other
//! parameters are in host byte order.

use crate::{Boolean, Char8, Char16, Event, Guid, Ipv6Address, Status, guid};
use core::fmt::{self, Debug, Formatter};

/// DNSv6 Protocol (`EFI_DNS6_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct Dns6Protocol {
    /// Retrieve the current mode data of this DNS instance.
    pub get_mode_data:
        unsafe extern "efiapi" fn(this: *const Self, dns_mode_data: *mut Dns6ModeData) -> Status,

    /// Configure this DNS instance. If `dns_config_data` is null, the
    /// instance is reset.
    pub configure: unsafe extern "efiapi" fn(
        this: *mut Self,
        dns_config_data: *const Dns6ConfigData,
    ) -> Status,

    /// Translate a host name to one or more IPv6 addresses with a type AAAA
    /// query.
    pub host_name_to_ip: unsafe extern "efiapi" fn(
        this: *mut Self,
        host_name: *const Char16,
        token: *mut Dns6CompletionToken,
    ) -> Status,

    /// Translate an IPv6 address to a host name with a type PTR query
    /// (reverse lookup). Support for this function is optional.
    pub ip_to_host_name: unsafe extern "efiapi" fn(
        this: *mut Self,
        ip_address: Ipv6Address,
        token: *mut Dns6CompletionToken,
    ) -> Status,

    /// Retrieve all resource records that match the given name, type, and
    /// class. Support for this function is optional.
    pub general_look_up: unsafe extern "efiapi" fn(
        this: *mut Self,
        q_name: *const Char8,
        q_type: u16,
        q_class: u16,
        token: *mut Dns6CompletionToken,
    ) -> Status,

    /// Add, delete, or modify an entry of the DNS cache.
    pub update_dns_cache: unsafe extern "efiapi" fn(
        this: *mut Self,
        delete_flag: Boolean,
        r#override: Boolean,
        dns_cache_entry: Dns6CacheEntry,
    ) -> Status,

    /// Poll for incoming data packets and process outgoing data packets.
    pub poll: unsafe extern "efiapi" fn(this: *mut Self) -> Status,

    /// Abort a pending asynchronous DNS operation. If `token` is null, all
    /// pending tokens are aborted.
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
    /// Enable the DNS cache for this instance.
    pub enable_dns_cache: Boolean,
    /// IANA protocol number. Only TCP and UDP are allowed.
    pub protocol: u8,
    /// Local IP address. Zero lets the IPv6 driver choose a source address.
    pub station_ip: Ipv6Address,
    /// Local port number. Zero selects a port automatically.
    pub local_port: u16,
    /// Number of entries in `dns_server_list`. If zero, the DNS servers
    /// are retrieved from DHCP.
    pub dns_server_count: u32,
    /// List of DNS servers in order of preference, or null. Returned by
    /// [`Dns6Protocol::get_mode_data`] in a buffer that the caller must
    /// free.
    pub dns_server_list: *mut Ipv6Address,
    /// Number of retries if no response arrives within `retry_interval`.
    pub retry_count: u32,
    /// Retry interval in seconds. Values below two seconds are treated as
    /// two seconds.
    pub retry_interval: u32,
}

/// An entry of the DNS cache (`EFI_DNS6_CACHE_ENTRY`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns6CacheEntry {
    /// Host name.
    pub host_name: *mut Char16,
    /// IP address of the host.
    pub ip_address: *mut Ipv6Address,
    /// Lifetime of the entry in seconds. Zero means permanent.
    pub timeout: u32,
}

/// Mode data of a DNSv6 instance (`EFI_DNS6_MODE_DATA`).
///
/// The caller must free `dns_server_list` and `dns_cache_list`. The cache
/// list is a shallow copy: the `host_name` and `ip_address` pointers of its
/// entries point into driver memory, so the caller must not free them.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns6ModeData {
    /// Configuration data of this instance.
    pub dns_config_data: Dns6ConfigData,
    /// Number of entries in `dns_server_list`.
    pub dns_server_count: u32,
    /// DNS servers configured by any DNSv6 instance.
    pub dns_server_list: *mut Ipv6Address,
    /// Number of entries in `dns_cache_list`.
    pub dns_cache_count: u32,
    /// Entries of the DNS cache, which all DNS instances share.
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
    /// Primary name of the host. The caller must free it.
    pub host_name: *mut Char16,
}

/// A DNS resource record (`DNS6_RESOURCE_RECORD`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns6ResourceRecord {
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

/// Result of [`Dns6Protocol::general_look_up`] (`DNS6_GENERAL_LOOKUP_DATA`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns6GeneralLookupData {
    /// Number of entries in `rr_list`.
    pub rr_count: usize,
    /// Matching resource records. The caller must free them.
    pub rr_list: *mut Dns6ResourceRecord,
}

/// Completion token of an asynchronous DNSv6 operation
/// (`EFI_DNS6_COMPLETION_TOKEN`).
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Dns6CompletionToken {
    /// Signaled after the driver updates `status`. Must be of type
    /// `EVT_NOTIFY_SIGNAL`.
    pub event: Event,
    /// Result of the operation.
    pub status: Status,
    /// Number of retries.
    pub retry_count: u32,
    /// Retry interval in seconds.
    pub retry_interval: u32,
    /// Response data, filled in by the driver.
    pub rsp_data: Dns6RspData,
}

/// Response data of a [`Dns6CompletionToken`]. Which field is valid depends
/// on the function that the token was passed to.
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
