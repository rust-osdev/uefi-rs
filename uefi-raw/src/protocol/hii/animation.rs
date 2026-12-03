// SPDX-License-Identifier: MIT OR Apache-2.0

//! HII animation package data types

use super::image::HiiRgbPixel;
use super::{AnimationId, HiiPackageHeader, ImageId};
use crate::newtype_enum;

/// `EFI_HII_ANIMATION_PACKAGE_HDR`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiAnimationPackageHdr {
    pub header: HiiPackageHeader,
    /// Offset of the first animation block from the start of the package, or
    /// 0 if there are no animations.
    pub animation_info_offset: u32,
}

newtype_enum! {
    /// Animation block type (`EFI_HII_AIBT_*`).
    pub enum HiiAnimationBlockType: u8 => {
        END = 0x00,
        OVERLAY_IMAGES = 0x10,
        CLEAR_IMAGES = 0x11,
        RESTORE_SCRN = 0x12,
        OVERLAY_IMAGES_LOOP = 0x18,
        CLEAR_IMAGES_LOOP = 0x19,
        RESTORE_SCRN_LOOP = 0x1A,
        DUPLICATE = 0x20,
        SKIP2 = 0x21,
        SKIP1 = 0x22,
        EXT1 = 0x30,
        EXT2 = 0x31,
        EXT4 = 0x32,
    }
}

/// `EFI_HII_ANIMATION_BLOCK`: the common header of all animation blocks.
///
/// Unlike the blocks of the other packages, the `EFI_HII_AIBT_*_BLOCK`
/// structures only describe the block body that follows this header.
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiAnimationBlock {
    pub block_type: HiiAnimationBlockType,
}

/// `EFI_HII_AIBT_EXT1_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiAibtExt1Block {
    pub header: HiiAnimationBlock,
    pub block_type2: u8,
    pub length: u8,
}

/// `EFI_HII_AIBT_EXT2_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiAibtExt2Block {
    pub header: HiiAnimationBlock,
    pub block_type2: u8,
    pub length: u16,
}

/// `EFI_HII_AIBT_EXT4_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiAibtExt4Block {
    pub header: HiiAnimationBlock,
    pub block_type2: u8,
    pub length: u32,
}

/// `EFI_HII_ANIMATION_CELL`: one frame of an animation.
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiAnimationCell {
    pub offset_x: u16,
    pub offset_y: u16,
    pub image_id: ImageId,
    /// Delay in milliseconds before the next frame is shown.
    pub delay: u16,
}

/// `EFI_HII_AIBT_OVERLAY_IMAGES_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiAibtOverlayImagesBlock {
    pub dft_image_id: ImageId,
    pub width: u16,
    pub height: u16,
    pub cell_count: u16,
    pub animation_cell: [HiiAnimationCell; 0],
}

/// `EFI_HII_AIBT_CLEAR_IMAGES_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiAibtClearImagesBlock {
    pub dft_image_id: ImageId,
    pub width: u16,
    pub height: u16,
    pub cell_count: u16,
    pub backgnd_color: HiiRgbPixel,
    pub animation_cell: [HiiAnimationCell; 0],
}

/// `EFI_HII_AIBT_RESTORE_SCRN_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiAibtRestoreScrnBlock {
    pub dft_image_id: ImageId,
    pub width: u16,
    pub height: u16,
    pub cell_count: u16,
    pub animation_cell: [HiiAnimationCell; 0],
}

/// `EFI_HII_AIBT_OVERLAY_IMAGES_LOOP_BLOCK`
pub type HiiAibtOverlayImagesLoopBlock = HiiAibtOverlayImagesBlock;

/// `EFI_HII_AIBT_CLEAR_IMAGES_LOOP_BLOCK`
pub type HiiAibtClearImagesLoopBlock = HiiAibtClearImagesBlock;

/// `EFI_HII_AIBT_RESTORE_SCRN_LOOP_BLOCK`
pub type HiiAibtRestoreScrnLoopBlock = HiiAibtRestoreScrnBlock;

/// `EFI_HII_AIBT_DUPLICATE_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiAibtDuplicateBlock {
    pub animation_id: AnimationId,
}

/// `EFI_HII_AIBT_SKIP1_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiAibtSkip1Block {
    pub skip_count: u8,
}

/// `EFI_HII_AIBT_SKIP2_BLOCK`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiAibtSkip2Block {
    pub skip_count: u16,
}

// Compile-time ABI checks.
//
// EDK2 declares these C structs inside `#pragma pack(1)`. The types that end
// in a zero-length array are smaller than their C counterparts by exactly that
// array, as described in the API guidelines.
const _: () = {
    check_abi! {
        HiiAnimationPackageHdr => 8,
        HiiAnimationBlock => 1,
        HiiAibtExt1Block => 3,
        HiiAibtExt2Block => 4,
        HiiAibtExt4Block => 6,
        HiiAnimationCell => 8,
        HiiAibtOverlayImagesBlock => 8,
        HiiAibtClearImagesBlock => 11,
        HiiAibtRestoreScrnBlock => 8,
        HiiAibtDuplicateBlock => 2,
        HiiAibtSkip1Block => 1,
        HiiAibtSkip2Block => 2,
    }
};
