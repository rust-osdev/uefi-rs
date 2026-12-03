// SPDX-License-Identifier: MIT OR Apache-2.0

//! Secure boot and driver signing types.
//!
//! See UEFI 2.11 chapter 32 "Secure Boot and Driver Signing".

use crate::protocol::hash::HashAlgorithm;
use crate::{Guid, guid, newtype_enum};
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

const _: () = {
    assert!(size_of::<WinCertificate>() == 8);
    // The C definitions end with `[ANYSIZE_ARRAY]` or `[1]`, so only the
    // offsets of the variable-length data are part of the ABI.
    assert!(offset_of!(WinCertificateEfiPkcs115, signature) == 24);
    assert!(offset_of!(WinCertificateUefiGuid, cert_data) == 24);
    assert!(size_of::<CertBlockRsa2048Sha256>() == 528);
};
