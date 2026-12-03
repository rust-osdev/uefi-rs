// SPDX-License-Identifier: MIT OR Apache-2.0

//! HII Protocols

pub mod animation;
pub mod config;
pub mod database;
pub mod font;
pub mod form_browser;
pub mod ifr;
pub mod image;
pub mod popup;
pub mod string;

use crate::protocol::device_path::DevicePathProtocol;
use crate::{Char16, Guid, guid, newtype_enum};
use bitflags::bitflags;
use core::ffi;

pub type HiiHandle = *mut ffi::c_void;

pub type QuestionId = u16;
pub type ImageId = u16;
pub type StringId = u16;
pub type FormId = u16;
pub type VarstoreId = u16;
pub type AnimationId = u16;
pub type DefaultId = u16;

/// `EFI_HII_PACKAGE_HEADER`
#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct HiiPackageHeader {
    /// Bits 0..23 hold the package length in bytes, including this header.
    /// Bits 24..31 hold the [`HiiPackageType`].
    pub length_and_type: u32,
    pub data: [u8; 0],
}

// Compile-time ABI check.
const _: () = {
    assert!(size_of::<HiiPackageHeader>() == 4);
    assert!(align_of::<HiiPackageHeader>() == 1);
};

newtype_enum! {
    /// HII package type (`EFI_HII_PACKAGE_*`), stored in the upper eight bits
    /// of [`HiiPackageHeader::length_and_type`].
    pub enum HiiPackageType: u8 => {
        /// Matches all package types when searching. Not a valid package type.
        TYPE_ALL = 0x00,
        TYPE_GUID = 0x01,
        FORMS = 0x02,
        STRINGS = 0x04,
        FONTS = 0x05,
        IMAGES = 0x06,
        SIMPLE_FONTS = 0x07,
        DEVICE_PATH = 0x08,
        KEYBOARD_LAYOUT = 0x09,
        ANIMATIONS = 0x0A,
        /// Marks the end of a package list.
        END = 0xDF,
        /// First package type reserved for system use.
        TYPE_SYSTEM_BEGIN = 0xE0,
        /// Last package type reserved for system use.
        TYPE_SYSTEM_END = 0xFF,
    }
}

/// `EFI_HII_PACKAGE_LIST_HEADER`
#[derive(Debug, Clone, Copy)]
#[repr(C, packed)]
pub struct HiiPackageListHeader {
    pub package_list_guid: Guid,
    pub package_length: u32,
}

// Compile-time ABI check.
const _: () = {
    assert!(size_of::<HiiPackageListHeader>() == 20);
    assert!(align_of::<HiiPackageListHeader>() == 1);
};

/// `EFI_HII_PACKAGE_LIST_PROTOCOL`: the HII package list of a loaded image.
///
/// `LoadImage()` installs this protocol on the image handle if the image
/// contains a PE/COFF resource of type `HII`. In C, the protocol type is a
/// pointer to `EFI_HII_PACKAGE_LIST_HEADER`, so the protocol interface points
/// directly to the package list.
#[derive(Debug)]
#[repr(transparent)]
pub struct HiiPackageListProtocol {
    pub header: HiiPackageListHeader,
}

impl HiiPackageListProtocol {
    pub const GUID: Guid = guid!("6a1ee763-d47a-43b4-aabe-ef1de2ab56fc");
}

newtype_enum! {
    /// EFI_KEY: A physical key on a keyboard.
    pub enum Key: u32 => {
        LCTRL = 0,
        A0 = 1,
        LALT = 2,
        SPACEBAR = 3,
        A2 = 4,
        A3 = 5,
        A4 = 6,
        RCTRL = 7,
        LEFT_ARROW = 8,
        DOWN_ARROW = 9,
        RIGHT_ARROW = 10,
        ZERO = 11,
        PERIOD = 12,
        ENTER = 13,
        LSHIFT = 14,
        B0 = 15,
        B1 = 16,
        B2 = 17,
        B3 = 18,
        B4 = 19,
        B5 = 20,
        B6 = 21,
        B7 = 22,
        B8 = 23,
        B9 = 24,
        B10 = 25,
        RSHIFT = 26,
        UP_ARROW = 27,
        ONE = 28,
        TWO = 29,
        THREE = 30,
        CAPS_LOCK = 31,
        C1 = 32,
        C2 = 33,
        C3 = 34,
        C4 = 35,
        C5 = 36,
        C6 = 37,
        C7 = 38,
        C8 = 39,
        C9 = 40,
        C10 = 41,
        C11 = 42,
        C12 = 43,
        FOUR = 44,
        FIVE = 45,
        SIX = 46,
        PLUS = 47,
        TAB = 48,
        D1 = 49,
        D2 = 50,
        D3 = 51,
        D4 = 52,
        D5 = 53,
        D6 = 54,
        D7 = 55,
        D8 = 56,
        D9 = 57,
        D10 = 58,
        D11 = 59,
        D12 = 60,
        D13 = 61,
        DEL = 62,
        END = 63,
        PG_DN = 64,
        SEVEN = 65,
        EIGHT = 66,
        NINE = 67,
        E0 = 68,
        E1 = 69,
        E2 = 70,
        E3 = 71,
        E4 = 72,
        E5 = 73,
        E6 = 74,
        E7 = 75,
        E8 = 76,
        E9 = 77,
        E10 = 78,
        E11 = 79,
        E12 = 80,
        BACK_SPACE = 81,
        INS = 82,
        HOME = 83,
        PG_UP = 84,
        NLCK = 85,
        SLASH = 86,
        ASTERISK = 87,
        MINUS = 88,
        ESC = 89,
        F1 = 90,
        F2 = 91,
        F3 = 92,
        F4 = 93,
        F5 = 94,
        F6 = 95,
        F7 = 96,
        F8 = 97,
        F9 = 98,
        F10 = 99,
        F11 = 100,
        F12 = 101,
        PRINT = 102,
        SLCK = 103,
        PAUSE = 104,
        INTL0 = 105,
        INTL1 = 106,
        INTL2 = 107,
        INTL3 = 108,
        INTL4 = 109,
        INTL5 = 110,
        INTL6 = 111,
        INTL7 = 112,
        INTL8 = 113,
        INTL9 = 114,
    }
}

// NOTE: This has no associated type in UEFI; They are all top-level defines.
newtype_enum! {
    /// Key modifier values
    pub enum Modifier: u16 => {
        NULL = 0x0000,
        LEFT_CONTROL = 0x0001,
        RIGHT_CONTROL = 0x0002,
        LEFT_ALT = 0x0003,
        RIGHT_ALT = 0x0004,
        ALT_GR = 0x0005,
        INSERT = 0x0006,
        DELETE = 0x0007,
        PAGE_DOWN = 0x0008,
        PAGE_UP = 0x0009,
        HOME = 0x000A,
        END = 0x000B,
        LEFT_SHIFT = 0x000C,
        RIGHT_SHIFT = 0x000D,
        CAPS_LOCK = 0x000E,
        NUM_LOCK = 0x000F,
        LEFT_ARROW = 0x0010,
        RIGHT_ARROW = 0x0011,
        DOWN_ARROW = 0x0012,
        UP_ARROW = 0x0013,
        NS_KEY = 0x0014,
        NS_KEY_DEPENDENCY = 0x0015,
        FUNCTION_KEY_ONE = 0x0016,
        FUNCTION_KEY_TWO = 0x0017,
        FUNCTION_KEY_THREE = 0x0018,
        FUNCTION_KEY_FOUR = 0x0019,
        FUNCTION_KEY_FIVE = 0x001A,
        FUNCTION_KEY_SIX = 0x001B,
        FUNCTION_KEY_SEVEN = 0x001C,
        FUNCTION_KEY_EIGHT = 0x001D,
        FUNCTION_KEY_NINE = 0x001E,
        FUNCTION_KEY_TEN = 0x001F,
        FUNCTION_KEY_ELEVEN = 0x0020,
        FUNCTION_KEY_TWELVE = 0x0021,
        PRINT = 0x0022,
        SYS_REQUEST = 0x0023,
        SCROLL_LOCK = 0x0024,
        PAUSE = 0x0025,
        BREAK = 0x0026,
        LEFT_LOGO = 0x0027,
        RIGHT_LOGO = 0x0028,
        MENU = 0x0029,
    }
}

/// EFI_KEY_DESCRIPTOR
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct KeyDescriptor {
    pub key: Key,
    pub unicode: Char16,
    pub shifted_unicode: Char16,
    pub alt_gr_unicode: Char16,
    pub shifted_alt_gr_unicode: Char16,
    /// See [`Modifier`].
    pub modifier: u16,
    pub affected_attribute: KeyDescriptorAffectedAttribute,
}

// Compile-time ABI check.
const _: () = {
    assert!(size_of::<KeyDescriptor>() == 16);
    assert!(align_of::<KeyDescriptor>() == 1);
};

bitflags! {
    /// Bits of [`KeyDescriptor::affected_attribute`] (`EFI_AFFECTED_BY_*`).
    #[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
    #[repr(transparent)]
    pub struct KeyDescriptorAffectedAttribute: u16 {
        /// The key is affected by the standard shift modifiers.
        const STANDARD_SHIFT = 0x0001;
        /// The key is affected by caps lock.
        const CAPS_LOCK = 0x0002;
        /// The key is affected by num lock.
        const NUM_LOCK = 0x0004;
    }
}

/// `EFI_HII_TIME`
#[repr(C, packed)]
#[derive(Debug, Copy, Clone)]
pub struct HiiTime {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

// Compile-time ABI check.
const _: () = {
    assert!(size_of::<HiiTime>() == 3);
    assert!(align_of::<HiiTime>() == 1);
};

/// `EFI_HII_DATE`
#[repr(C, packed)]
#[derive(Debug, Copy, Clone)]
pub struct HiiDate {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

// Compile-time ABI check.
const _: () = {
    assert!(size_of::<HiiDate>() == 4);
    assert!(align_of::<HiiDate>() == 1);
};

/// `EFI_HII_REF`
#[repr(C, packed)]
#[derive(Debug, Copy, Clone)]
pub struct HiiRef {
    pub question_id: QuestionId,
    pub form_id: FormId,
    pub guid: Guid,
    pub string_id: StringId,
}

// Compile-time ABI check.
const _: () = {
    assert!(size_of::<HiiRef>() == 22);
    assert!(align_of::<HiiRef>() == 1);
};

/// `EFI_HII_FORM_PACKAGE_HDR`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiFormPackageHdr {
    // NOTE: UEFI spec incorrectly declares this a pointer.
    pub header: HiiPackageHeader,
}

// Compile-time ABI check.
const _: () = {
    assert!(size_of::<HiiFormPackageHdr>() == 4);
    assert!(align_of::<HiiFormPackageHdr>() == 1);
};

/// `EFI_HII_DEVICE_PATH_PACKAGE_HDR` (`EFI_HII_DEVICE_PATH_PACKAGE` in the
/// spec)
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiDevicePathPackageHdr {
    pub header: HiiPackageHeader,
    pub device_path: [DevicePathProtocol; 0],
}

// Compile-time ABI check.
const _: () = {
    assert!(size_of::<HiiDevicePathPackageHdr>() == 4);
    assert!(align_of::<HiiDevicePathPackageHdr>() == 1);
};

/// `EFI_HII_GUID_PACKAGE_HDR`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiGuidPackageHdr {
    pub header: HiiPackageHeader,
    /// Describes the format of the data that follows.
    pub guid: Guid,
    pub data: [u8; 0],
}

// Compile-time ABI check.
const _: () = {
    assert!(size_of::<HiiGuidPackageHdr>() == 20);
    assert!(align_of::<HiiGuidPackageHdr>() == 1);
};
