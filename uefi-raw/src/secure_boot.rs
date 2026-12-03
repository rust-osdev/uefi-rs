// SPDX-License-Identifier: MIT OR Apache-2.0

//! Secure boot and driver signing types.
//!
//! See UEFI 2.11 chapter 32 and section 8.2.

use crate::protocol::hash::{HashAlgorithm, Sha256Hash, Sha384Hash, Sha512Hash};
use crate::time::Time;
use crate::{Guid, guid, newtype_enum};
use bitflags::bitflags;
use core::mem::offset_of;

newtype_enum! {
    /// Certificate type of a [`WinCertificate`] (`WIN_CERT_TYPE_*`).
    pub enum WinCertificateType: u16 => {
        /// Authenticode signature.
        PKCS_SIGNED_DATA = 0x0002,

        /// [`WinCertificateEfiPkcs115`].
        EFI_PKCS115 = 0x0ef0,

        /// [`WinCertificateUefiGuid`].
        EFI_GUID = 0x0ef1,
    }
}

/// Certificate header from the PE/COFF specification (`WIN_CERTIFICATE`).
///
/// The certificate data follows this header.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct WinCertificate {
    /// Length in bytes of the whole certificate, including this header.
    pub length: u32,

    /// Structure revision, currently `0x0200`.
    pub revision: u16,

    /// Format of the certificate data.
    pub certificate_type: WinCertificateType,
}

/// Certificate with an RSASSA-PKCS1-v1_5 signature
/// (`WIN_CERTIFICATE_EFI_PKCS1_15`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct WinCertificateEfiPkcs115 {
    /// Header with [`WinCertificateType::EFI_PKCS115`].
    pub hdr: WinCertificate,

    /// Hash algorithm of the signature.
    pub hash_algorithm: HashAlgorithm,

    /// Start of the signature, which fills the rest of `hdr.length`.
    pub signature: [u8; 0],
}

newtype_enum! {
    /// Format of the data of a [`WinCertificateUefiGuid`]
    /// (`EFI_CERT_TYPE_*_GUID`).
    pub enum WinCertificateUefiGuidCertType: Guid => {
        /// [`CertBlockRsa2048Sha256`].
        RSA2048_SHA256 = guid!("a7717414-c616-4977-9420-844712a735bf"),

        /// DER-encoded `SignedData` from RFC 2315 (PKCS #7).
        PKCS7 = guid!("4aafd29d-68df-49ee-8aa9-347d375665a7"),
    }
}

/// Certificate with a GUID-specific signature (`WIN_CERTIFICATE_UEFI_GUID`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct WinCertificateUefiGuid {
    /// Header with [`WinCertificateType::EFI_GUID`].
    pub hdr: WinCertificate,

    /// Format of `cert_data`.
    pub cert_type: WinCertificateUefiGuidCertType,

    /// Start of the certificate data, which fills the rest of `hdr.length`.
    pub cert_data: [u8; 0],
}

/// RSA-2048 public key and SHA-256 based signature
/// (`EFI_CERT_BLOCK_RSA_2048_SHA256`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct CertBlockRsa2048Sha256 {
    /// Hash algorithm.
    pub hash_type: HashAlgorithm,

    /// RSA modulus. The public exponent is `0x10001`.
    pub public_key: [u8; 256],

    /// PKCS #1 version 1.5 signature.
    pub signature: [u8; 256],
}

/// Time-based authentication descriptor (`EFI_VARIABLE_AUTHENTICATION_2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct VariableAuthentication2 {
    /// Time in GMT, with `pad1`, `nanosecond`, `time_zone`, `daylight`, and
    /// `pad2` set to zero.
    pub time_stamp: Time,

    /// Signature of type [`WinCertificateUefiGuidCertType::PKCS7`].
    pub auth_info: WinCertificateUefiGuid,
}

newtype_enum! {
    /// Type of the structure that follows a [`VariableAuthentication3`]
    /// (`EFI_VARIABLE_AUTHENTICATION_3_*_TYPE`).
    pub enum VariableAuthentication3Type: u8 => {
        /// A [`Time`] follows.
        TIMESTAMP = 1,

        /// A [`VariableAuthentication3Nonce`] follows.
        NONCE = 2,
    }
}

bitflags! {
    /// Flags of a [`VariableAuthentication3`].
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct VariableAuthentication3Flags: u32 {
        /// The new certificate and the signature follow as two
        /// [`WinCertificateUefiGuid`]s.
        const UPDATE_CERT = 0x0000_0001;
    }
}

/// Extensible authentication descriptor (`EFI_VARIABLE_AUTHENTICATION_3`).
///
/// It is followed by the structure that `type` indicates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct VariableAuthentication3 {
    /// Structure version, currently 1.
    pub version: u8,

    /// Type of the structure that follows.
    pub r#type: VariableAuthentication3Type,

    /// Size in bytes of all authentication data, including this descriptor.
    pub metadata_size: u32,

    /// Flags.
    pub flags: VariableAuthentication3Flags,
}

newtype_enum! {
    /// Type of a [`VariableAuthentication3CertId`]
    /// (`EFI_VARIABLE_AUTHENTICATION_3_CERT_ID_*`).
    pub enum VariableAuthentication3CertIdType: u8 => {
        /// SHA-256 digest of the X.509 `tbsCertificate`.
        SHA256 = 1,
    }
}

/// Identifier of the certificate of a variable
/// (`EFI_VARIABLE_AUTHENTICATION_3_CERT_ID`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct VariableAuthentication3CertId {
    /// Type of `id`.
    pub r#type: VariableAuthentication3CertIdType,

    /// Size of `id` in bytes.
    pub id_size: u32,

    /// Start of the identifier.
    pub id: [u8; 0],
}

/// Nonce-based authentication descriptor
/// (`EFI_VARIABLE_AUTHENTICATION_3_NONCE`).
///
/// In `set_variable`, a [`WinCertificateUefiGuid`] follows the nonce.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct VariableAuthentication3Nonce {
    /// Size of `nonce` in bytes.
    pub nonce_size: u32,

    /// Start of the nonce.
    pub nonce: [u8; 0],
}

newtype_enum! {
    /// Type of the signatures in a [`SignatureList`] (`EFI_CERT_*_GUID`).
    ///
    /// Unless noted otherwise, `signature_header_size` is zero and
    /// `signature_size` is 16 bytes for the owner GUID plus the size below.
    pub enum SignatureType: Guid => {
        /// SHA-256 hash (32 bytes).
        SHA256 = guid!("c1c41626-504c-4092-aca9-41f936934328"),

        /// RSA-2048 modulus (256 bytes, big-endian).
        RSA2048 = guid!("3c5766e8-269c-4e34-aa14-ed776e85b3b6"),

        /// SHA-256 hash signed with RSA-2048 (256 bytes).
        RSA2048_SHA256 = guid!("e2b36190-879b-4a3d-ad8d-f2e7bba32784"),

        /// SHA-1 hash (20 bytes).
        SHA1 = guid!("826ca512-cf10-4ac9-b187-be01496631bd"),

        /// SHA-1 hash signed with RSA-2048 (256 bytes).
        RSA2048_SHA1 = guid!("67f8444f-8743-48f1-a328-1eaab8736080"),

        /// DER-encoded X.509 certificate (variable size).
        X509 = guid!("a5c059a1-94e4-4aa7-87b5-ab155c2bf072"),

        /// SHA-224 hash (28 bytes).
        SHA224 = guid!("0b6e5233-a65c-44c9-9407-d9ab83bfc8bd"),

        /// SHA-384 hash (48 bytes).
        SHA384 = guid!("ff3e5307-9fd0-48c9-85f1-8ad56c701e01"),

        /// SHA-512 hash (64 bytes).
        SHA512 = guid!("093e0fae-a6c4-4f50-9f1b-d41e2b89c19a"),

        /// [`CertX509Sha256`] (48 bytes).
        X509_SHA256 = guid!("3bd2a492-96c0-4079-b420-fcf98ef103ed"),

        /// [`CertX509Sha384`] (64 bytes).
        X509_SHA384 = guid!("7076876e-80c2-4ee6-aad2-28b349a6865b"),

        /// [`CertX509Sha512`] (80 bytes).
        X509_SHA512 = guid!("446dbf63-2502-4cda-bcfa-2465d2b0fe9d"),

        /// SM3 hash (32 bytes).
        SM3 = guid!("57347f87-7a9b-403a-b93c-dc4afb7a0ebc"),

        /// [`CertX509Sm3`] (48 bytes).
        X509_SM3 = guid!("60d807e5-10b4-49a9-9331-e40437888d37"),

        /// Marker for variables that only an external management agent may
        /// change (1 byte, zero).
        EXTERNAL_MANAGEMENT = guid!("452e8ced-dfff-4b8c-ae01-5118862e682c"),
    }
}

/// Signature in a [`SignatureList`] (`EFI_SIGNATURE_DATA`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C, packed)]
pub struct SignatureData {
    /// Agent that added the signature.
    pub signature_owner: Guid,

    /// Start of the signature data.
    pub signature_data: [u8; 0],
}

/// Header of a list of signatures of one type (`EFI_SIGNATURE_LIST`).
///
/// It is followed by a header of `signature_header_size` bytes and
/// [`SignatureData`] entries of `signature_size` bytes each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C, packed)]
pub struct SignatureList {
    /// Type of the signatures.
    pub signature_type: SignatureType,

    /// Size in bytes of the whole list, including this header.
    pub signature_list_size: u32,

    /// Size of the signature header in bytes.
    pub signature_header_size: u32,

    /// Size of each signature in bytes.
    pub signature_size: u32,
}

/// SM3 digest (`EFI_SM3_HASH`).
pub type Sm3Hash = [u8; 32];

/// SHA-256 hash of a revoked X.509 certificate (`EFI_CERT_X509_SHA256`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C, packed)]
pub struct CertX509Sha256 {
    /// Hash of the `tbsCertificate`.
    pub to_be_signed_hash: Sha256Hash,

    /// Revocation time, or zero if always revoked.
    pub time_of_revocation: Time,
}

/// SHA-384 hash of a revoked X.509 certificate (`EFI_CERT_X509_SHA384`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C, packed)]
pub struct CertX509Sha384 {
    /// Hash of the `tbsCertificate`.
    pub to_be_signed_hash: Sha384Hash,

    /// Revocation time, or zero if always revoked.
    pub time_of_revocation: Time,
}

/// SHA-512 hash of a revoked X.509 certificate (`EFI_CERT_X509_SHA512`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C, packed)]
pub struct CertX509Sha512 {
    /// Hash of the `tbsCertificate`.
    pub to_be_signed_hash: Sha512Hash,

    /// Revocation time, or zero if always revoked.
    pub time_of_revocation: Time,
}

/// SM3 hash of a revoked X.509 certificate (`EFI_CERT_X509_SM3`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C, packed)]
pub struct CertX509Sm3 {
    /// Hash of the `tbsCertificate`.
    pub to_be_signed_hash: Sm3Hash,

    /// Revocation time, or zero if always revoked.
    pub time_of_revocation: Time,
}

/// Action that the firmware took for an image (`EFI_IMAGE_EXECUTION_ACTION`).
///
/// The bits of [`Self::AUTHENTICATION`] hold one of the `AUTH_*` values or
/// [`Self::POLICY_FAILED`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct ImageExecutionAction(pub u32);

impl ImageExecutionAction {
    /// Mask of the authentication result.
    pub const AUTHENTICATION: Self = Self(0x0000_0007);

    /// No certificates in the image.
    pub const AUTH_UNTESTED: Self = Self(0x0000_0000);

    /// Signature invalid or forbidden.
    pub const AUTH_SIG_FAILED: Self = Self(0x0000_0001);

    /// Signature or digest authorized.
    pub const AUTH_SIG_PASSED: Self = Self(0x0000_0002);

    /// Signature and digest not authorized.
    pub const AUTH_SIG_NOT_FOUND: Self = Self(0x0000_0003);

    /// Digest forbidden.
    pub const AUTH_SIG_FOUND: Self = Self(0x0000_0004);

    /// Rejected by the security policy.
    pub const POLICY_FAILED: Self = Self(0x0000_0005);

    /// The image was initialized.
    pub const INITIALIZED: Self = Self(0x0000_0008);
}

/// Header of an entry of the [`ImageExecutionInfoTable`]
/// (`EFI_IMAGE_EXECUTION_INFO`).
///
/// It is followed by the null-terminated image name, the device path, and a
/// [`SignatureList`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct ImageExecutionInfo {
    /// Action that the firmware took for the image.
    pub action: ImageExecutionAction,

    /// Size in bytes of the whole entry.
    pub info_size: u32,
}

/// Header of the image execution information table
/// (`EFI_IMAGE_EXECUTION_INFO_TABLE`).
///
/// It is followed by `number_of_images` [`ImageExecutionInfo`] entries of
/// variable size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct ImageExecutionInfoTable {
    /// Number of entries.
    pub number_of_images: usize,
}

const _: () = {
    assert!(size_of::<WinCertificate>() == 8);
    // The C definitions end with `[ANYSIZE_ARRAY]` or `[1]`, so only the
    // offsets of the variable-length data are part of the ABI.
    assert!(offset_of!(WinCertificateEfiPkcs115, signature) == 24);
    assert!(offset_of!(WinCertificateUefiGuid, cert_data) == 24);
    assert!(size_of::<CertBlockRsa2048Sha256>() == 528);

    assert!(offset_of!(VariableAuthentication2, auth_info) == 16);
    // UEFI 2.11 defines the `EFI_VARIABLE_AUTHENTICATION_3*` structures
    // without `#pragma pack`, so they have natural alignment.
    assert!(offset_of!(VariableAuthentication3, metadata_size) == 4);
    assert!(offset_of!(VariableAuthentication3, flags) == 8);
    assert!(size_of::<VariableAuthentication3>() == 12);
    assert!(offset_of!(VariableAuthentication3CertId, id_size) == 4);
    assert!(offset_of!(VariableAuthentication3CertId, id) == 8);
    assert!(offset_of!(VariableAuthentication3Nonce, nonce) == 4);

    assert!(size_of::<SignatureData>() == 16);
    assert!(size_of::<SignatureList>() == 28);
    assert!(size_of::<CertX509Sha256>() == 48);
    assert!(size_of::<CertX509Sha384>() == 64);
    assert!(size_of::<CertX509Sha512>() == 80);
    assert!(size_of::<CertX509Sm3>() == 48);

    assert!(size_of::<ImageExecutionInfo>() == 8);
};
