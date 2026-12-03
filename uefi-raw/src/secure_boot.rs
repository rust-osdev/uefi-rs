// SPDX-License-Identifier: MIT OR Apache-2.0

//! Secure boot and driver signing types.
//!
//! See UEFI 2.11 chapter 32 "Secure Boot and Driver Signing", and section
//! 8.2 "Variable Services" for the authenticated variable descriptors.

use crate::protocol::hash::HashAlgorithm;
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
};
