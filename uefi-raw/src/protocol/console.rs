// SPDX-License-Identifier: MIT OR Apache-2.0

pub mod serial;

use crate::{Boolean, Char16, Event, Guid, Handle, PhysicalAddress, Status, guid, newtype_enum};
use bitflags::bitflags;
use core::{ffi, ptr};

bitflags! {
    /// Absolute pointer device attributes.
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    pub struct AbsolutePointerModeAttributes: u32 {
        /// If set, this device supports an alternate button input.
        const SUPPORTS_ALT_ACTIVE = 1;

        /// If set, this device returns pressure data in
        /// [`AbsolutePointerStatus::current_z`].
        const SUPPORTS_PRESSURE_AS_Z = 2;
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct AbsolutePointerMode {
    pub absolute_min_x: u64,
    pub absolute_min_y: u64,
    pub absolute_min_z: u64,
    pub absolute_max_x: u64,
    pub absolute_max_y: u64,
    pub absolute_max_z: u64,
    pub attributes: AbsolutePointerModeAttributes,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct AbsolutePointerState {
    pub current_x: u64,
    pub current_y: u64,
    pub current_z: u64,
    /// See [`AbsolutePointerStateActiveButtons`].
    pub active_buttons: u32,
}

bitflags! {
    /// Bits of [`AbsolutePointerState::active_buttons`].
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    pub struct AbsolutePointerStateActiveButtons: u32 {
        /// The touch sensor is active (`EFI_ABSP_TouchActive`).
        const TOUCH_ACTIVE = 0x0000_0001;

        /// The alternate button input is active (`EFI_ABS_AltActive`).
        const ALT_ACTIVE = 0x0000_0002;
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct AbsolutePointerProtocol {
    pub reset: unsafe extern "efiapi" fn(this: *mut Self, extended_verification: Boolean) -> Status,
    pub get_state:
        unsafe extern "efiapi" fn(this: *mut Self, state: *mut AbsolutePointerState) -> Status,
    pub wait_for_input: Event,
    pub mode: *mut AbsolutePointerMode,
}

impl AbsolutePointerProtocol {
    pub const GUID: Guid = guid!("8d59d32b-c655-4ae9-9b15-f25904992a43");
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct InputKey {
    pub scan_code: ScanCode,
    pub unicode_char: Char16,
}

newtype_enum! {
    /// A keyboard scan code for [`InputKey::scan_code`] (UEFI 2.11, Appendix
    /// B.1).
    ///
    /// Codes `0x8000` to `0xFFFF` are reserved for OEM use. Therefore, this C
    /// enum is _not_ safe to model as a Rust enum (where the compiler must know
    /// about all variants at compile time).
    #[derive(Default)]
    pub enum ScanCode: u16 => {
        /// Null scan code, indicates that the Unicode character should be used.
        NULL = 0x0000,
        /// Move cursor up 1 row.
        UP = 0x0001,
        /// Move cursor down 1 row.
        DOWN = 0x0002,
        /// Move cursor right 1 column.
        RIGHT = 0x0003,
        /// Move cursor left 1 column.
        LEFT = 0x0004,
        HOME = 0x0005,
        END = 0x0006,
        INSERT = 0x0007,
        DELETE = 0x0008,
        PAGE_UP = 0x0009,
        PAGE_DOWN = 0x000A,
        FUNCTION_1 = 0x000B,
        FUNCTION_2 = 0x000C,
        FUNCTION_3 = 0x000D,
        FUNCTION_4 = 0x000E,
        FUNCTION_5 = 0x000F,
        FUNCTION_6 = 0x0010,
        FUNCTION_7 = 0x0011,
        FUNCTION_8 = 0x0012,
        FUNCTION_9 = 0x0013,
        FUNCTION_10 = 0x0014,
        FUNCTION_11 = 0x0015,
        FUNCTION_12 = 0x0016,
        ESCAPE = 0x0017,
        PAUSE = 0x0048,
        FUNCTION_13 = 0x0068,
        FUNCTION_14 = 0x0069,
        FUNCTION_15 = 0x006A,
        FUNCTION_16 = 0x006B,
        FUNCTION_17 = 0x006C,
        FUNCTION_18 = 0x006D,
        FUNCTION_19 = 0x006E,
        FUNCTION_20 = 0x006F,
        FUNCTION_21 = 0x0070,
        FUNCTION_22 = 0x0071,
        FUNCTION_23 = 0x0072,
        FUNCTION_24 = 0x0073,
        MUTE = 0x007F,
        VOLUME_UP = 0x0080,
        VOLUME_DOWN = 0x0081,
        BRIGHTNESS_UP = 0x0100,
        BRIGHTNESS_DOWN = 0x0101,
        SUSPEND = 0x0102,
        HIBERNATE = 0x0103,
        TOGGLE_DISPLAY = 0x0104,
        RECOVERY = 0x0105,
        EJECT = 0x0106,
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct SimpleTextInputProtocol {
    pub reset: unsafe extern "efiapi" fn(this: *mut Self, extended_verification: Boolean) -> Status,
    pub read_key_stroke: unsafe extern "efiapi" fn(this: *mut Self, key: *mut InputKey) -> Status,
    pub wait_for_key: Event,
}

impl SimpleTextInputProtocol {
    pub const GUID: Guid = guid!("387477c1-69c7-11d2-8e39-00a0c969723b");
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct KeyData {
    pub key: InputKey,
    pub key_state: KeyState,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct KeyState {
    pub key_shift_state: KeyShiftState,
    pub key_toggle_state: KeyToggleState,
}

bitflags! {
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    pub struct KeyShiftState: u32 {
        const VALID               = 0x8000_0000;
        const RIGHT_SHIFT         = 0x0000_0001;
        const LEFT_SHIFT          = 0x0000_0002;
        const RIGHT_CONTROL       = 0x0000_0004;
        const LEFT_CONTROL        = 0x0000_0008;
        const RIGHT_ALT           = 0x0000_0010;
        const LEFT_ALT            = 0x0000_0020;
        const RIGHT_LOGO          = 0x0000_0040;
        const LEFT_LOGO           = 0x0000_0080;
        const MENU_KEY            = 0x0000_0100;
        const SYS_REQ             = 0x0000_0200;
    }
}

bitflags! {
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    pub struct KeyToggleState: u8 {
        const SCROLL_LOCK_ACTIVE = 0x01;
        const NUM_LOCK_ACTIVE = 0x02;
        const CAPS_LOCK_ACTIVE = 0x04;
        const EXPOSED = 0x40;
        const VALID = 0x80;
    }
}

pub type KeyNotifyFn = unsafe extern "efiapi" fn(key_data: *const KeyData) -> Status;

#[derive(Debug)]
#[repr(C)]
pub struct SimpleTextInputExProtocol {
    pub reset: unsafe extern "efiapi" fn(this: *mut Self, extended_verification: Boolean) -> Status,
    pub read_key_stroke_ex: unsafe extern "efiapi" fn(this: *mut Self, key: *mut KeyData) -> Status,
    pub wait_for_key_ex: Event,
    pub set_state:
        unsafe extern "efiapi" fn(this: *mut Self, state: *const KeyToggleState) -> Status,
    pub register_key_notify: unsafe extern "efiapi" fn(
        this: *mut Self,
        key_data: *const KeyData,
        notification_fn: KeyNotifyFn,
        notify_handle: *mut *mut ffi::c_void,
    ) -> Status,
    pub unregister_key_notify:
        unsafe extern "efiapi" fn(this: *mut Self, notify_handle: *mut ffi::c_void) -> Status,
}

impl SimpleTextInputExProtocol {
    pub const GUID: Guid = guid!("dd9e7534-7762-4698-8c14-f58517a625aa");
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct SimpleTextOutputMode {
    pub max_mode: i32,
    pub mode: i32,
    pub attribute: i32,
    pub cursor_column: i32,
    pub cursor_row: i32,
    pub cursor_visible: Boolean,
}

#[derive(Debug)]
#[repr(C)]
pub struct SimpleTextOutputProtocol {
    pub reset: unsafe extern "efiapi" fn(this: *mut Self, extended: Boolean) -> Status,
    pub output_string: unsafe extern "efiapi" fn(this: *mut Self, string: *const Char16) -> Status,
    pub test_string: unsafe extern "efiapi" fn(this: *mut Self, string: *const Char16) -> Status,
    pub query_mode: unsafe extern "efiapi" fn(
        this: *const Self,
        mode: usize,
        columns: *mut usize,
        rows: *mut usize,
    ) -> Status,
    pub set_mode: unsafe extern "efiapi" fn(this: *mut Self, mode: usize) -> Status,
    pub set_attribute: unsafe extern "efiapi" fn(this: *mut Self, attribute: usize) -> Status,
    pub clear_screen: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
    pub set_cursor_position:
        unsafe extern "efiapi" fn(this: *mut Self, column: usize, row: usize) -> Status,
    pub enable_cursor: unsafe extern "efiapi" fn(this: *mut Self, visible: Boolean) -> Status,
    pub mode: *mut SimpleTextOutputMode,
}

impl SimpleTextOutputProtocol {
    pub const GUID: Guid = guid!("387477c2-69c7-11d2-8e39-00a0c969723b");
}

newtype_enum! {
    /// Foreground color of a text attribute (`EFI_BLACK` to `EFI_WHITE`).
    ///
    /// Bits 0..3 of the attribute passed to
    /// [`SimpleTextOutputProtocol::set_attribute`]. The full attribute is
    /// `foreground | background`, see [`SimpleTextOutputBackgroundColor`].
    pub enum SimpleTextOutputForegroundColor: usize => {
        BLACK = 0x00,
        BLUE = 0x01,
        GREEN = 0x02,
        CYAN = 0x03,
        RED = 0x04,
        MAGENTA = 0x05,
        BROWN = 0x06,
        LIGHTGRAY = 0x07,
        DARKGRAY = 0x08,
        LIGHTBLUE = 0x09,
        LIGHTGREEN = 0x0A,
        LIGHTCYAN = 0x0B,
        LIGHTRED = 0x0C,
        LIGHTMAGENTA = 0x0D,
        YELLOW = 0x0E,
        WHITE = 0x0F,
    }
}

impl SimpleTextOutputForegroundColor {
    /// `EFI_BRIGHT`: the bit that turns one of the first eight colors into its
    /// bright variant. Same value as [`Self::DARKGRAY`].
    pub const BRIGHT: Self = Self(0x08);
}

newtype_enum! {
    /// Background color of a text attribute (`EFI_BACKGROUND_*`).
    ///
    /// Bits 4..6 of the attribute passed to
    /// [`SimpleTextOutputProtocol::set_attribute`].
    pub enum SimpleTextOutputBackgroundColor: usize => {
        BLACK = 0x00,
        BLUE = 0x10,
        GREEN = 0x20,
        CYAN = 0x30,
        RED = 0x40,
        MAGENTA = 0x50,
        BROWN = 0x60,
        LIGHTGRAY = 0x70,
    }
}

newtype_enum! {
    /// Unicode drawing characters that every text output device must support
    /// (see [`SimpleTextOutputProtocol::output_string`]).
    pub enum SimpleTextOutputDrawingChar: Char16 => {
        BOXDRAW_HORIZONTAL = 0x2500,
        BOXDRAW_VERTICAL = 0x2502,
        BOXDRAW_DOWN_RIGHT = 0x250c,
        BOXDRAW_DOWN_LEFT = 0x2510,
        BOXDRAW_UP_RIGHT = 0x2514,
        BOXDRAW_UP_LEFT = 0x2518,
        BOXDRAW_VERTICAL_RIGHT = 0x251c,
        BOXDRAW_VERTICAL_LEFT = 0x2524,
        BOXDRAW_DOWN_HORIZONTAL = 0x252c,
        BOXDRAW_UP_HORIZONTAL = 0x2534,
        BOXDRAW_VERTICAL_HORIZONTAL = 0x253c,
        BOXDRAW_DOUBLE_HORIZONTAL = 0x2550,
        BOXDRAW_DOUBLE_VERTICAL = 0x2551,
        BOXDRAW_DOWN_RIGHT_DOUBLE = 0x2552,
        BOXDRAW_DOWN_DOUBLE_RIGHT = 0x2553,
        BOXDRAW_DOUBLE_DOWN_RIGHT = 0x2554,
        BOXDRAW_DOWN_LEFT_DOUBLE = 0x2555,
        BOXDRAW_DOWN_DOUBLE_LEFT = 0x2556,
        BOXDRAW_DOUBLE_DOWN_LEFT = 0x2557,
        BOXDRAW_UP_RIGHT_DOUBLE = 0x2558,
        BOXDRAW_UP_DOUBLE_RIGHT = 0x2559,
        BOXDRAW_DOUBLE_UP_RIGHT = 0x255a,
        BOXDRAW_UP_LEFT_DOUBLE = 0x255b,
        BOXDRAW_UP_DOUBLE_LEFT = 0x255c,
        BOXDRAW_DOUBLE_UP_LEFT = 0x255d,
        BOXDRAW_VERTICAL_RIGHT_DOUBLE = 0x255e,
        BOXDRAW_VERTICAL_DOUBLE_RIGHT = 0x255f,
        BOXDRAW_DOUBLE_VERTICAL_RIGHT = 0x2560,
        BOXDRAW_VERTICAL_LEFT_DOUBLE = 0x2561,
        BOXDRAW_VERTICAL_DOUBLE_LEFT = 0x2562,
        BOXDRAW_DOUBLE_VERTICAL_LEFT = 0x2563,
        BOXDRAW_DOWN_HORIZONTAL_DOUBLE = 0x2564,
        BOXDRAW_DOWN_DOUBLE_HORIZONTAL = 0x2565,
        BOXDRAW_DOUBLE_DOWN_HORIZONTAL = 0x2566,
        BOXDRAW_UP_HORIZONTAL_DOUBLE = 0x2567,
        BOXDRAW_UP_DOUBLE_HORIZONTAL = 0x2568,
        BOXDRAW_DOUBLE_UP_HORIZONTAL = 0x2569,
        BOXDRAW_VERTICAL_HORIZONTAL_DOUBLE = 0x256a,
        BOXDRAW_VERTICAL_DOUBLE_HORIZONTAL = 0x256b,
        BOXDRAW_DOUBLE_VERTICAL_HORIZONTAL = 0x256c,
        BLOCKELEMENT_FULL_BLOCK = 0x2588,
        BLOCKELEMENT_LIGHT_SHADE = 0x2591,
        GEOMETRICSHAPE_UP_TRIANGLE = 0x25b2,
        GEOMETRICSHAPE_RIGHT_TRIANGLE = 0x25ba,
        GEOMETRICSHAPE_DOWN_TRIANGLE = 0x25bc,
        GEOMETRICSHAPE_LEFT_TRIANGLE = 0x25c4,
        ARROW_UP = 0x2191,
        ARROW_DOWN = 0x2193,
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct SimplePointerMode {
    pub resolution_x: u64,
    pub resolution_y: u64,
    pub resolution_z: u64,
    pub left_button: Boolean,
    pub right_button: Boolean,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(C)]
pub struct SimplePointerState {
    pub relative_movement_x: i32,
    pub relative_movement_y: i32,
    pub relative_movement_z: i32,
    pub left_button: Boolean,
    pub right_button: Boolean,
}

#[derive(Debug)]
#[repr(C)]
pub struct SimplePointerProtocol {
    pub reset: unsafe extern "efiapi" fn(this: *mut Self, extended_verification: Boolean) -> Status,
    pub get_state:
        unsafe extern "efiapi" fn(this: *mut Self, state: *mut SimplePointerState) -> Status,
    pub wait_for_input: Event,
    pub mode: *mut SimplePointerMode,
}

impl SimplePointerProtocol {
    pub const GUID: Guid = guid!("31878c87-0b75-11d5-9a4f-0090273fc14d");
}

#[derive(Debug)]
#[repr(C)]
pub struct GraphicsOutputProtocol {
    pub query_mode: unsafe extern "efiapi" fn(
        *const Self,
        mode_number: u32,
        size_of_info: *mut usize,
        info: *mut *mut GraphicsOutputModeInformation,
    ) -> Status,
    pub set_mode: unsafe extern "efiapi" fn(*mut Self, mode_number: u32) -> Status,
    pub blt: unsafe extern "efiapi" fn(
        *mut Self,
        // Depending on `blt_operation`, this is an IN parameter (readable)
        // or an OUT parameter (writable).
        blt_buffer: *mut GraphicsOutputBltPixel,
        blt_operation: GraphicsOutputBltOperation,
        source_x: usize,
        source_y: usize,
        destination_x: usize,
        destination_y: usize,
        width: usize,
        height: usize,
        delta: usize,
    ) -> Status,
    pub mode: *mut GraphicsOutputProtocolMode,
}

impl GraphicsOutputProtocol {
    pub const GUID: Guid = guid!("9042a9de-23dc-4a38-96fb-7aded080516a");
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct GraphicsOutputProtocolMode {
    pub max_mode: u32,
    pub mode: u32,
    pub info: *mut GraphicsOutputModeInformation,
    pub size_of_info: usize,
    pub frame_buffer_base: PhysicalAddress,
    pub frame_buffer_size: usize,
}

impl Default for GraphicsOutputProtocolMode {
    fn default() -> Self {
        Self {
            max_mode: 0,
            mode: 0,
            info: ptr::null_mut(),
            size_of_info: 0,
            frame_buffer_base: 0,
            frame_buffer_size: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct GraphicsOutputModeInformation {
    pub version: u32,
    pub horizontal_resolution: u32,
    pub vertical_resolution: u32,
    pub pixel_format: GraphicsPixelFormat,
    pub pixel_information: PixelBitmask,
    pub pixels_per_scan_line: u32,
}

/// Bitmask used to indicate which bits of a pixel represent a given color.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct PixelBitmask {
    /// The bits indicating the red channel.
    pub red: u32,

    /// The bits indicating the green channel.
    pub green: u32,

    /// The bits indicating the blue channel.
    pub blue: u32,

    /// The reserved bits, which are ignored by the video hardware.
    pub reserved: u32,
}

newtype_enum! {
    #[derive(Default)]
    pub enum GraphicsPixelFormat: u32 => {
        PIXEL_RED_GREEN_BLUE_RESERVED_8_BIT_PER_COLOR = 0,
        PIXEL_BLUE_GREEN_RED_RESERVED_8_BIT_PER_COLOR = 1,
        PIXEL_BIT_MASK = 2,
        PIXEL_BLT_ONLY = 3,
        PIXEL_FORMAT_MAX = 4,
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash)]
#[repr(C)]
pub struct GraphicsOutputBltPixel {
    pub blue: u8,
    pub green: u8,
    pub red: u8,
    pub reserved: u8,
}

newtype_enum! {
    #[derive(Default)]
    pub enum GraphicsOutputBltOperation: u32 => {
        BLT_VIDEO_FILL = 0,
        BLT_VIDEO_TO_BLT_BUFFER = 1,
        BLT_BUFFER_TO_VIDEO = 2,
        BLT_VIDEO_TO_VIDEO = 3,
        GRAPHICS_OUTPUT_BLT_OPERATION_MAX = 4,
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct EdidDiscoveredProtocol {
    pub size_of_edid: u32,
    pub edid: *mut u8,
}

impl EdidDiscoveredProtocol {
    pub const GUID: Guid = guid!("1c0c34f6-d380-41fa-a049-8ad06c1a66aa");
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct EdidActiveProtocol {
    pub size_of_edid: u32,
    pub edid: *mut u8,
}

impl EdidActiveProtocol {
    pub const GUID: Guid = guid!("bd8c1056-9f36-44ec-92a8-a6337f817986");
}

bitflags! {
    /// Attributes associated with and EDID override.
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    pub struct EdidOverrideAttributes: u32 {
        const DONT_OVERRIDE = 0x0000_0001;
        const ENABLE_HOT_PLUG = 0x0000_0002;
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct EdidOverrideProtocol {
    pub get_edid: unsafe extern "efiapi" fn(
        this: *const Self,
        child_handle: *const Handle,
        attributes: *mut EdidOverrideAttributes,
        edid_size: *mut usize,
        edid: *mut *const u8,
    ) -> Status,
}

impl EdidOverrideProtocol {
    pub const GUID: Guid = guid!("48ecb431-fb72-45c0-a922-f458fe040bd5");
}
