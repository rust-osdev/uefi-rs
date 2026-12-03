// SPDX-License-Identifier: MIT OR Apache-2.0

//! Secure boot and driver signing types.
//!
//! See UEFI 2.11 chapter 32 "Secure Boot and Driver Signing", and section
//! 8.2 "Variable Services" for the authenticated variable descriptors.

use crate::protocol::hash::{HashAlgorithm, Sha256Hash, Sha384Hash, Sha512Hash};
use crate::time::Time;
use crate::{Guid, guid, newtype_enum};
use bitflags::bitflags;
use core::mem::offset_of;

newtype_enum! {
    /// Certificate type of a [`WinCertificate`] (`WIN_CERT_TYPE_*`).
    ///
    /// The range `0x0ef0..=0x0eff` is reserved by the UEFI specification.
    pub enum WinCertificateType: u16 => {
        /// The certificate is formatted as described in the Authenticode
        /// specification.
        PKCS_SIGNED_DATA = 0x0002,

        /// The certificate is a [`WinCertificateEfiPkcs115`].
        EFI_PKCS115 = 0x0ef0,

        /// The certificate is a [`WinCertificateUefiGuid`].
        EFI_GUID = 0x0ef1,
    }
}

/// Certificate header from the PE/COFF specification (`WIN_CERTIFICATE`).
///
/// The certificate data follows this header.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct WinCertificate {
    /// Length of the entire certificate in bytes, including this header
    /// (`dwLength`).
    pub length: u32,

    /// Revision of the structure (`wRevision`). The current revision is
    /// `0x0200`.
    pub revision: u16,

    /// Format of the certificate data (`wCertificateType`).
    pub certificate_type: WinCertificateType,
}

/// Certificate with an RSASSA-PKCS1-v1_5 signature
/// (`WIN_CERTIFICATE_EFI_PKCS1_15`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct WinCertificateEfiPkcs115 {
    /// Header with [`WinCertificateType::EFI_PKCS115`].
    pub hdr: WinCertificate,

    /// Hash algorithm used to create the signature.
    pub hash_algorithm: HashAlgorithm,

    /// The signature. Its size is `hdr.length` minus the size of the other
    /// fields, which equals the key size (256 bytes for a 2048-bit key).
    pub signature: [u8; 0],
}

newtype_enum! {
    /// Format of the data of a [`WinCertificateUefiGuid`]
    /// (`EFI_CERT_TYPE_*_GUID`).
    pub enum WinCertificateUefiGuidCertType: Guid => {
        /// The data is a [`CertBlockRsa2048Sha256`].
        RSA2048_SHA256 = guid!("a7717414-c616-4977-9420-844712a735bf"),

        /// The data is a DER-encoded PKCS #7 version 1.5 `SignedData` value
        /// (RFC 2315).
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

    /// Certificate data. Its size is `hdr.length` minus the offset of this
    /// field.
    pub cert_data: [u8; 0],
}

/// RSA-2048 signature of a SHA-256 hash (`EFI_CERT_BLOCK_RSA_2048_SHA256`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct CertBlockRsa2048Sha256 {
    /// Hash algorithm.
    pub hash_type: HashAlgorithm,

    /// RSA public key. The public exponent is `0x10001`.
    pub public_key: [u8; 256],

    /// PKCS #1 version 1.5 signature.
    pub signature: [u8; 256],
}

/// Time-based authentication descriptor (`EFI_VARIABLE_AUTHENTICATION_2`).
///
/// The data of a variable with
/// `VariableAttributes::TIME_BASED_AUTHENTICATED_WRITE_ACCESS` passed to
/// `set_variable` begins with this descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct VariableAuthentication2 {
    /// Time of the authentication in GMT. `pad1`, `nanosecond`,
    /// `time_zone`, `daylight`, and `pad2` must be zero.
    pub time_stamp: Time,

    /// Authorization for the variable access. Only
    /// [`WinCertificateUefiGuidCertType::PKCS7`] is accepted.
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
        /// Two [`WinCertificateUefiGuid`] structures follow the
        /// type-specific structure in `set_variable`: the new authority
        /// certificate of the variable, and the signature of the update
        /// (`EFI_VARIABLE_ENHANCED_AUTH_FLAG_UPDATE_CERT`).
        const UPDATE_CERT = 0x0000_0001;
    }
}

/// Extensible authentication descriptor (`EFI_VARIABLE_AUTHENTICATION_3`).
///
/// The data of a variable with
/// `VariableAttributes::ENHANCED_AUTHENTICATED_ACCESS` begins with this
/// descriptor, followed by the structure that `type` indicates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct VariableAuthentication3 {
    /// Version of this structure. Currently always `1`.
    pub version: u8,

    /// Type of the structure that follows this descriptor.
    pub r#type: VariableAuthentication3Type,

    /// Size of all authentication metadata in bytes, including this
    /// descriptor.
    pub metadata_size: u32,

    /// Optional configuration of the call.
    pub flags: VariableAuthentication3Flags,
}

newtype_enum! {
    /// Type of a [`VariableAuthentication3CertId`]
    /// (`EFI_VARIABLE_AUTHENTICATION_3_CERT_ID_*`).
    pub enum VariableAuthentication3CertIdType: u8 => {
        /// The ID is the SHA-256 digest of the `tbsCertificate` data of the
        /// X.509 certificate.
        SHA256 = 1,
    }
}

/// Identifier of the certificate associated with a variable that
/// `get_variable` returns (`EFI_VARIABLE_AUTHENTICATION_3_CERT_ID`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct VariableAuthentication3CertId {
    /// Type of `id`.
    pub r#type: VariableAuthentication3CertIdType,

    /// Size of `id` in bytes.
    pub id_size: u32,

    /// Certificate identifier of `id_size` bytes.
    pub id: [u8; 0],
}

/// Nonce-based authentication descriptor
/// (`EFI_VARIABLE_AUTHENTICATION_3_NONCE`).
///
/// In `set_variable`, a [`WinCertificateUefiGuid`] follows this structure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct VariableAuthentication3Nonce {
    /// Size of `nonce` in bytes. Must not be zero.
    pub nonce_size: u32,

    /// Unique, random value of `nonce_size` bytes.
    pub nonce: [u8; 0],
}

newtype_enum! {
    /// Type of the signatures in a [`SignatureList`] (`EFI_CERT_*_GUID`).
    ///
    /// Unless noted otherwise, `signature_header_size` is zero and
    /// `signature_size` is the size of a [`SignatureData`] (16 bytes) plus
    /// the size given below.
    pub enum SignatureType: Guid => {
        /// SHA-256 hash (32 bytes).
        SHA256 = guid!("c1c41626-504c-4092-aca9-41f936934328"),

        /// RSA-2048 key (256 bytes). Only the modulus is stored, in
        /// big-endian order, because the public exponent is `0x10001`.
        RSA2048 = guid!("3c5766e8-269c-4e34-aa14-ed776e85b3b6"),

        /// RSA-2048 signature of a SHA-256 hash (256 bytes).
        RSA2048_SHA256 = guid!("e2b36190-879b-4a3d-ad8d-f2e7bba32784"),

        /// SHA-1 hash (20 bytes).
        SHA1 = guid!("826ca512-cf10-4ac9-b187-be01496631bd"),

        /// RSA-2048 signature of a SHA-1 hash (256 bytes).
        RSA2048_SHA1 = guid!("67f8444f-8743-48f1-a328-1eaab8736080"),

        /// DER-encoded X.509 certificate of variable size. Each certificate
        /// is therefore normally in a separate [`SignatureList`].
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

        /// Pseudo-signature (1 byte, written as zero) that does not
        /// facilitate authentication. It marks variables that only an
        /// external management agent can modify.
        EXTERNAL_MANAGEMENT = guid!("452e8ced-dfff-4b8c-ae01-5118862e682c"),
    }
}

/// Signature in a [`SignatureList`] (`EFI_SIGNATURE_DATA`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C, packed)]
pub struct SignatureData {
    /// Agent that added the signature to the list.
    pub signature_owner: Guid,

    /// Signature data whose format depends on the
    /// [`SignatureList::signature_type`].
    pub signature_data: [u8; 0],
}

/// Header of a list of signatures of one type (`EFI_SIGNATURE_LIST`).
///
/// A signature database, such as the `db` variable, consists of zero or more
/// signature lists. This header is followed by a header of
/// `signature_header_size` bytes and an array of [`SignatureData`] entries of
/// `signature_size` bytes each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C, packed)]
pub struct SignatureList {
    /// Type of the signatures.
    pub signature_type: SignatureType,

    /// Total size of the list in bytes, including this header.
    pub signature_list_size: u32,

    /// Size of the signature header in bytes.
    pub signature_header_size: u32,

    /// Size of each signature in bytes, at least the size of
    /// [`SignatureData`].
    pub signature_size: u32,
}

/// SM3 digest (`EFI_SM3_HASH`).
pub type Sm3Hash = [u8; 32];

/// SHA-256 hash of the To-Be-Signed contents of an X.509 certificate and its
/// time of revocation (`EFI_CERT_X509_SHA256`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C, packed)]
pub struct CertX509Sha256 {
    /// SHA-256 hash of the To-Be-Signed contents of the certificate.
    pub to_be_signed_hash: Sha256Hash,

    /// Time from which the certificate is revoked. If zero, the
    /// certificate is always revoked.
    pub time_of_revocation: Time,
}

/// SHA-384 hash of the To-Be-Signed contents of an X.509 certificate and its
/// time of revocation (`EFI_CERT_X509_SHA384`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C, packed)]
pub struct CertX509Sha384 {
    /// SHA-384 hash of the To-Be-Signed contents of the certificate.
    pub to_be_signed_hash: Sha384Hash,

    /// Time from which the certificate is revoked. If zero, the
    /// certificate is always revoked.
    pub time_of_revocation: Time,
}

/// SHA-512 hash of the To-Be-Signed contents of an X.509 certificate and its
/// time of revocation (`EFI_CERT_X509_SHA512`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C, packed)]
pub struct CertX509Sha512 {
    /// SHA-512 hash of the To-Be-Signed contents of the certificate.
    pub to_be_signed_hash: Sha512Hash,

    /// Time from which the certificate is revoked. If zero, the
    /// certificate is always revoked.
    pub time_of_revocation: Time,
}

/// SM3 hash of the To-Be-Signed contents of an X.509 certificate and its
/// time of revocation (`EFI_CERT_X509_SM3`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C, packed)]
pub struct CertX509Sm3 {
    /// SM3 hash of the To-Be-Signed contents of the certificate.
    pub to_be_signed_hash: Sm3Hash,

    /// Time from which the certificate is revoked. If zero, the
    /// certificate is always revoked.
    pub time_of_revocation: Time,
}

/// Action that the firmware took for an image (`EFI_IMAGE_EXECUTION_ACTION`).
///
/// The bits of [`Self::AUTHENTICATION`] hold one of the `AUTH_*` results or
/// [`Self::POLICY_FAILED`], and [`Self::INITIALIZED`] indicates whether the
/// image was initialized.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct ImageExecutionAction(pub u32);

impl ImageExecutionAction {
    /// Mask of the authentication result.
    pub const AUTHENTICATION: Self = Self(0x0000_0007);

    /// The image contained no certificates.
    pub const AUTH_UNTESTED: Self = Self(0x0000_0000);

    /// The image signature check failed, or an image certificate or its
    /// digest is in the forbidden database.
    pub const AUTH_SIG_FAILED: Self = Self(0x0000_0001);

    /// An image certificate or the image digest is in the authorized
    /// database.
    pub const AUTH_SIG_PASSED: Self = Self(0x0000_0002);

    /// Neither the image certificates nor the image digest are in the
    /// authorized database.
    pub const AUTH_SIG_NOT_FOUND: Self = Self(0x0000_0003);

    /// The image digest is in the forbidden database.
    pub const AUTH_SIG_FOUND: Self = Self(0x0000_0004);

    /// Authentication failed because of firmware security policy.
    pub const POLICY_FAILED: Self = Self(0x0000_0005);

    /// The image was initialized.
    pub const INITIALIZED: Self = Self(0x0000_0008);
}

/// Header of an entry of the [`ImageExecutionInfoTable`]
/// (`EFI_IMAGE_EXECUTION_INFO`).
///
/// The header is followed by the null-terminated `CHAR16` name of the image,
/// the device path of the image, and a [`SignatureList`] with zero or more
/// image signatures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(C)]
pub struct ImageExecutionInfo {
    /// Action that the firmware took for the image.
    pub action: ImageExecutionAction,

    /// Size of the entire entry in bytes.
    pub info_size: u32,
}

/// Header of the image execution information table
/// (`EFI_IMAGE_EXECUTION_INFO_TABLE`).
///
/// The firmware installs this table in the system configuration table with
/// the GUID [`ConfigurationTable::IMAGE_SECURITY_DATABASE_GUID`]. It lists
/// images whose signature check failed or, in audit mode, all validated
/// images. The header is followed by `number_of_images`
/// [`ImageExecutionInfo`] entries of variable size.
///
/// [`ConfigurationTable::IMAGE_SECURITY_DATABASE_GUID`]: crate::table::configuration::ConfigurationTable::IMAGE_SECURITY_DATABASE_GUID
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
