// SPDX-License-Identifier: MIT OR Apache-2.0

//! Secure boot and driver signing types.
//!
//! See UEFI 2.11 chapter 32 and section 8.2.

use crate::protocol::hash::HashAlgorithm;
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
