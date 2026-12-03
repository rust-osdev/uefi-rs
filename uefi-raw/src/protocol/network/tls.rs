// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::{Char8, Guid, Status, guid, newtype_enum};
use bitflags::bitflags;
use core::ffi::c_void;

/// TLS protocol, used to create, destroy, and manage a TLS session.
///
/// See UEFI 2.11 section 28.9.2.
#[derive(Debug)]
#[repr(C)]
pub struct TlsProtocol {
    pub set_session_data: unsafe extern "efiapi" fn(
        this: *mut Self,
        data_type: TlsSessionDataType,
        data: *const c_void,
        data_size: usize,
    ) -> Status,

    pub get_session_data: unsafe extern "efiapi" fn(
        this: *const Self,
        data_type: TlsSessionDataType,
        data: *mut c_void,
        data_size: *mut usize,
    ) -> Status,

    pub build_response_packet: unsafe extern "efiapi" fn(
        this: *mut Self,
        request_buffer: *const u8,
        request_size: usize,
        buffer: *mut u8,
        buffer_size: *mut usize,
    ) -> Status,

    /// The driver may reallocate the fragment table and change the
    /// number of fragments, so both pointers are written.
    pub process_packet: unsafe extern "efiapi" fn(
        this: *mut Self,
        fragment_table: *mut *mut TlsFragmentData,
        // "IN" in the spec, but EDK2 updates it when it reallocates
        // the fragment table.
        fragment_count: *mut u32,
        crypt_mode: TlsCryptMode,
    ) -> Status,
}

impl TlsProtocol {
    pub const GUID: Guid = guid!("00ca959f-6cfa-4db1-95bc-e46c47514390");
    pub const SERVICE_BINDING_GUID: Guid = guid!("952cb795-ff36-48cf-a249-4df486d6ab8d");
}

newtype_enum! {
    /// Type of the data passed to [`TlsProtocol::set_session_data`] and
    /// [`TlsProtocol::get_session_data`].
    pub enum TlsSessionDataType: i32 => {
        /// Data is a [`TlsVersion`].
        VERSION             = 0,
        /// Data is a [`TlsConnectionEnd`].
        CONNECTION_END      = 1,
        /// Data is a list of [`TlsCipher`].
        CIPHER_LIST         = 2,
        /// Data is a [`TlsCompression`].
        COMPRESSION_METHOD  = 3,
        /// Data is a list of [`TlsExtension`].
        EXTENSION_DATA      = 4,
        /// Data is a [`TlsVerify`].
        VERIFY_METHOD       = 5,
        /// Data is a [`TlsSessionId`].
        SESSION_ID          = 6,
        /// Data is a [`TlsSessionState`].
        SESSION_STATE       = 7,
        /// Data is a [`TlsRandom`].
        CLIENT_RANDOM       = 8,
        /// Data is a [`TlsRandom`].
        SERVER_RANDOM       = 9,
        /// Data is a [`TlsMasterSecret`].
        KEY_MATERIAL        = 10,
        /// Data is a [`TlsVerifyHost`].
        VERIFY_HOST         = 11,
        MAXIMUM             = 12,
    }
}

/// TLS protocol version.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct TlsVersion {
    pub major: u8,
    pub minor: u8,
}

newtype_enum! {
    /// Whether the TLS session acts as client or server.
    pub enum TlsConnectionEnd: i32 => {
        CLIENT = 0,
        SERVER = 1,
    }
}

/// TLS cipher suite, as defined in the IANA TLS Cipher Suite Registry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct TlsCipher {
    pub data1: u8,
    pub data2: u8,
}

/// TLS compression method, as defined in RFC 3749.
pub type TlsCompression = u8;

/// TLS extension, as defined in RFC 5246, section 7.4.1.4.
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct TlsExtension {
    pub extension_type: u16,
    pub length: u16,
    pub data: [u8; 0],
}

bitflags! {
    /// TLS peer verification method.
    ///
    /// An empty set (`EFI_TLS_VERIFY_NONE`) disables verification.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[repr(transparent)]
    pub struct TlsVerify: u32 {
        const PEER = 0x1;
        /// Only meaningful in server mode: fail if the client sends no
        /// certificate. Must be combined with [`Self::PEER`].
        const FAIL_IF_NO_PEER_CERT = 0x2;
        /// Only verify the client once and do not request a certificate
        /// during renegotiation. Must be combined with [`Self::PEER`].
        const CLIENT_ONCE = 0x4;
    }
}

/// Host name to verify the peer certificate against.
///
/// EDK2 declares this struct packed, which the spec does not mention.
/// The EDK2 TLS driver rejects any other size, so the EDK2 layout is
/// used here.
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct TlsVerifyHost {
    pub flags: TlsVerifyHostFlag,
    pub host_name: *const Char8,
}

bitflags! {
    /// Host name validation flags of [`TlsVerifyHost`].
    ///
    /// An empty set (`EFI_TLS_VERIFY_FLAG_NONE`) means default
    /// validation, with wildcards only matching the left-most label.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[repr(transparent)]
    pub struct TlsVerifyHostFlag: u32 {
        const ALWAYS_CHECK_SUBJECT = 0x01;
        const NO_WILDCARDS = 0x02;
        const NO_PARTIAL_WILDCARDS = 0x04;
        const MULTI_LABEL_WILDCARDS = 0x08;
        const SINGLE_LABEL_SUBDOMAINS = 0x10;
        const NEVER_CHECK_SUBJECT = 0x20;
    }
}

/// Client or server random, as defined in RFC 5246, section 7.4.1.2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C, packed)]
pub struct TlsRandom {
    pub gmt_unix_time: u32,
    pub random_bytes: [u8; 28],
}

/// TLS master secret, as defined in RFC 5246, section 8.1.
///
/// The spec declares `Data` as `UINT8 *Data[48]`, an array of pointers,
/// which is a typo. EDK2 uses `UINT8 Data[48]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct TlsMasterSecret {
    pub data: [u8; 48],
}

/// TLS session ID, as defined in RFC 5246, section 7.4.1.2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C, packed)]
pub struct TlsSessionId {
    pub length: u16,
    pub data: [u8; Self::MAX_LENGTH],
}

impl TlsSessionId {
    /// `MAX_TLS_SESSION_ID_LENGTH`
    pub const MAX_LENGTH: usize = 32;
}

newtype_enum! {
    /// State of a TLS session.
    pub enum TlsSessionState: i32 => {
        NOT_STARTED       = 0,
        HAND_SHAKING      = 1,
        DATA_TRANSFERRING = 2,
        CLOSING           = 3,
        ERROR             = 4,
        MAXIMUM           = 5,
    }
}

/// Fragment of a TLS packet passed to [`TlsProtocol::process_packet`].
#[derive(Debug)]
#[repr(C)]
pub struct TlsFragmentData {
    pub fragment_length: u32,
    pub fragment_buffer: *mut c_void,
}

newtype_enum! {
    /// Operation of [`TlsProtocol::process_packet`].
    pub enum TlsCryptMode: i32 => {
        ENCRYPT = 0,
        DECRYPT = 1,
    }
}

newtype_enum! {
    pub enum TlsConfigDataType: i32 => {
        HOST_PUBLIC_CERT     = 0,
        HOST_PRIVATE_KEY     = 1,
        CA_CERTIFICATE       = 2,
        CERT_REVOCATION_LIST = 3,
        MAXIMUM              = 4,
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct TlsConfigurationProtocol {
    pub set_data: unsafe extern "efiapi" fn(
        this: *mut Self,
        typ: TlsConfigDataType,
        data: *const c_void,
        size: usize,
    ) -> Status,

    pub get_data: unsafe extern "efiapi" fn(
        this: *const Self,
        typ: TlsConfigDataType,
        data: *mut c_void,
        size: *mut usize,
    ) -> Status,
}

impl TlsConfigurationProtocol {
    pub const GUID: Guid = guid!("1682fe44-bd7a-4407-b7c7-dca37ca3922d");
}

// Compile-time ABI checks.
//
// EDK2 declares these structs inside `#pragma pack(1)`. `TlsExtension`
// lacks the one-byte `Data[1]` placeholder of the EDK2 definition, as
// described in the API guidelines.
const _: () = {
    assert!(size_of::<TlsExtension>() == 4);
    assert!(align_of::<TlsExtension>() == 1);
    assert!(size_of::<TlsVerifyHost>() == 4 + size_of::<usize>());
    assert!(align_of::<TlsVerifyHost>() == 1);
    assert!(size_of::<TlsRandom>() == 32);
    assert!(align_of::<TlsRandom>() == 1);
    assert!(size_of::<TlsMasterSecret>() == 48);
    assert!(size_of::<TlsSessionId>() == 34);
    assert!(align_of::<TlsSessionId>() == 1);
};
