// SPDX-License-Identifier: MIT OR Apache-2.0

//! Data formats of the UEFI boot manager.
//!
//! See UEFI 2.11 chapter 3.

use crate::Char16;
use crate::protocol::console::InputKey;
use bitflags::bitflags;

/// Header of a load option (`EFI_LOAD_OPTION`).
///
/// The header is followed by the null-terminated `description`, the device
/// paths (`file_path_list_length` bytes), and optional data up to the end of
/// the variable. These fields are not necessarily aligned.
#[derive(Debug)]
#[repr(C, packed)]
pub struct LoadOption {
    /// Attributes of this load option.
    pub attributes: LoadOptionAttributes,
    /// Length in bytes of the `FilePathList` field.
    pub file_path_list_length: u16,
    /// Start of the null-terminated description.
    pub description: [Char16; 0],
}

const _: () = assert!(size_of::<LoadOption>() == 6);

bitflags! {
    /// Attributes of a [`LoadOption`].
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct LoadOptionAttributes: u32 {
        /// Boot this load option automatically.
        const ACTIVE = 0x0000_0001;

        /// Reconnect all drivers after loading the `Driver####` options.
        const FORCE_RECONNECT = 0x0000_0002;

        /// Hide this load option in the boot menu.
        const HIDDEN = 0x0000_0008;

        /// Mask of the category of `Boot####` load options.
        const CATEGORY = 0x0000_1f00;

        /// Category: part of the normal boot. As this value is zero, compare
        /// the bits masked by [`Self::CATEGORY`] instead of using
        /// `contains()`.
        const CATEGORY_BOOT = 0x0000_0000;

        /// Category: application, only launched explicitly.
        const CATEGORY_APP = 0x0000_0100;
    }
}

bitflags! {
    /// Capabilities of the boot manager (`BootOptionSupport` variable).
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct BootOptionSupport: u32 {
        /// Hot keys (`Key####` variables) are supported.
        const KEY = 0x0000_0001;

        /// [`LoadOptionAttributes::CATEGORY_APP`] is supported.
        const APP = 0x0000_0002;

        /// `SysPrep####` load options are supported.
        const SYSPREP = 0x0000_0010;

        /// Mask of the maximum number of keys in a hot key. Only valid if
        /// [`Self::KEY`] is set.
        const COUNT = 0x0000_0300;
    }
}

/// Hot key of a `Boot####` load option (`EFI_KEY_OPTION`).
///
/// The header is followed by the number of [`InputKey`]s given in
/// [`BootKeyData::INPUT_KEY_COUNT`].
#[derive(Debug)]
#[repr(C, packed)]
pub struct KeyOption {
    /// Modifier keys and key count.
    pub key_data: BootKeyData,
    /// CRC-32 of the whole [`LoadOption`] that `boot_option` refers to.
    pub boot_option_crc: u32,
    /// Number `####` of the `Boot####` load option.
    pub boot_option: u16,
    /// Start of the keys.
    pub keys: [InputKey; 0],
}

const _: () = assert!(size_of::<KeyOption>() == 10);

bitflags! {
    /// Options of a [`KeyOption`] (`EFI_BOOT_KEY_DATA`).
    ///
    /// A cleared modifier key flag means that the key must not be pressed.
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct BootKeyData: u32 {
        /// Mask of the revision, must be 0.
        const REVISION = 0x0000_00ff;

        /// Shift key pressed.
        const SHIFT_PRESSED = 0x0000_0100;

        /// Control key pressed.
        const CONTROL_PRESSED = 0x0000_0200;

        /// Alt key pressed.
        const ALT_PRESSED = 0x0000_0400;

        /// Logo key pressed.
        const LOGO_PRESSED = 0x0000_0800;

        /// Menu key pressed.
        const MENU_PRESSED = 0x0000_1000;

        /// SysReq key pressed.
        const SYS_REQ_PRESSED = 0x0000_2000;

        /// Mask of the number of [`KeyOption::keys`] (0 to 3).
        const INPUT_KEY_COUNT = 0xc000_0000;
    }
}

const _: () = assert!(size_of::<BootKeyData>() == 4);
