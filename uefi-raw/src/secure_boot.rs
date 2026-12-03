// SPDX-License-Identifier: MIT OR Apache-2.0

//! Secure boot and driver signing types.
//!
//! See UEFI 2.11 chapter 32 "Secure Boot and Driver Signing".

use crate::protocol::hash::HashAlgorithm;
use crate::{Guid, guid, newtype_enum};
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

const _: () = {
    assert!(size_of::<WinCertificate>() == 8);
    // The C definitions end with `[ANYSIZE_ARRAY]` or `[1]`, so only the
    // offsets of the variable-length data are part of the ABI.
    assert!(offset_of!(WinCertificateEfiPkcs115, signature) == 24);
    assert!(offset_of!(WinCertificateUefiGuid, cert_data) == 24);
    assert!(size_of::<CertBlockRsa2048Sha256>() == 528);
};
