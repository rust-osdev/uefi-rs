// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::{
    Boolean, Char8, Char16, Event, Guid, Ipv4Address, Ipv6Address, Status, guid, newtype_enum,
};
use core::ffi::c_void;
use core::fmt::{self, Debug, Formatter};
use core::ptr;

#[derive(Debug, Default)]
#[repr(C)]
pub struct HttpConfigData {
    pub http_version: HttpVersion,
    pub time_out_millisec: u32,
    pub local_addr_is_ipv6: Boolean,
    pub access_point: HttpAccessPoint,
}

newtype_enum! {
    #[derive(Default)]
    pub enum HttpVersion: i32 => {
        HTTP_VERSION_10 = 0,
        HTTP_VERSION_11 = 1,
        HTTP_VERSION_UNSUPPORTED = 2,
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct HttpV4AccessPoint {
    pub use_default_addr: Boolean,
    pub local_address: Ipv4Address,
    pub local_subnet: Ipv4Address,
    pub local_port: u16,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct HttpV6AccessPoint {
    pub local_address: Ipv6Address,
    pub local_port: u16,
}

#[repr(C)]
pub union HttpAccessPoint {
    pub ipv4_node: *mut HttpV4AccessPoint,
    pub ipv6_node: *mut HttpV6AccessPoint,
}

impl Debug for HttpAccessPoint {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // This is a union type, so we can't access the internal data.
        f.debug_struct("HttpAccessPoint").finish()
    }
}

impl Default for HttpAccessPoint {
    fn default() -> Self {
        Self {
            ipv4_node: ptr::null_mut(),
        }
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct HttpToken {
    pub event: Event,
    pub status: Status,
    pub message: *mut HttpMessage,
}

impl Default for HttpToken {
    fn default() -> Self {
        Self {
            event: ptr::null_mut(),
            status: Status::SUCCESS,
            message: ptr::null_mut(),
        }
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct HttpMessage {
    pub data: HttpRequestOrResponse,
    pub header_count: usize,
    pub header: *mut HttpHeader,
    pub body_length: usize,
    pub body: *mut c_void,
}

impl Default for HttpMessage {
    fn default() -> Self {
        Self {
            data: HttpRequestOrResponse::default(),
            header_count: 0,
            header: ptr::null_mut(),
            body_length: 0,
            body: ptr::null_mut(),
        }
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct HttpRequestData {
    pub method: HttpMethod,
    pub url: *const Char16,
}

impl Default for HttpRequestData {
    fn default() -> Self {
        Self {
            method: HttpMethod::default(),
            url: ptr::null(),
        }
    }
}

/// Request data for [`HttpMethod::CONNECT`].
///
/// If the method is `CONNECT`, the HTTP driver casts the
/// [`HttpRequestOrResponse::request`] pointer to this type.
#[derive(Debug)]
#[repr(C)]
pub struct HttpConnectRequestData {
    pub base: HttpRequestData,
    pub proxy_url: *const Char16,
}

impl Default for HttpConnectRequestData {
    fn default() -> Self {
        Self {
            base: HttpRequestData::default(),
            proxy_url: ptr::null(),
        }
    }
}

newtype_enum! {
    #[derive(Default)]
    pub enum HttpMethod: i32 => {
        GET     = 0,
        POST    = 1,
        PATCH   = 2,
        OPTIONS = 3,
        CONNECT = 4,
        HEAD    = 5,
        PUT     = 6,
        DELETE  = 7,
        TRACE   = 8,
        MAX     = 9,
    }
}

#[derive(Debug, Default)]
#[repr(C)]
pub struct HttpResponseData {
    pub status_code: HttpStatusCode,
}

#[repr(C)]
pub union HttpRequestOrResponse {
    pub request: *const HttpRequestData,
    pub response: *mut HttpResponseData,
}

impl Debug for HttpRequestOrResponse {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // This is a union type, so we can't access the internal data.
        f.debug_struct("RequestOrResponse").finish()
    }
}

impl Default for HttpRequestOrResponse {
    fn default() -> Self {
        Self {
            request: ptr::null(),
        }
    }
}

#[derive(Clone, Debug)]
#[repr(C)]
pub struct HttpHeader {
    pub field_name: *const Char8,
    pub field_value: *const Char8,
}

impl Default for HttpHeader {
    fn default() -> Self {
        Self {
            field_name: ptr::null(),
            field_value: ptr::null(),
        }
    }
}

newtype_enum! {
    #[derive(Default)]
    pub enum HttpStatusCode: i32 => {
        STATUS_UNSUPPORTED = 0,
        STATUS_100_CONTINUE = 1,
        STATUS_101_SWITCHING_PROTOCOLS = 2,
        STATUS_200_OK = 3,
        STATUS_201_CREATED = 4,
        STATUS_202_ACCEPTED = 5,
        STATUS_203_NON_AUTHORITATIVE_INFORMATION = 6,
        STATUS_204_NO_CONTENT = 7,
        STATUS_205_RESET_CONTENT = 8,
        STATUS_206_PARTIAL_CONTENT = 9,
        STATUS_300_MULTIPLE_CHOICES = 10,
        STATUS_301_MOVED_PERMANENTLY = 11,
        STATUS_302_FOUND = 12,
        STATUS_303_SEE_OTHER = 13,
        STATUS_304_NOT_MODIFIED = 14,
        STATUS_305_USE_PROXY = 15,
        STATUS_307_TEMPORARY_REDIRECT = 16,
        STATUS_400_BAD_REQUEST = 17,
        STATUS_401_UNAUTHORIZED = 18,
        STATUS_402_PAYMENT_REQUIRED = 19,
        STATUS_403_FORBIDDEN = 20,
        STATUS_404_NOT_FOUND = 21,
        STATUS_405_METHOD_NOT_ALLOWED = 22,
        STATUS_406_NOT_ACCEPTABLE = 23,
        STATUS_407_PROXY_AUTHENTICATION_REQUIRED = 24,
        STATUS_408_REQUEST_TIME_OUT = 25,
        STATUS_409_CONFLICT = 26,
        STATUS_410_GONE = 27,
        STATUS_411_LENGTH_REQUIRED = 28,
        STATUS_412_PRECONDITION_FAILED = 29,
        STATUS_413_REQUEST_ENTITY_TOO_LARGE = 30,
        STATUS_414_REQUEST_URI_TOO_LARGE = 31,
        STATUS_415_UNSUPPORTED_MEDIA_TYPE = 32,
        STATUS_416_REQUESTED_RANGE_NOT_SATISFIED = 33,
        STATUS_417_EXPECTATION_FAILED = 34,
        STATUS_500_INTERNAL_SERVER_ERROR = 35,
        STATUS_501_NOT_IMPLEMENTED = 36,
        STATUS_502_BAD_GATEWAY = 37,
        STATUS_503_SERVICE_UNAVAILABLE = 38,
        STATUS_504_GATEWAY_TIME_OUT = 39,
        STATUS_505_VERSION_NOT_SUPPORTED = 40,
        STATUS_308_PERMANENT_REDIRECT = 41,
        STATUS_429_TOO_MANY_REQUESTS = 42,
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct HttpProtocol {
    pub get_mode_data:
        unsafe extern "efiapi" fn(this: *const Self, config_data: *mut HttpConfigData) -> Status,
    pub configure:
        unsafe extern "efiapi" fn(this: *mut Self, config_data: *const HttpConfigData) -> Status,
    pub request: unsafe extern "efiapi" fn(this: *mut Self, token: *mut HttpToken) -> Status,
    pub cancel: unsafe extern "efiapi" fn(this: *mut Self, token: *mut HttpToken) -> Status,
    pub response: unsafe extern "efiapi" fn(this: *mut Self, token: *mut HttpToken) -> Status,
    pub poll: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
}

impl HttpProtocol {
    pub const GUID: Guid = guid!("7a59b29b-910b-4171-8242-a85a0df25b5b");
    pub const SERVICE_BINDING_GUID: Guid = guid!("bdc8e6af-d9bc-4379-a72a-e0c4e75dae1c");
}

/// HTTP utilities protocol, used to build and parse HTTP headers.
///
/// See UEFI 2.11 section 29.6.10.
#[derive(Debug)]
#[repr(C)]
pub struct HttpUtilitiesProtocol {
    /// Builds a new HTTP header from a seed message by deleting and
    /// appending header fields. The caller must free `new_message`.
    pub build: unsafe extern "efiapi" fn(
        this: *const Self,
        seed_message_size: usize,
        seed_message: *const c_void,
        delete_count: usize,
        delete_list: *const *const Char8,
        append_count: usize,
        append_list: *const *const HttpHeader,
        new_message_size: *mut usize,
        new_message: *mut *mut c_void,
    ) -> Status,

    /// Parses a raw HTTP header into key/value pairs. The caller must
    /// free the `field_name` and `field_value` strings of each element of
    /// `header_fields`, and then the `header_fields` array itself.
    ///
    /// The spec declares `this` as `EFI_HTTP_PROTOCOL`, which is a typo.
    pub parse: unsafe extern "efiapi" fn(
        this: *const Self,
        http_message: *const Char8,
        http_message_size: usize,
        header_fields: *mut *mut HttpHeader,
        field_count: *mut usize,
    ) -> Status,
}

impl HttpUtilitiesProtocol {
    pub const GUID: Guid = guid!("3e35c163-4074-45dd-431e-23989dd86b32");
}

/// HTTP boot callback protocol, invoked when the HTTP boot driver is about
/// to transmit or has received a packet.
///
/// It must be installed on the same handle as the load file protocol of
/// the HTTP boot. See UEFI 2.11 section 24.7.12.
#[derive(Debug)]
#[repr(C)]
pub struct HttpBootCallbackProtocol {
    /// Returning an error status aborts the HTTP boot.
    pub callback: unsafe extern "efiapi" fn(
        this: *mut Self,
        data_type: HttpBootCallbackDataType,
        received: Boolean,
        data_length: u32,
        data: *const c_void,
    ) -> Status,
}

impl HttpBootCallbackProtocol {
    pub const GUID: Guid = guid!("ba23b311-343d-11e6-9185-5820b1d65299");
}

newtype_enum! {
    /// Event and data type of [`HttpBootCallbackProtocol::callback`].
    pub enum HttpBootCallbackDataType: i32 => {
        /// Data is a DHCPv4 packet.
        DHCP4            = 0,
        /// Data is a DHCPv6 packet.
        DHCP6            = 1,
        /// Data is an [`HttpMessage`] with a request to be transmitted.
        HTTP_REQUEST     = 2,
        /// Data is an [`HttpMessage`] with a received response.
        HTTP_RESPONSE    = 3,
        /// Data is a part of the received entity body.
        HTTP_ENTITY_BODY = 4,
        /// Data is the authentication information for the HTTP server.
        HTTP_AUTH_INFO   = 5,
        TYPE_MAX         = 6,
    }
}
