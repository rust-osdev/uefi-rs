// SPDX-License-Identifier: MIT OR Apache-2.0

//! REST protocols.
//!
//! See UEFI 2.11 section 29.7.

use crate::protocol::network::http::{HttpConfigData, HttpMessage};
use crate::time::Time;
use crate::{Event, Guid, Status, guid, newtype_enum};
use core::fmt::{self, Debug, Formatter};

/// REST protocol, used to send and receive resources from a RESTful
/// service.
#[derive(Debug)]
#[repr(C)]
pub struct RestProtocol {
    /// Sends a REST request and returns the response. The caller must
    /// free the response's `data.response`, `header`, and `body`.
    pub send_receive: unsafe extern "efiapi" fn(
        this: *mut Self,
        request_message: *const HttpMessage,
        response_message: *mut HttpMessage,
    ) -> Status,

    pub get_service_time: unsafe extern "efiapi" fn(this: *mut Self, time: *mut Time) -> Status,
}

impl RestProtocol {
    pub const GUID: Guid = guid!("0db48a36-4e54-ea9c-9b09-1ea5be3a660b");
}

/// REST EX protocol, used to communicate with a REST service.
///
/// This extends [`RestProtocol`] with service information, configuration,
/// and asynchronous requests.
#[derive(Debug)]
#[repr(C)]
pub struct RestExProtocol {
    /// Same as [`RestProtocol::send_receive`].
    pub send_receive: unsafe extern "efiapi" fn(
        this: *mut Self,
        request_message: *const HttpMessage,
        response_message: *mut HttpMessage,
    ) -> Status,

    /// Same as [`RestProtocol::get_service_time`].
    pub get_service_time: unsafe extern "efiapi" fn(this: *mut Self, time: *mut Time) -> Status,

    /// Returns the service information. The caller must free
    /// `rest_ex_service_info`.
    pub get_service: unsafe extern "efiapi" fn(
        this: *const Self,
        rest_ex_service_info: *mut *mut RestExServiceInfo,
    ) -> Status,

    /// Returns the configuration, whose format depends on
    /// [`RestExServiceInfoV1_0::rest_ex_config_type`]. The caller must free
    /// `rest_ex_config_data`.
    pub get_mode_data:
        unsafe extern "efiapi" fn(this: *const Self, rest_ex_config_data: *mut *mut u8) -> Status,

    /// Configures the instance. Null resets it to the unconfigured state.
    pub configure:
        unsafe extern "efiapi" fn(this: *mut Self, rest_ex_config_data: *const u8) -> Status,

    /// Named `AyncSendReceive` in the spec and EDK2, which is a typo.
    pub async_send_receive: unsafe extern "efiapi" fn(
        this: *mut Self,
        request_message: *const HttpMessage,
        rest_ex_token: *mut RestExToken,
        time_out_in_milli_seconds: *const usize,
    ) -> Status,

    pub event_service: unsafe extern "efiapi" fn(
        this: *mut Self,
        request_message: *const HttpMessage,
        rest_ex_token: *mut RestExToken,
    ) -> Status,
}

impl RestExProtocol {
    pub const GUID: Guid = guid!("55648b91-0e7d-40a3-a9b3-a815d7eadf97");
    pub const SERVICE_BINDING_GUID: Guid = guid!("456bbe01-99d0-45ea-bb5f-16d84bedc559");
}

/// Version of [`RestExServiceInfo`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct RestExServiceInfoVer {
    pub major: u8,
    pub minor: u8,
}

/// Header of every version of [`RestExServiceInfo`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct RestExServiceInfoHeader {
    /// Length of the entire [`RestExServiceInfo`], including this header.
    pub length: u32,
    pub rest_service_info_ver: RestExServiceInfoVer,
}

/// Version 1.0 of [`RestExServiceInfo`].
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct RestExServiceInfoV1_0 {
    pub efi_rest_ex_service_info_header: RestExServiceInfoHeader,
    /// Named `RestServiceType` in EDK2.
    pub rest_ex_service_type: RestExServiceType,
    pub rest_service_access_mode: RestExServiceAccessMode,
    /// Only valid for [`RestExServiceType::VENDOR_SPECIFIC`].
    pub vendor_rest_service_name: Guid,
    /// Only valid for [`RestExServiceType::VENDOR_SPECIFIC`].
    pub vendor_specific_data_length: u32,
    /// Only valid for [`RestExServiceType::VENDOR_SPECIFIC`]. The caller
    /// must free it. Named `VendorSpecifcData` in the spec and EDK2, which
    /// is a typo.
    pub vendor_specific_data: *mut u8,
    pub rest_ex_config_type: RestExConfigType,
    pub rest_ex_config_data_length: u8,
}

/// Information about the REST service of a [`RestExProtocol`] instance.
///
/// Check the version in the header before accessing a versioned variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub union RestExServiceInfo {
    pub efi_rest_ex_service_info_header: RestExServiceInfoHeader,
    pub efi_rest_ex_service_info_v10: RestExServiceInfoV1_0,
}

impl Debug for RestExServiceInfo {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // This is a union type, so we can't access the internal data.
        f.debug_struct("RestExServiceInfo").finish()
    }
}

newtype_enum! {
    pub enum RestExServiceType: i32 => {
        /// Not bound to a particular REST service. Only
        /// [`RestExProtocol::send_receive`] is supported.
        UNSPECIFIC      = 0x01,
        REDFISH         = 0x02,
        ODATA           = 0x03,
        VENDOR_SPECIFIC = 0xff,
        TYPE_MAX        = 0x100,
    }
}

newtype_enum! {
    pub enum RestExServiceAccessMode: i32 => {
        /// The REST service is on the platform, for example on a BMC.
        IN_BAND_ACCESS     = 1,
        /// The REST service is off the platform, for example on the network.
        OUT_OF_BAND_ACCESS = 2,
        ACCESS_MODE_MAX    = 3,
    }
}

newtype_enum! {
    /// Format of the configuration data of a [`RestExProtocol`] instance.
    pub enum RestExConfigType: i32 => {
        /// The configuration data is a [`RestExHttpConfigData`].
        HTTP       = 0,
        /// The configuration data is platform specific.
        UNSPECIFIC = 1,
        MAX        = 2,
    }
}

/// Configuration data for [`RestExConfigType::HTTP`].
#[derive(Debug, Default)]
#[repr(C)]
pub struct RestExHttpConfigData {
    pub http_config_data: HttpConfigData,
    /// Timeout in milliseconds of [`RestExProtocol::send_receive`].
    pub send_receive_timeout: u32,
}

/// Token for asynchronous requests of [`RestExProtocol`].
#[derive(Debug)]
#[repr(C)]
pub struct RestExToken {
    pub event: Event,
    pub status: Status,
    /// Only valid if `status` is [`Status::SUCCESS`]. The caller must free
    /// the message and its `data.response`, `header`, and `body`.
    pub response_message: *mut HttpMessage,
}

const _: () = {
    use core::mem::offset_of;

    assert!(size_of::<RestExServiceInfoHeader>() == 8);
    assert!(offset_of!(RestExServiceInfoV1_0, vendor_rest_service_name) == 16);
    assert!(offset_of!(RestExServiceInfoV1_0, vendor_specific_data_length) == 32);
    assert!(offset_of!(RestExServiceInfoV1_0, vendor_specific_data) == 32 + size_of::<usize>());
    assert!(
        offset_of!(RestExServiceInfoV1_0, rest_ex_config_data_length)
            == 36 + 2 * size_of::<usize>()
    );
    assert!(size_of::<RestExServiceInfoV1_0>() == 40 + 2 * size_of::<usize>());
    assert!(size_of::<RestExServiceInfo>() == size_of::<RestExServiceInfoV1_0>());
};
