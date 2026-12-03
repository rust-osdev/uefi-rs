// SPDX-License-Identifier: MIT OR Apache-2.0

//! Data formats of the UEFI boot manager.
//!
//! The boot manager is configured through global variables such as
//! `Boot####`, `Driver####`, and `BootOptionSupport`. See chapter 3 "Boot
//! Manager" of the UEFI specification.

use crate::Char16;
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
