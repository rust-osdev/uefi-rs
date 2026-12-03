// SPDX-License-Identifier: MIT OR Apache-2.0

//! Data formats of the UEFI boot manager.
//!
//! The boot manager is configured through global variables such as
//! `Boot####`, `Driver####`, and `BootOptionSupport`. See chapter 3 "Boot
//! Manager" of the UEFI specification.

use crate::Char16;
use crate::protocol::console::InputKey;
use bitflags::bitflags;

/// Header of a load option (`EFI_LOAD_OPTION`).
///
/// Load options are stored in the `Boot####`, `Driver####`, `SysPrep####`,
/// `OsRecovery####`, and `PlatformRecovery####` variables. The header is
/// followed by these variable-length fields:
///
/// 1. `description`: null-terminated, human readable description.
/// 2. `FilePathList`: packed array of device paths, `file_path_list_length`
///    bytes long.
/// 3. `OptionalData`: the remaining bytes, passed to the loaded image.
///
/// The structure is byte-packed. As the size of `description` is arbitrary,
/// the fields that follow it are not necessarily aligned.
#[derive(Debug)]
#[repr(C, packed)]
pub struct LoadOption {
    /// Attributes of this load option.
    pub attributes: LoadOptionAttributes,
    /// Length in bytes of the `FilePathList` field.
    pub file_path_list_length: u16,
    /// Null-terminated, human readable description of the load option.
    pub description: [Char16; 0],
}

const _: () = assert!(size_of::<LoadOption>() == 6);

bitflags! {
    /// Attributes of a [`LoadOption`].
    ///
    /// Undefined bits are reserved. They must be zero when creating a load
    /// option and must be preserved when updating one.
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct LoadOptionAttributes: u32 {
        /// The boot manager attempts to boot this load option automatically.
        const ACTIVE = 0x0000_0001;

        /// Reconnect all UEFI drivers after the last `Driver####` load option
        /// has been processed.
        const FORCE_RECONNECT = 0x0000_0002;

        /// Do not show this load option in the boot manager's menu.
        const HIDDEN = 0x0000_0008;

        /// Mask of the category sub-field of `Boot####` load options.
        ///
        /// Values other than [`Self::CATEGORY_BOOT`] and
        /// [`Self::CATEGORY_APP`] are reserved.
        const CATEGORY = 0x0000_1f00;

        /// Category value: the load option is part of the normal boot
        /// processing.
        ///
        /// As this value is zero, compare the bits masked by
        /// [`Self::CATEGORY`] against it instead of using `contains()`.
        const CATEGORY_BOOT = 0x0000_0000;

        /// Category value: the load option is an application that is not part
        /// of the normal boot processing, but can be launched from the boot
        /// menu or with a hot key.
        const CATEGORY_APP = 0x0000_0100;
    }
}

bitflags! {
    /// Capabilities of the boot manager, as reported in the
    /// `BootOptionSupport` global variable.
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct BootOptionSupport: u32 {
        /// The boot manager supports launching `Boot####` load options with
        /// hot keys (`Key####` variables).
        const KEY = 0x0000_0001;

        /// The boot manager supports load options with
        /// [`LoadOptionAttributes::CATEGORY_APP`].
        const APP = 0x0000_0002;

        /// The boot manager supports `SysPrep####` load options.
        const SYSPREP = 0x0000_0010;

        /// Mask of the maximum number of key presses that the boot manager
        /// supports in a hot key (bits 8 and 9). Only valid if [`Self::KEY`]
        /// is set.
        const COUNT = 0x0000_0300;
    }
}

/// Hot key of a `Boot####` load option (`EFI_KEY_OPTION`), stored in the
/// `Key####` variables.
///
/// The header is followed by the number of [`InputKey`]s given in
/// [`BootKeyData::INPUT_KEY_COUNT`].
#[derive(Debug)]
#[repr(C, packed)]
pub struct KeyOption {
    /// How the key is processed.
    pub key_data: BootKeyData,
    /// CRC-32 of the entire [`LoadOption`] that `boot_option` refers to. If
    /// it does not match, the key option is ignored.
    pub boot_option_crc: u32,
    /// Number `####` of the `Boot####` load option to launch.
    pub boot_option: u16,
    /// Key codes to compare against the keys returned by the simple text
    /// input protocols.
    pub keys: [InputKey; 0],
}

const _: () = assert!(size_of::<KeyOption>() == 10);

bitflags! {
    /// Options of a [`KeyOption`] (`EFI_BOOT_KEY_DATA`).
    ///
    /// In C, this is a union of a `UINT32` and a bit field. A modifier key
    /// flag that is set means that the key must be pressed, a cleared flag
    /// means that it must not be pressed.
    ///
    /// For example, `0x8000_0600` describes `CTRL-ALT-P-R`: Control and Alt
    /// pressed, with two keys.
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct BootKeyData: u32 {
        /// Mask of the revision of the [`KeyOption`] (bits 0 to 7). Must
        /// be 0.
        const REVISION = 0x0000_00ff;

        /// Either the left or the right Shift key must be pressed.
        const SHIFT_PRESSED = 0x0000_0100;

        /// Either the left or the right Control key must be pressed.
        const CONTROL_PRESSED = 0x0000_0200;

        /// Either the left or the right Alt key must be pressed.
        const ALT_PRESSED = 0x0000_0400;

        /// Either the left or the right Logo key must be pressed.
        const LOGO_PRESSED = 0x0000_0800;

        /// The Menu key must be pressed.
        const MENU_PRESSED = 0x0000_1000;

        /// The SysReq key must be pressed.
        const SYS_REQ_PRESSED = 0x0000_2000;

        /// Mask of the number of [`KeyOption::keys`], from 0 to 3 (bits 30
        /// and 31). If zero, only the modifier keys are considered.
        const INPUT_KEY_COUNT = 0xc000_0000;
    }
}

const _: () = assert!(size_of::<BootKeyData>() == 4);
