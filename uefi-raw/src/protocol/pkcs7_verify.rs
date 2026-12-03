// SPDX-License-Identifier: MIT OR Apache-2.0

//! PKCS7 Verify protocol (UEFI 2.11 section 37.4).

use crate::secure_boot::SignatureList;
use crate::{Guid, Status, guid};
use core::ffi::c_void;

/// PKCS7 Verify protocol.
///
/// The `*_db` arguments are null-terminated arrays of pointers to
/// [`SignatureList`]s.
#[derive(Debug)]
#[repr(C)]
pub struct Pkcs7VerifyProtocol {
    /// Verifies a signature with embedded data or of `in_data`, and copies
    /// the signed content to `content` if not null.
    pub verify_buffer: unsafe extern "efiapi" fn(
        this: *const Self,
        signed_data: *const c_void,
        signed_data_size: usize,
        in_data: *const c_void,
        in_data_size: usize,
        allowed_db: *const *const SignatureList,
        revoked_db: *const *const SignatureList,
        time_stamp_db: *const *const SignatureList,
        content: *mut c_void,
        content_size: *mut usize,
    ) -> Status,

    /// Verifies a detached signature against the hash `in_hash`.
    pub verify_signature: unsafe extern "efiapi" fn(
        this: *const Self,
        signature: *const c_void,
        signature_size: usize,
        in_hash: *const c_void,
        in_hash_size: usize,
        allowed_db: *const *const SignatureList,
        revoked_db: *const *const SignatureList,
        time_stamp_db: *const *const SignatureList,
    ) -> Status,
}

impl Pkcs7VerifyProtocol {
    pub const GUID: Guid = guid!("47889fb2-d671-4fab-a0ca-df0e44df70d6");
}
