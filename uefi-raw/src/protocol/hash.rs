// SPDX-License-Identifier: MIT OR Apache-2.0

//! Hash protocol (UEFI 2.11 section 37.1).

use crate::{Boolean, Guid, Status, guid, newtype_enum};
use core::fmt::{self, Debug, Formatter};

newtype_enum! {
    /// Hash algorithm GUIDs (`EFI_HASH_ALGORITHM_*_GUID`).
    ///
    /// UEFI 2.11 lists only the `*_NOPAD` algorithms for [`HashProtocol`],
    /// and all other algorithms for [`Hash2Protocol`].
    ///
    /// [`Hash2Protocol`]: super::hash2::Hash2Protocol
    pub enum HashAlgorithm: Guid => {
        /// SHA-1.
        SHA1 = guid!("2ae9d80f-3fb2-4095-b7b1-e93157b946b6"),

        /// SHA-224.
        SHA224 = guid!("8df01a06-9bd5-4bf7-b021-db4fd9ccf45b"),

        /// SHA-256.
        SHA256 = guid!("51aa59de-fdf2-4ea3-bc63-875fb7842ee9"),

        /// SHA-384.
        SHA384 = guid!("efa96432-de33-4dd2-aee6-328c33df777a"),

        /// SHA-512.
        SHA512 = guid!("caa4381e-750c-4770-b870-7a23b4e42130"),

        /// MD5.
        MD5 = guid!("0af7c79c-65b5-4319-b0ae-44ec484e4ad7"),

        /// SHA-1 without padding by the implementation.
        SHA1_NOPAD = guid!("24c5dc2f-53e2-40ca-9ed6-a5d9a49f463b"),

        /// SHA-256 without padding by the implementation.
        SHA256_NOPAD = guid!("8628752a-6cb7-4814-96fc-24a815ac2226"),
    }
}

/// MD5 digest (`EFI_MD5_HASH`).
pub type Md5Hash = [u8; 16];

/// SHA-1 digest (`EFI_SHA1_HASH`).
pub type Sha1Hash = [u8; 20];

/// SHA-224 digest (`EFI_SHA224_HASH`).
pub type Sha224Hash = [u8; 28];

/// SHA-256 digest (`EFI_SHA256_HASH`).
pub type Sha256Hash = [u8; 32];

/// SHA-384 digest (`EFI_SHA384_HASH`).
pub type Sha384Hash = [u8; 48];

/// SHA-512 digest (`EFI_SHA512_HASH`).
pub type Sha512Hash = [u8; 64];

/// Pointer to the caller-allocated digest buffer of
/// [`HashProtocol::hash`].
#[derive(Clone, Copy)]
#[repr(C)]
pub union HashOutput {
    pub md5_hash: *mut Md5Hash,
    pub sha1_hash: *mut Sha1Hash,
    pub sha224_hash: *mut Sha224Hash,
    pub sha256_hash: *mut Sha256Hash,
    pub sha384_hash: *mut Sha384Hash,
    pub sha512_hash: *mut Sha512Hash,
}

impl Debug for HashOutput {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // This is a union type, so we can't access the internal data.
        f.debug_struct("HashOutput").finish()
    }
}

const _: () = assert!(size_of::<HashOutput>() == size_of::<usize>());

/// Hash protocol.
#[derive(Debug)]
#[repr(C)]
pub struct HashProtocol {
    pub get_hash_size: unsafe extern "efiapi" fn(
        this: *const Self,
        hash_algorithm: *const HashAlgorithm,
        hash_size: *mut usize,
    ) -> Status,

    /// Hashes `message` or, if `extend` is true, extends the digest that
    /// `hash` points to with `message`. `message_size` must be a multiple
    /// of the algorithm's block size.
    pub hash: unsafe extern "efiapi" fn(
        this: *const Self,
        hash_algorithm: *const HashAlgorithm,
        extend: Boolean,
        message: *const u8,
        message_size: u64,
        hash: *mut HashOutput,
    ) -> Status,
}

impl HashProtocol {
    pub const GUID: Guid = guid!("c5184932-dba5-46db-a5ba-cc0bda9c1435");
    pub const SERVICE_BINDING_GUID: Guid = guid!("42881c98-a4f3-44b0-a39d-dfa18667d8cd");
}
