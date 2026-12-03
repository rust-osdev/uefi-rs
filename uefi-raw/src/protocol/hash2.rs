// SPDX-License-Identifier: MIT OR Apache-2.0

//! Hash2 protocol (UEFI 2.11 section 37.2).
//!
//! Unlike [`HashProtocol`], the driver performs the padding and finalization
//! required by the algorithm.
//!
//! [`HashProtocol`]: super::hash::HashProtocol

use super::hash::HashAlgorithm;
use crate::{Guid, Status, guid};
use core::fmt::{self, Debug, Formatter};

/// MD5 digest (`EFI_MD5_HASH2`).
pub type Md5Hash2 = [u8; 16];

/// SHA-1 digest (`EFI_SHA1_HASH2`).
pub type Sha1Hash2 = [u8; 20];

/// SHA-224 digest (`EFI_SHA224_HASH2`).
pub type Sha224Hash2 = [u8; 28];

/// SHA-256 digest (`EFI_SHA256_HASH2`).
pub type Sha256Hash2 = [u8; 32];

/// SHA-384 digest (`EFI_SHA384_HASH2`).
pub type Sha384Hash2 = [u8; 48];

/// SHA-512 digest (`EFI_SHA512_HASH2`).
pub type Sha512Hash2 = [u8; 64];

/// Digest buffer of [`Hash2Protocol`].
#[derive(Clone, Copy)]
#[repr(C)]
pub union Hash2Output {
    pub md5_hash: Md5Hash2,
    pub sha1_hash: Sha1Hash2,
    pub sha224_hash: Sha224Hash2,
    pub sha256_hash: Sha256Hash2,
    pub sha384_hash: Sha384Hash2,
    pub sha512_hash: Sha512Hash2,
}

impl Debug for Hash2Output {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // This is a union type, so we can't access the internal data.
        f.debug_struct("Hash2Output").finish()
    }
}

const _: () = assert!(size_of::<Hash2Output>() == 64);

/// Hash2 protocol.
///
/// `hash` cancels a multi-part hash started by `hash_init`.
#[derive(Debug)]
#[repr(C)]
pub struct Hash2Protocol {
    pub get_hash_size: unsafe extern "efiapi" fn(
        this: *const Self,
        hash_algorithm: *const HashAlgorithm,
        hash_size: *mut usize,
    ) -> Status,

    pub hash: unsafe extern "efiapi" fn(
        this: *mut Self,
        hash_algorithm: *const HashAlgorithm,
        message: *const u8,
        message_size: usize,
        hash: *mut Hash2Output,
    ) -> Status,

    pub hash_init:
        unsafe extern "efiapi" fn(this: *mut Self, hash_algorithm: *const HashAlgorithm) -> Status,

    pub hash_update: unsafe extern "efiapi" fn(
        this: *mut Self,
        message: *const u8,
        message_size: usize,
    ) -> Status,

    pub hash_final: unsafe extern "efiapi" fn(this: *mut Self, hash: *mut Hash2Output) -> Status,
}

impl Hash2Protocol {
    pub const GUID: Guid = guid!("55b1d734-c5e1-49db-9647-b16afb0e305b");
    pub const SERVICE_BINDING_GUID: Guid = guid!("da836f8d-217f-4ca0-99c2-1ca4e16077ea");
}
