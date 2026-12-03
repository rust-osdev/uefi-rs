// SPDX-License-Identifier: MIT OR Apache-2.0

//! Bindings for HII Image protocols and data types

use super::{HiiHandle, HiiPackageHeader, ImageId};
use crate::protocol::console::{GraphicsOutputBltPixel, GraphicsOutputProtocol};
use crate::{Boolean, Char16, Guid, Status, guid, newtype_enum};
use core::mem::offset_of;
use core::{ffi, fmt, ptr};

bitflags::bitflags! {
    /// EFI_HII_DRAW_FLAGS
    #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[repr(transparent)]
    pub struct HiiDrawFlags: u32 {
        const CLIP = 1 << 0;
        const FORCE_TRANS = 1 << 4;
        const FORCE_OPAQUE = 1 << 5;
        const TRANSPARENT = Self::FORCE_TRANS.bits() | Self::FORCE_OPAQUE.bits();
        const DIRECT_TO_SCREEN = 1 << 7;
    }
}

impl HiiDrawFlags {
    pub const DEFAULT: Self = Self::empty();
}

bitflags::bitflags! {
    #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[repr(transparent)]
    pub struct ImageInputFlags: u32 {
        const TRANSPARENT = 1 << 0;
    }
}

/// EFI_IMAGE_INPUT
#[derive(Debug)]
#[repr(C)]
pub struct ImageInput {
    pub flags: ImageInputFlags,
    pub width: u16,
    pub height: u16,
    pub bitmap: *const GraphicsOutputBltPixel,
}

#[repr(C)]
pub union ImageOutputDest {
    pub bitmap: *mut GraphicsOutputBltPixel,
    pub screen: *mut GraphicsOutputProtocol,
}

impl fmt::Debug for ImageOutputDest {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // SAFETY: Both union members are raw pointers, so reading either field
        // only copies the stored address.
        unsafe {
            f.debug_struct("ImageOutputDest")
                .field("bitmap", &self.bitmap)
                .field("screen", &self.screen)
                .finish()
        }
    }
}

impl Default for ImageOutputDest {
    fn default() -> Self {
        Self {
            bitmap: ptr::null_mut(),
        }
    }
}

/// EFI_IMAGE_OUTPUT
#[derive(Debug)]
#[repr(C)]
pub struct ImageOutput {
    pub width: u16,
    pub height: u16,
    pub image: ImageOutputDest,
}

/// EFI_HII_IMAGE_PROTOCOL
#[derive(Debug)]
#[repr(C)]
pub struct HiiImageProtocol {
    pub new_image: unsafe extern "efiapi" fn(
        this: *const Self,
        package_list: HiiHandle,
        image_id: *mut ImageId,
        image: *const ImageInput,
    ) -> Status,
    pub get_image: unsafe extern "efiapi" fn(
        this: *const Self,
        package_list: HiiHandle,
        image_id: ImageId,
        image: *mut ImageInput,
    ) -> Status,
    pub set_image: unsafe extern "efiapi" fn(
        this: *const Self,
        package_list: HiiHandle,
        image_id: ImageId,
        image: *const ImageInput,
    ) -> Status,
    pub draw_image: unsafe extern "efiapi" fn(
        this: *const Self,
        flags: HiiDrawFlags,
        image: *const ImageInput,
        blt: *mut *mut ImageOutput,
        blt_x: usize,
        blt_y: usize,
    ) -> Status,
    pub draw_image_id: unsafe extern "efiapi" fn(
        this: *const Self,
        flags: HiiDrawFlags,
        package_list: HiiHandle,
        image_id: ImageId,
        blt: *mut *mut ImageOutput,
        blt_x: usize,
        blt_y: usize,
    ) -> Status,
}

impl HiiImageProtocol {
    pub const GUID: Guid = guid!("31a6406a-6bdf-4e46-b2a2-ebaa89c40920");
}

/// EFI_HII_IMAGE_EX_PROTOCOL
#[derive(Debug)]
#[repr(C)]
pub struct HiiImageExProtocol {
    // NOTE: UEFI 2.11 declares `image` as an inout value; edk2 declares it as
    // an input-only value, matching the non-extended protocol version.
    pub new_image_ex: unsafe extern "efiapi" fn(
        this: *const Self,
        package_list: HiiHandle,
        image_id: *mut ImageId,
        image: *const ImageInput,
    ) -> Status,
    pub get_image_ex: unsafe extern "efiapi" fn(
        this: *const Self,
        package_list: HiiHandle,
        image_id: ImageId,
        image: *mut ImageInput,
    ) -> Status,
    pub set_image_ex: unsafe extern "efiapi" fn(
        this: *const Self,
        package_list: HiiHandle,
        image_id: ImageId,
        image: *const ImageInput,
    ) -> Status,
    pub draw_image_ex: unsafe extern "efiapi" fn(
        this: *const Self,
        flags: HiiDrawFlags,
        image: *const ImageInput,
        blt: *mut *mut ImageOutput,
        blt_x: usize,
        blt_y: usize,
    ) -> Status,
    pub draw_image_id_ex: unsafe extern "efiapi" fn(
        this: *const Self,
        flags: HiiDrawFlags,
        package_list: HiiHandle,
        image_id: ImageId,
        blt: *mut *mut ImageOutput,
        blt_x: usize,
        blt_y: usize,
    ) -> Status,
    pub get_image_info: unsafe extern "efiapi" fn(
        this: *const Self,
        package_list: HiiHandle,
        image_id: ImageId,
        image: *mut ImageOutput,
    ) -> Status,
}

impl HiiImageExProtocol {
    pub const GUID: Guid = guid!("1a1241e6-8f19-41a9-bc0e-e8ef39e06546");
}

newtype_enum! {
    /// `EFI_HII_IMAGE_DECODER_COLOR_TYPE`
    pub enum HiiImageDecoderColorType: i32 => {
        RGB = 0x00,
        RGBA = 0x01,
        CMYK = 0x02,
        UNKNOWN = 0xFF,
    }
}

/// `EFI_HII_IMAGE_DECODER_IMAGE_INFO_HEADER`
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct HiiImageDecoderImageInfoHeader {
    /// One of the names returned by
    /// [`HiiImageDecoderProtocol::get_image_decoder_name`].
    pub decoder_name: Guid,
    /// Size of the whole image information structure in bytes.
    pub image_info_size: u16,
    pub image_width: u16,
    pub image_height: u16,
    pub color_type: HiiImageDecoderColorType,
    pub color_depth_in_bits: u8,
}

newtype_enum! {
    /// Scan type of a JPEG image (`EFI_IMAGE_JPEG_SCANTYPE_*`).
    pub enum HiiImageDecoderJpegScanType: u16 => {
        PROGRESSIVE = 0x01,
        INTERLACED = 0x02,
    }
}

/// `EFI_HII_IMAGE_DECODER_JPEG_INFO`
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct HiiImageDecoderJpegInfo {
    pub header: HiiImageDecoderImageInfoHeader,
    pub scan_type: HiiImageDecoderJpegScanType,
    pub reserved: u64,
}

/// `EFI_HII_IMAGE_DECODER_PNG_INFO`
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct HiiImageDecoderPngInfo {
    pub header: HiiImageDecoderImageInfoHeader,
    /// Number of channels in the PNG image.
    pub channels: u16,
    pub reserved: u64,
}

/// `EFI_HII_IMAGE_DECODER_OTHER_INFO`
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct HiiImageDecoderOtherInfo {
    pub header: HiiImageDecoderImageInfoHeader,
    /// Null-terminated file extension of the image format, for example
    /// `GIF`. The spec spells this field `ImageExtenion`.
    pub image_extension: [Char16; 0],
}

// Compile-time ABI checks. The C structs are not packed. The offsets do not
// depend on the alignment of `u64`, which differs between some 32-bit targets.
const _: () = {
    assert!(size_of::<HiiImageDecoderImageInfoHeader>() == 32);
    assert!(offset_of!(HiiImageDecoderImageInfoHeader, color_type) == 24);
    assert!(offset_of!(HiiImageDecoderImageInfoHeader, color_depth_in_bits) == 28);
    assert!(offset_of!(HiiImageDecoderJpegInfo, scan_type) == 32);
    assert!(offset_of!(HiiImageDecoderPngInfo, channels) == 32);
    assert!(offset_of!(HiiImageDecoderOtherInfo, image_extension) == 32);
};

/// `EFI_HII_IMAGE_DECODER_PROTOCOL`
#[derive(Debug)]
#[repr(C)]
pub struct HiiImageDecoderProtocol {
    pub get_image_decoder_name: unsafe extern "efiapi" fn(
        this: *const Self,
        decoder_name: *mut *const Guid,
        number_of_decoder_name: *mut u16,
    ) -> Status,
    pub get_image_info: unsafe extern "efiapi" fn(
        this: *const Self,
        image: *const ffi::c_void,
        size_of_image: usize,
        image_info: *mut *mut HiiImageDecoderImageInfoHeader,
    ) -> Status,
    pub decode_image: unsafe extern "efiapi" fn(
        this: *const Self,
        image: *const ffi::c_void,
        image_raw_data_size: usize,
        bitmap: *mut *mut ImageOutput,
        transparent: Boolean,
    ) -> Status,
}

impl HiiImageDecoderProtocol {
    pub const GUID: Guid = guid!("9e66f251-727c-418c-bfd6-c2b4252818ea");

    /// Decoder name for JPEG images (`EFI_HII_IMAGE_DECODER_NAME_JPEG_GUID`).
    pub const NAME_JPEG_GUID: Guid = guid!("efefd093-0d9b-46eb-a856-48350700c908");

    /// Decoder name for PNG images (`EFI_HII_IMAGE_DECODER_NAME_PNG_GUID`).
    pub const NAME_PNG_GUID: Guid = guid!("af060190-5e3a-4025-afbd-e1f905bfaa4c");
}

/// `EFI_HII_IMAGE_PACKAGE_HDR`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiImagePackageHdr {
    pub header: HiiPackageHeader,
    /// Offset of the first image block from the start of the package, or 0
    /// if there are no images.
    pub image_info_offset: u32,
    /// Offset of the palette information from the start of the package, or
    /// 0 if there are no palettes.
    pub palette_info_offset: u32,
}

newtype_enum! {
    /// Image block type (`EFI_HII_IIBT_*`).
    pub enum HiiImageBlockType: u8 => {
        END = 0x00,
        IMAGE_1BIT = 0x10,
        IMAGE_1BIT_TRANS = 0x11,
        IMAGE_4BIT = 0x12,
        IMAGE_4BIT_TRANS = 0x13,
        IMAGE_8BIT = 0x14,
        IMAGE_8BIT_TRANS = 0x15,
        IMAGE_24BIT = 0x16,
        IMAGE_24BIT_TRANS = 0x17,
        IMAGE_JPEG = 0x18,
        IMAGE_PNG = 0x19,
        DUPLICATE = 0x20,
        SKIP2 = 0x21,
        SKIP1 = 0x22,
        EXT1 = 0x30,
        EXT2 = 0x31,
        EXT4 = 0x32,
    }
}

/// `EFI_HII_IMAGE_BLOCK`: the common header of all image blocks.
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiImageBlock {
    pub block_type: HiiImageBlockType,
}

/// `EFI_HII_IIBT_END_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtEndBlock {
    pub header: HiiImageBlock,
}

/// `EFI_HII_IIBT_EXT1_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtExt1Block {
    pub header: HiiImageBlock,
    pub block_type2: u8,
    pub length: u8,
}

/// `EFI_HII_IIBT_EXT2_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtExt2Block {
    pub header: HiiImageBlock,
    pub block_type2: u8,
    pub length: u16,
}

/// `EFI_HII_IIBT_EXT4_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtExt4Block {
    pub header: HiiImageBlock,
    pub block_type2: u8,
    pub length: u32,
}

/// `EFI_HII_IIBT_IMAGE_1BIT_BASE`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtImage1BitBase {
    pub width: u16,
    pub height: u16,
    pub data: [u8; 0],
}

/// `EFI_HII_IIBT_IMAGE_1BIT_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtImage1BitBlock {
    pub header: HiiImageBlock,
    pub palette_index: u8,
    pub bitmap: HiiIibtImage1BitBase,
}

/// `EFI_HII_IIBT_IMAGE_1BIT_TRANS_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtImage1BitTransBlock {
    pub header: HiiImageBlock,
    pub palette_index: u8,
    pub bitmap: HiiIibtImage1BitBase,
}

/// `EFI_HII_IIBT_IMAGE_4BIT_BASE`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtImage4BitBase {
    pub width: u16,
    pub height: u16,
    pub data: [u8; 0],
}

/// `EFI_HII_IIBT_IMAGE_4BIT_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtImage4BitBlock {
    pub header: HiiImageBlock,
    pub palette_index: u8,
    pub bitmap: HiiIibtImage4BitBase,
}

/// `EFI_HII_IIBT_IMAGE_4BIT_TRANS_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtImage4BitTransBlock {
    pub header: HiiImageBlock,
    pub palette_index: u8,
    pub bitmap: HiiIibtImage4BitBase,
}

/// `EFI_HII_IIBT_IMAGE_8BIT_BASE`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtImage8BitBase {
    pub width: u16,
    pub height: u16,
    pub data: [u8; 0],
}

/// `EFI_HII_IIBT_IMAGE_8BIT_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtImage8BitBlock {
    pub header: HiiImageBlock,
    pub palette_index: u8,
    pub bitmap: HiiIibtImage8BitBase,
}

/// `EFI_HII_IIBT_IMAGE_8BIT_TRANS_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtImage8BitTransBlock {
    pub header: HiiImageBlock,
    pub palette_index: u8,
    pub bitmap: HiiIibtImage8BitBase,
}

/// `EFI_HII_RGB_PIXEL`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiRgbPixel {
    pub b: u8,
    pub g: u8,
    pub r: u8,
}

/// `EFI_HII_IIBT_IMAGE_24BIT_BASE`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtImage24BitBase {
    pub width: u16,
    pub height: u16,
    pub bitmap: [HiiRgbPixel; 0],
}

/// `EFI_HII_IIBT_IMAGE_24BIT_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtImage24BitBlock {
    pub header: HiiImageBlock,
    pub bitmap: HiiIibtImage24BitBase,
}

/// `EFI_HII_IIBT_IMAGE_24BIT_TRANS_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtImage24BitTransBlock {
    pub header: HiiImageBlock,
    pub bitmap: HiiIibtImage24BitBase,
}

/// `EFI_HII_IIBT_DUPLICATE_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtDuplicateBlock {
    pub header: HiiImageBlock,
    pub image_id: ImageId,
}

/// `EFI_HII_IIBT_JPEG_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtJpegBlock {
    pub header: HiiImageBlock,
    /// Size of `data` in bytes.
    pub size: u32,
    pub data: [u8; 0],
}

/// `EFI_HII_IIBT_PNG_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtPngBlock {
    pub header: HiiImageBlock,
    /// Size of `data` in bytes.
    pub size: u32,
    pub data: [u8; 0],
}

/// `EFI_HII_IIBT_SKIP1_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtSkip1Block {
    pub header: HiiImageBlock,
    pub skip_count: u8,
}

/// `EFI_HII_IIBT_SKIP2_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiIibtSkip2Block {
    pub header: HiiImageBlock,
    pub skip_count: u16,
}

/// `EFI_HII_IMAGE_PALETTE_INFO_HEADER`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiImagePaletteInfoHeader {
    pub palette_count: u16,
}

/// `EFI_HII_IMAGE_PALETTE_INFO`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiImagePaletteInfo {
    /// Size of the palette information.
    pub palette_size: u16,
    pub palette_value: [HiiRgbPixel; 0],
}

// Compile-time ABI checks.
//
// EDK2 declares these C structs inside `#pragma pack(1)`. The types that end
// in a zero-length array are smaller than their C counterparts by exactly that
// array, as described in the API guidelines.
const _: () = {
    check_abi! {
        HiiImagePackageHdr => 12,
        HiiImageBlock => 1,
        HiiIibtEndBlock => 1,
        HiiIibtExt1Block => 3,
        HiiIibtExt2Block => 4,
        HiiIibtExt4Block => 6,
        HiiIibtImage1BitBase => 4,
        HiiIibtImage1BitBlock => 6,
        HiiIibtImage1BitTransBlock => 6,
        HiiIibtImage4BitBase => 4,
        HiiIibtImage4BitBlock => 6,
        HiiIibtImage4BitTransBlock => 6,
        HiiIibtImage8BitBase => 4,
        HiiIibtImage8BitBlock => 6,
        HiiIibtImage8BitTransBlock => 6,
        HiiRgbPixel => 3,
        HiiIibtImage24BitBase => 4,
        HiiIibtImage24BitBlock => 5,
        HiiIibtImage24BitTransBlock => 5,
        HiiIibtDuplicateBlock => 3,
        HiiIibtJpegBlock => 5,
        HiiIibtPngBlock => 5,
        HiiIibtSkip1Block => 2,
        HiiIibtSkip2Block => 3,
        HiiImagePaletteInfoHeader => 2,
        HiiImagePaletteInfo => 2,
    }
};
