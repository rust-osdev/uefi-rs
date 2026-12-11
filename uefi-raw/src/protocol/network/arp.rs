// SPDX-License-Identifier: MIT OR Apache-2.0

//! Address Resolution Protocol (UEFI 2.11 section 29.1).

use crate::{Boolean, Event, Guid, Status, guid};
use core::ffi::c_void;

#[derive(Debug)]
#[repr(C)]
pub struct ArpProtocol {
    /// Assigns a station address to this instance, or resets the instance
    /// if `config_data` is null.
    pub configure:
        unsafe extern "efiapi" fn(this: *mut Self, config_data: *const ArpConfigData) -> Status,

    /// `timeout_value` is in 100 ns units. Zero makes the entry permanent.
    pub add: unsafe extern "efiapi" fn(
        this: *mut Self,
        deny_flag: Boolean,
        target_sw_address: *const c_void,
        target_hw_address: *const c_void,
        timeout_value: u32,
        overwrite: Boolean,
    ) -> Status,

    /// The driver allocates `entries`, which the caller must free. Each
    /// entry is `entry_length` bytes long and starts with an
    /// [`ArpFindData`].
    pub find: unsafe extern "efiapi" fn(
        this: *mut Self,
        by_sw_address: Boolean,
        address_buffer: *const c_void,
        entry_length: *mut u32,
        entry_count: *mut u32,
        entries: *mut *mut ArpFindData,
        refresh: Boolean,
    ) -> Status,

    /// Deletes matching ARP cache entries, or all of them if
    /// `address_buffer` is null.
    pub delete: unsafe extern "efiapi" fn(
        this: *mut Self,
        by_sw_address: Boolean,
        address_buffer: *const c_void,
    ) -> Status,

    pub flush: unsafe extern "efiapi" fn(this: *mut Self) -> Status,

    /// Resolves `target_sw_address` into `target_hw_address`. If
    /// `target_sw_address` is null, returns the broadcast address.
    pub request: unsafe extern "efiapi" fn(
        this: *mut Self,
        target_sw_address: *const c_void,
        resolved_event: Event,
        target_hw_address: *mut c_void,
    ) -> Status,

    /// Cancels a pending request, or all of them if both
    /// `target_sw_address` and `resolved_event` are null.
    pub cancel: unsafe extern "efiapi" fn(
        this: *mut Self,
        target_sw_address: *const c_void,
        resolved_event: Event,
    ) -> Status,
}

impl ArpProtocol {
    pub const GUID: Guid = guid!("f4b427bb-ba21-4f16-bc4e-43e416ab619c");
    pub const SERVICE_BINDING_GUID: Guid = guid!("f44c00ee-1f2c-4a00-aa09-1c9f3e0800a3");
}

#[derive(Debug)]
#[repr(C)]
pub struct ArpConfigData {
    /// Protocol type number in host byte order, e.g. `0x0800` for IPv4.
    pub sw_address_type: u16,
    /// Length of `station_address` in bytes.
    pub sw_address_length: u8,
    /// Protocol address of this station in network byte order.
    pub station_address: *const c_void,
    /// Timeout of dynamic entries in 100 ns units, or zero for a default.
    pub entry_time_out: u32,
    /// Number of retries, or zero for a default.
    pub retry_count: u32,
    /// Reply timeout in 100 ns units, or zero for a default.
    pub retry_time_out: u32,
}

/// Header of an ARP cache entry, followed by the protocol and hardware
/// addresses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ArpFindData {
    /// Length of this entry in bytes.
    pub size: u32,
    pub deny_flag: Boolean,
    /// True if this entry does not time out.
    pub static_flag: Boolean,
    pub hw_address_type: u16,
    pub sw_address_type: u16,
    pub hw_address_length: u8,
    pub sw_address_length: u8,
}

const _: () = assert!(size_of::<ArpFindData>() == 12);
