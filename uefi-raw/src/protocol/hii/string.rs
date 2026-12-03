// SPDX-License-Identifier: MIT OR Apache-2.0

//! Bindings for HII String protocols and data types

use super::font::{FontInfo, HiiFontStyle};
use super::{HiiHandle, HiiPackageHeader, StringId};
use crate::{Char8, Char16, Guid, Status, guid, newtype_enum};

/// EFI_HII_STRING_PROTOCOL
#[derive(Debug)]
#[repr(C)]
pub struct HiiStringProtocol {
    pub new_string: unsafe extern "efiapi" fn(
        this: *const Self,
        package_list: HiiHandle,
        string_id: *mut StringId,
        language: *const Char8,
        language_name: *const Char16,
        string: *const Char16,
        string_font_info: *const FontInfo,
    ) -> Status,
    pub get_string: unsafe extern "efiapi" fn(
        this: *const Self,
        language: *const Char8,
        package_list: HiiHandle,
        string_id: StringId,
        string: *mut Char16,
        string_size: *mut usize,
        string_font_info: *mut *mut FontInfo,
    ) -> Status,
    pub set_string: unsafe extern "efiapi" fn(
        this: *const Self,
        package_list: HiiHandle,
        string_id: StringId,
        language: *const Char8,
        string: *const Char16,
        string_font_info: *const FontInfo,
    ) -> Status,
    pub get_languages: unsafe extern "efiapi" fn(
        this: *const Self,
        package_list: HiiHandle,
        languages: *mut Char8,
        languages_size: *mut usize,
    ) -> Status,
    pub get_secondary_languages: unsafe extern "efiapi" fn(
        this: *const Self,
        package_list: HiiHandle,
        primary_language: *const Char8,
        secondary_languages: *mut Char8,
        secondary_languages_size: *mut usize,
    ) -> Status,
}

impl HiiStringProtocol {
    pub const GUID: Guid = guid!("0fd96974-23aa-4cdc-b9cb-98d17750322a");
}

/// `EFI_HII_STRING_PACKAGE_HDR`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiStringPackageHdr {
    pub header: HiiPackageHeader,
    /// Size of this header, including the language name.
    pub hdr_size: u32,
    /// Offset of the first string block from the start of the package.
    pub string_info_offset: u32,
    pub language_window: [Char16; 16],
    pub language_name: StringId,
    /// Null-terminated ASCII language code, for example `en-US`.
    pub language: [Char8; 0],
}

impl HiiStringPackageHdr {
    /// `UEFI_CONFIG_LANG`: language code of the UEFI configuration language,
    /// including the null terminator.
    pub const UEFI_CONFIG_LANG: [Char8; 7] = *b"x-UEFI\0";

    /// `UEFI_CONFIG_LANG_2`: second language code of the UEFI configuration
    /// language, including the null terminator.
    pub const UEFI_CONFIG_LANG_2: [Char8; 9] = *b"x-i-UEFI\0";
}

newtype_enum! {
    /// String block type (`EFI_HII_SIBT_*`).
    pub enum HiiStringBlockType: u8 => {
        END = 0x00,
        STRING_SCSU = 0x10,
        STRING_SCSU_FONT = 0x11,
        STRINGS_SCSU = 0x12,
        STRINGS_SCSU_FONT = 0x13,
        STRING_UCS2 = 0x14,
        STRING_UCS2_FONT = 0x15,
        STRINGS_UCS2 = 0x16,
        STRINGS_UCS2_FONT = 0x17,
        DUPLICATE = 0x20,
        SKIP2 = 0x21,
        SKIP1 = 0x22,
        EXT1 = 0x30,
        EXT2 = 0x31,
        EXT4 = 0x32,
        FONT = 0x40,
    }
}

/// `EFI_HII_STRING_BLOCK`: the common header of all string blocks.
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiStringBlock {
    pub block_type: HiiStringBlockType,
}

/// `EFI_HII_SIBT_DUPLICATE_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSibtDuplicateBlock {
    pub header: HiiStringBlock,
    pub string_id: StringId,
}

/// `EFI_HII_SIBT_END_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSibtEndBlock {
    pub header: HiiStringBlock,
}

/// `EFI_HII_SIBT_EXT1_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSibtExt1Block {
    pub header: HiiStringBlock,
    pub block_type2: u8,
    pub length: u8,
}

/// `EFI_HII_SIBT_EXT2_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSibtExt2Block {
    pub header: HiiStringBlock,
    pub block_type2: u8,
    pub length: u16,
}

/// `EFI_HII_SIBT_EXT4_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSibtExt4Block {
    pub header: HiiStringBlock,
    pub block_type2: u8,
    pub length: u32,
}

/// `EFI_HII_SIBT_FONT_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSibtFontBlock {
    /// Extended header, where `header.block_type2` is
    /// [`HiiStringBlockType::FONT`].
    pub header: HiiSibtExt2Block,
    pub font_id: u8,
    pub font_size: u16,
    pub font_style: HiiFontStyle,
    /// Null-terminated font name.
    pub font_name: [Char16; 0],
}

/// `EFI_HII_SIBT_SKIP1_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSibtSkip1Block {
    pub header: HiiStringBlock,
    pub skip_count: u8,
}

/// `EFI_HII_SIBT_SKIP2_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSibtSkip2Block {
    pub header: HiiStringBlock,
    pub skip_count: u16,
}

/// `EFI_HII_SIBT_STRING_SCSU_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSibtStringScsuBlock {
    pub header: HiiStringBlock,
    pub string_text: [u8; 0],
}

/// `EFI_HII_SIBT_STRING_SCSU_FONT_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSibtStringScsuFontBlock {
    pub header: HiiStringBlock,
    pub font_identifier: u8,
    pub string_text: [u8; 0],
}

/// `EFI_HII_SIBT_STRINGS_SCSU_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSibtStringsScsuBlock {
    pub header: HiiStringBlock,
    pub string_count: u16,
    pub string_text: [u8; 0],
}

/// `EFI_HII_SIBT_STRINGS_SCSU_FONT_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSibtStringsScsuFontBlock {
    pub header: HiiStringBlock,
    pub font_identifier: u8,
    pub string_count: u16,
    pub string_text: [u8; 0],
}

/// `EFI_HII_SIBT_STRING_UCS2_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSibtStringUcs2Block {
    pub header: HiiStringBlock,
    pub string_text: [Char16; 0],
}

/// `EFI_HII_SIBT_STRING_UCS2_FONT_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSibtStringUcs2FontBlock {
    pub header: HiiStringBlock,
    pub font_identifier: u8,
    pub string_text: [Char16; 0],
}

/// `EFI_HII_SIBT_STRINGS_UCS2_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSibtStringsUcs2Block {
    pub header: HiiStringBlock,
    pub string_count: u16,
    pub string_text: [Char16; 0],
}

/// `EFI_HII_SIBT_STRINGS_UCS2_FONT_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSibtStringsUcs2FontBlock {
    pub header: HiiStringBlock,
    pub font_identifier: u8,
    pub string_count: u16,
    pub string_text: [Char16; 0],
}

// Compile-time ABI checks.
//
// EDK2 declares these C structs inside `#pragma pack(1)`. The types that end
// in a zero-length array are smaller than their C counterparts by exactly that
// array, as described in the API guidelines.
const _: () = {
    check_abi! {
        HiiStringPackageHdr => 46,
        HiiStringBlock => 1,
        HiiSibtDuplicateBlock => 3,
        HiiSibtEndBlock => 1,
        HiiSibtExt1Block => 3,
        HiiSibtExt2Block => 4,
        HiiSibtExt4Block => 6,
        HiiSibtFontBlock => 11,
        HiiSibtSkip1Block => 2,
        HiiSibtSkip2Block => 3,
        HiiSibtStringScsuBlock => 1,
        HiiSibtStringScsuFontBlock => 2,
        HiiSibtStringsScsuBlock => 3,
        HiiSibtStringsScsuFontBlock => 4,
        HiiSibtStringUcs2Block => 1,
        HiiSibtStringUcs2FontBlock => 2,
        HiiSibtStringsUcs2Block => 3,
        HiiSibtStringsUcs2FontBlock => 4,
    }
};
