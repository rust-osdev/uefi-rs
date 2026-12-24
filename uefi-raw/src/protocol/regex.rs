// SPDX-License-Identifier: MIT OR Apache-2.0

//! Regular Expression protocol.

use crate::{Boolean, Char16, Guid, Status, guid, newtype_enum};

newtype_enum! {
    /// Regular expression syntax type (`EFI_REGEX_SYNTAX_TYPE`).
    pub enum RegexSyntaxType: Guid => {
        /// POSIX Extended Regular Expression (ERE) syntax.
        POSIX_EXTENDED = guid!("5f05b20f-4a56-c231-fa0b-a7b1f110041d"),

        /// Perl syntax.
        PERL = guid!("63e60a51-497d-d427-c4a5-b8abdc3aaeb6"),

        /// ECMA 262 syntax.
        ECMA_262 = guid!("9a473a4a-4ceb-b95a-415e-5ba0bc639b2e"),

        /// [`Self::POSIX_EXTENDED`] with pattern and string converted to ASCII.
        POSIX_EXTENDED_ASCII = guid!("3fd32128-4bb1-f632-be4f-babf85c93676"),

        /// [`Self::PERL`] with pattern and string converted to ASCII.
        PERL_ASCII = guid!("87dfb76d-4b58-ef3a-f7c6-16a42a682810"),

        /// [`Self::ECMA_262`] with pattern and string converted to ASCII.
        ECMA_262_ASCII = guid!("b2284a2f-4491-6d9d-eab7-11b067d49b9a"),
    }
}

/// A captured group of a regular expression match (`EFI_REGEX_CAPTURE`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct RegexCapture {
    /// Start of the capture in the matched string.
    pub capture_ptr: *mut Char16,
    /// Length of the capture.
    pub length: usize,
}

/// Matches UCS-2 strings against regular expressions.
///
/// See UEFI 2.11 section 21.2.
#[derive(Debug)]
#[repr(C)]
pub struct RegularExpressionProtocol {
    /// If `captures` is not null, it returns an allocated array that the
    /// caller frees, including each [`RegexCapture::capture_ptr`].
    pub match_string: unsafe extern "efiapi" fn(
        this: *const Self,
        string: *const Char16,
        pattern: *const Char16,
        syntax_type: *const RegexSyntaxType,
        result: *mut Boolean,
        captures: *mut *mut RegexCapture,
        captures_count: *mut usize,
    ) -> Status,

    pub get_info: unsafe extern "efiapi" fn(
        this: *const Self,
        regex_syntax_type_list_size: *mut usize,
        regex_syntax_type_list: *mut RegexSyntaxType,
    ) -> Status,
}

impl RegularExpressionProtocol {
    pub const GUID: Guid = guid!("b3f79d9a-436c-dc11-b052-cd85df524ce6");
}
