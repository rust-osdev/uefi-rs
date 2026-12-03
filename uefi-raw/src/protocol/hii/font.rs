// SPDX-License-Identifier: MIT OR Apache-2.0

//! Bindings for HII Font protocols and data types

use super::image::ImageOutput;
use super::{HiiHandle, HiiPackageHeader, StringId};
use crate::protocol::console::GraphicsOutputBltPixel;
use crate::{Boolean, Char8, Char16, Guid, Status, guid, newtype_enum};
use core::ffi;

pub type FontHandle = *mut ffi::c_void;

bitflags::bitflags! {
    /// Attributes of a [`NarrowGlyph`] or [`WideGlyph`] (`EFI_GLYPH_*`).
    #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[repr(transparent)]
    pub struct GlyphAttributes: u8 {
        /// The glyph is drawn over the previous character cell.
        const NON_SPACING = 0x01;
        /// The glyph is two character cells wide.
        const WIDE = 0x02;
    }
}

/// `EFI_NARROW_GLYPH`: an 8x19 glyph of the simplified font package.
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct NarrowGlyph {
    pub unicode_weight: Char16,
    pub attributes: GlyphAttributes,
    pub glyph_col1: [u8; Self::HEIGHT],
}

impl NarrowGlyph {
    /// Height of a glyph in pixels (`EFI_GLYPH_HEIGHT`).
    pub const HEIGHT: usize = 19;
    /// Width of a narrow glyph in pixels (`EFI_GLYPH_WIDTH`).
    pub const WIDTH: usize = 8;
}

/// `EFI_WIDE_GLYPH`: a 16x19 glyph of the simplified font package.
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct WideGlyph {
    pub unicode_weight: Char16,
    pub attributes: GlyphAttributes,
    pub glyph_col1: [u8; NarrowGlyph::HEIGHT],
    pub glyph_col2: [u8; NarrowGlyph::HEIGHT],
    pub pad: [u8; 3],
}

/// `EFI_HII_SIMPLE_FONT_PACKAGE_HDR`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiSimpleFontPackageHdr {
    pub header: HiiPackageHeader,
    pub number_of_narrow_glyphs: u16,
    pub number_of_wide_glyphs: u16,
    /// The narrow glyphs, followed by `number_of_wide_glyphs` [`WideGlyph`]s.
    pub narrow_glyphs: [NarrowGlyph; 0],
}

// Compile-time ABI check.
const _: () = {
    assert!(size_of::<NarrowGlyph>() == 22);
    assert!(align_of::<NarrowGlyph>() == 1);
    assert!(size_of::<WideGlyph>() == 44);
    assert!(align_of::<WideGlyph>() == 1);
    assert!(size_of::<HiiSimpleFontPackageHdr>() == 8);
    assert!(align_of::<HiiSimpleFontPackageHdr>() == 1);
};

/// `EFI_HII_GLYPH_INFO`
#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct HiiGlyphInfo {
    pub width: u16,
    pub height: u16,
    pub offset_x: i16,
    pub offset_y: i16,
    pub advance_x: i16,
}

// Compile-time ABI check.
const _: () = {
    assert!(size_of::<HiiGlyphInfo>() == 10);
    assert!(align_of::<HiiGlyphInfo>() == 1);
};

bitflags::bitflags! {
    /// EFI_FONT_INFO_MASK
    #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[repr(transparent)]
    pub struct FontInfoMask: u32 {
        const SYS_FONT = 1 << 0;
        const SYS_SIZE = 1 << 1;
        const SYS_STYLE = 1 << 2;
        const SYS_FORE_COLOR = 1 << 4;
        const SYS_BACK_COLOR = 1 << 5;
        const RESIZE = 1 << 12;
        const RESTYLE = 1 << 13;
        const ANY_FONT = 1 << 16;
        const ANY_SIZE = 1 << 17;
        const ANY_STYLE = 1 << 18;
    }
}

bitflags::bitflags! {
    /// EFI_HII_FONT_STYLE
    #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[repr(transparent)]
    pub struct HiiFontStyle: u32 {
        const BOLD = 1 << 0;
        const ITALIC = 1 << 1;
        const EMBOSS = 1 << 16;
        const OUTLINE = 1 << 17;
        const SHADOW = 1 << 18;
        const UNDERLINE = 1 << 19;
        const DBL_UNDER = 1 << 20;
    }
}

impl HiiFontStyle {
    pub const NORMAL: Self = Self::empty();
}

/// `EFI_HII_FONT_PACKAGE_HDR`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiFontPackageHdr {
    pub header: HiiPackageHeader,
    /// Size of this header, including the font family name.
    pub hdr_size: u32,
    /// Offset of the first glyph block from the start of the package.
    pub glyph_block_offset: u32,
    pub cell: HiiGlyphInfo,
    pub font_style: HiiFontStyle,
    /// Null-terminated font family name.
    pub font_family: [Char16; 0],
}

newtype_enum! {
    /// Glyph block type (`EFI_HII_GIBT_*`).
    pub enum HiiGlyphBlockType: u8 => {
        END = 0x00,
        GLYPH = 0x10,
        GLYPHS = 0x11,
        GLYPH_DEFAULT = 0x12,
        GLYPHS_DEFAULT = 0x13,
        GLYPH_VARIABILITY = 0x14,
        DUPLICATE = 0x20,
        SKIP2 = 0x21,
        SKIP1 = 0x22,
        DEFAULTS = 0x23,
        EXT1 = 0x30,
        EXT2 = 0x31,
        EXT4 = 0x32,
    }
}

/// `EFI_HII_GLYPH_BLOCK`: the common header of all glyph blocks.
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiGlyphBlock {
    pub block_type: HiiGlyphBlockType,
}

/// `EFI_HII_GIBT_DEFAULTS_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiGibtDefaultsBlock {
    pub header: HiiGlyphBlock,
    pub cell: HiiGlyphInfo,
}

/// `EFI_HII_GIBT_DUPLICATE_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiGibtDuplicateBlock {
    pub header: HiiGlyphBlock,
    pub char_value: Char16,
}

/// `EFI_GLYPH_GIBT_END_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiGibtEndBlock {
    pub header: HiiGlyphBlock,
}

/// `EFI_HII_GIBT_EXT1_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiGibtExt1Block {
    pub header: HiiGlyphBlock,
    pub block_type2: u8,
    pub length: u8,
}

/// `EFI_HII_GIBT_EXT2_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiGibtExt2Block {
    pub header: HiiGlyphBlock,
    pub block_type2: u8,
    pub length: u16,
}

/// `EFI_HII_GIBT_EXT4_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiGibtExt4Block {
    pub header: HiiGlyphBlock,
    pub block_type2: u8,
    pub length: u32,
}

/// `EFI_HII_GIBT_GLYPH_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiGibtGlyphBlock {
    pub header: HiiGlyphBlock,
    pub cell: HiiGlyphInfo,
    pub bitmap_data: [u8; 0],
}

/// `EFI_HII_GIBT_GLYPHS_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiGibtGlyphsBlock {
    pub header: HiiGlyphBlock,
    pub cell: HiiGlyphInfo,
    pub count: u16,
    pub bitmap_data: [u8; 0],
}

/// `EFI_HII_GIBT_GLYPH_DEFAULT_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiGibtGlyphDefaultBlock {
    pub header: HiiGlyphBlock,
    pub bitmap_data: [u8; 0],
}

/// `EFI_HII_GIBT_GLYPHS_DEFAULT_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiGibtGlyphsDefaultBlock {
    pub header: HiiGlyphBlock,
    pub count: u16,
    pub bitmap_data: [u8; 0],
}

/// `EFI_HII_GIBT_VARIABILITY_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiGibtVariabilityBlock {
    pub header: HiiGlyphBlock,
    pub cell: HiiGlyphInfo,
    /// Bits per pixel of `bitmap_data`.
    pub glyph_pack_in_bits: u8,
    pub bitmap_data: [u8; 0],
}

/// `EFI_HII_GIBT_SKIP1_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiGibtSkip1Block {
    pub header: HiiGlyphBlock,
    pub skip_count: u8,
}

/// `EFI_HII_GIBT_SKIP2_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiGibtSkip2Block {
    pub header: HiiGlyphBlock,
    pub skip_count: u16,
}

// Compile-time ABI checks.
//
// EDK2 declares these C structs inside `#pragma pack(1)`. The types that end
// in a zero-length array are smaller than their C counterparts by exactly that
// array, as described in the API guidelines.
const _: () = {
    check_abi! {
        HiiFontPackageHdr => 26,
        HiiGlyphBlock => 1,
        HiiGibtDefaultsBlock => 11,
        HiiGibtDuplicateBlock => 3,
        HiiGibtEndBlock => 1,
        HiiGibtExt1Block => 3,
        HiiGibtExt2Block => 4,
        HiiGibtExt4Block => 6,
        HiiGibtGlyphBlock => 11,
        HiiGibtGlyphsBlock => 13,
        HiiGibtGlyphDefaultBlock => 1,
        HiiGibtGlyphsDefaultBlock => 3,
        HiiGibtVariabilityBlock => 12,
        HiiGibtSkip1Block => 2,
        HiiGibtSkip2Block => 3,
    }
};

/// EFI_FONT_INFO
#[derive(Debug)]
#[repr(C)]
pub struct FontInfo {
    pub font_style: HiiFontStyle,
    pub font_size: u16,
    pub font_name: [Char16; 0],
}

/// EFI_FONT_DISPLAY_INFO
#[derive(Debug)]
#[repr(C)]
pub struct FontDisplayInfo {
    pub foreground_color: GraphicsOutputBltPixel,
    pub background_color: GraphicsOutputBltPixel,
    pub font_mask_info: FontInfoMask,
    pub font_info: FontInfo,
}

bitflags::bitflags! {
    /// EFI_HII_OUT_FLAGS
    #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[repr(transparent)]
    pub struct HiiOutFlags: u32 {
        const CLIP = 1 << 0;
        const WRAP = 1 << 1;
        const CLIP_CLEAN_Y = 1 << 2;
        const CLIP_CLEAN_X = 1 << 3;
        const TRANSPARENT = 1 << 4;
        const IGNORE_IF_NO_GLYPH = 1 << 5;
        const IGNORE_LINE_BREAK = 1 << 6;
        const DIRECT_TO_SCREEN = 1 << 7;
    }
}

/// EFI_HII_ROW_INFO
#[derive(Debug)]
#[repr(C)]
pub struct HiiRowInfo {
    pub start_index: usize,
    pub end_index: usize,
    pub line_height: usize,
    pub line_width: usize,
    pub baseline_offset: usize,
}

/// EFI_HII_FONT_PROTOCOL
#[derive(Debug)]
#[repr(C)]
pub struct HiiFontProtocol {
    pub string_to_image: unsafe extern "efiapi" fn(
        this: *const Self,
        flags: HiiOutFlags,
        string: *const Char16,
        string_info: *const FontDisplayInfo,
        blt: *mut *mut ImageOutput,
        blt_x: usize,
        blt_y: usize,
        row_info_array: *mut *mut HiiRowInfo,
        row_info_array_size: *mut usize,
        column_info_array: *mut usize,
    ) -> Status,
    pub string_id_to_image: unsafe extern "efiapi" fn(
        this: *const Self,
        flags: HiiOutFlags,
        package_list: HiiHandle,
        string_id: StringId,
        language: *const Char8,
        string_info: *const FontDisplayInfo,
        blt: *mut *mut ImageOutput,
        blt_x: usize,
        blt_y: usize,
        row_info_array: *mut *mut HiiRowInfo,
        row_info_array_size: *mut usize,
        column_info_array: *mut usize,
    ) -> Status,
    pub get_glyph: unsafe extern "efiapi" fn(
        this: *const Self,
        char: Char16,
        string_info: *const FontDisplayInfo,
        blt: *mut *mut ImageOutput,
        baseline: *mut usize,
    ) -> Status,
    pub get_font_info: unsafe extern "efiapi" fn(
        this: *const Self,
        font_handle: *mut FontHandle,
        string_info_in: *const FontDisplayInfo,
        string_info_out: *mut *mut FontDisplayInfo,
        string: *const Char16,
    ) -> Status,
}

impl HiiFontProtocol {
    pub const GUID: Guid = guid!("e9ca4775-8657-47fc-97e7-7ed65a084324");
}

// NOTE: This protocol is declared in the UEFI spec, but not defined in edk2.
/// EFI_HII_FONT_EX_PROTOCOL
#[derive(Debug)]
#[repr(C)]
pub struct HiiFontExProtocol {
    pub string_to_image_ex: unsafe extern "efiapi" fn(
        this: *const Self,
        flags: HiiOutFlags,
        string: *const Char16,
        string_info: *const FontDisplayInfo,
        blt: *mut *mut ImageOutput,
        blt_x: usize,
        blt_y: usize,
        row_info_array: *mut *mut HiiRowInfo,
        row_info_array_size: *mut usize,
        column_info_array: *mut usize,
    ) -> Status,
    pub string_id_to_image_ex: unsafe extern "efiapi" fn(
        this: *const Self,
        flags: HiiOutFlags,
        package_list: HiiHandle,
        string_id: StringId,
        language: *const Char8,
        string_info: *const FontDisplayInfo,
        blt: *mut *mut ImageOutput,
        blt_x: usize,
        blt_y: usize,
        row_info_array: *mut *mut HiiRowInfo,
        row_info_array_size: *mut usize,
        column_info_array: *mut usize,
    ) -> Status,
    // NOTE: UEFI 2.11 declares `Baseline` by value in this prototype but
    // refers to `GetGlyph()` for its meaning, where it is `OUT UINTN *`.
    pub get_glyph_ex: unsafe extern "efiapi" fn(
        this: *const Self,
        char: Char16,
        string_info: *const FontDisplayInfo,
        blt: *mut *mut ImageOutput,
        baseline: *mut usize,
    ) -> Status,
    pub get_font_info_ex: unsafe extern "efiapi" fn(
        this: *const Self,
        font_handle: *mut FontHandle,
        string_info_in: *const FontDisplayInfo,
        string_info_out: *mut *mut FontDisplayInfo,
        string: *const Char16,
    ) -> Status,
    pub get_glyph_info: unsafe extern "efiapi" fn(
        this: *const Self,
        char: Char16,
        font_display_info: *const FontDisplayInfo,
        glyph_info: *mut HiiGlyphInfo,
    ) -> Status,
}

impl HiiFontExProtocol {
    pub const GUID: Guid = guid!("849e6875-db35-4df8-b41e-c8f33718073f");
}

// NOTE: This protocol is declared in the UEFI spec, but not defined in edk2.
/// `EFI_HII_FONT_GLYPH_GENERATOR_PROTOCOL`
#[derive(Debug)]
#[repr(C)]
pub struct HiiFontGlyphGeneratorProtocol {
    pub generate_glyph: unsafe extern "efiapi" fn(
        this: *const Self,
        char: Char16,
        font_info: *const FontDisplayInfo,
        glyph_block: *mut HiiGibtVariabilityBlock,
    ) -> Status,
    // NOTE: UEFI 2.11 passes `BltX` and `BltY` as `IN INT32 *`.
    pub generate_glyph_image: unsafe extern "efiapi" fn(
        this: *const Self,
        cell: *const HiiGlyphInfo,
        glyph_buffer: *const u8,
        font_info: *const FontDisplayInfo,
        image: *mut ImageOutput,
        blt_x: *const i32,
        blt_y: *const i32,
        transparent: Boolean,
    ) -> Status,
}

impl HiiFontGlyphGeneratorProtocol {
    pub const GUID: Guid = guid!("f7102853-7787-4dc2-a8a8-21b5dd05c89b");
}
