// SPDX-License-Identifier: MIT OR Apache-2.0

//! Bindings for HII Database Protocol

use super::{HiiHandle, HiiPackageHeader, HiiPackageListHeader, KeyDescriptor};
use crate::{Guid, Handle, Status, guid, newtype_enum};
use core::mem::offset_of;

/// EFI_HII_KEYBOARD_LAYOUT
#[derive(Debug)]
#[repr(C, packed)]
pub struct HiiKeyboardLayout {
    pub layout_length: u16,
    pub guid: Guid,
    pub layout_descriptor_string_offset: u32,
    pub descriptor_count: u8,
    pub descriptors: [KeyDescriptor; 0],
}

// Compile-time ABI check.
const _: () = {
    assert!(offset_of!(HiiKeyboardLayout, guid) == 2);
    assert!(offset_of!(HiiKeyboardLayout, layout_descriptor_string_offset) == 18);
    assert!(offset_of!(HiiKeyboardLayout, descriptor_count) == 22);
    assert!(offset_of!(HiiKeyboardLayout, descriptors) == 23);
};

/// `EFI_HII_KEYBOARD_PACKAGE_HDR`
#[derive(Clone, Copy, Debug)]
#[repr(C, packed)]
pub struct HiiKeyboardPackageHdr {
    pub header: HiiPackageHeader,
    pub layout_count: u16,
    /// `layout_count` [`HiiKeyboardLayout`]s follow. Each has its own size,
    /// given by [`HiiKeyboardLayout::layout_length`].
    pub layouts: [u8; 0],
}

// Compile-time ABI check.
const _: () = {
    assert!(size_of::<HiiKeyboardPackageHdr>() == 6);
    assert!(align_of::<HiiKeyboardPackageHdr>() == 1);
};

newtype_enum! {
    /// EFI_HII_DATABASE_NOTIFY_TYPE
    pub enum HiiDatabaseNotifyType: usize => {
        NEW_PACK = 1 << 0,
        REMOVE_PACK = 1 << 1,
        EXPORT_PACK = 1 << 2,
        ADD_PACK = 1 << 3,
    }
}

/// EFI_HII_DATABASE_NOTIFY
pub type HiiDatabaseNotifyFn = unsafe extern "efiapi" fn(
    package_type: u8,
    package_guid: *const Guid,
    package: *const HiiPackageHeader,
    handle: HiiHandle,
    notify_type: HiiDatabaseNotifyType,
) -> Status;

/// EFI_HII_DATABASE_PROTOCOL
#[derive(Debug)]
#[repr(C)]
pub struct HiiDatabaseProtocol {
    pub new_package_list: unsafe extern "efiapi" fn(
        this: *const Self,
        package_list: *const HiiPackageListHeader,
        driver_handle: Handle,
        handle: *mut HiiHandle,
    ) -> Status,
    pub remove_package_list:
        unsafe extern "efiapi" fn(this: *const Self, handle: HiiHandle) -> Status,
    pub update_package_list: unsafe extern "efiapi" fn(
        this: *const Self,
        handle: HiiHandle,
        package_list: *const HiiPackageListHeader,
    ) -> Status,
    pub list_package_lists: unsafe extern "efiapi" fn(
        this: *const Self,
        package_type: u8,
        package_guid: *const Guid,
        handle_buffer_length: *mut usize,
        handle: *mut HiiHandle,
    ) -> Status,
    pub export_package_lists: unsafe extern "efiapi" fn(
        this: *const Self,
        handle: HiiHandle,
        buffer_size: *mut usize,
        buffer: *mut HiiPackageListHeader,
    ) -> Status,
    pub register_package_notify: unsafe extern "efiapi" fn(
        this: *const Self,
        package_type: u8,
        package_guid: *const Guid,
        package_notify_fn: HiiDatabaseNotifyFn,
        notify_type: HiiDatabaseNotifyType,
        notify_handle: *mut Handle,
    ) -> Status,
    pub unregister_package_notify:
        unsafe extern "efiapi" fn(this: *const Self, notification_handle: Handle) -> Status,
    pub find_keyboard_layouts: unsafe extern "efiapi" fn(
        this: *const Self,
        key_guid_buffer_length: *mut u16,
        key_guid_buffer: *mut Guid,
    ) -> Status,
    pub get_keyboard_layout: unsafe extern "efiapi" fn(
        this: *const Self,
        key_guid: *const Guid,
        keyboard_layout_length: *mut u16,
        keyboard_layout: *mut HiiKeyboardLayout,
    ) -> Status,
    /// Sets the current keyboard layout and signals the
    /// [`event_group::HII_SET_KEYBOARD_LAYOUT`] event group.
    ///
    /// [`event_group::HII_SET_KEYBOARD_LAYOUT`]: crate::table::boot::event_group::HII_SET_KEYBOARD_LAYOUT
    pub set_keyboard_layout:
        unsafe extern "efiapi" fn(this: *const Self, key_guid: *const Guid) -> Status,
    pub get_package_list_handle: unsafe extern "efiapi" fn(
        this: *const Self,
        package_list_handle: HiiHandle,
        driver_handle: *mut Handle,
    ) -> Status,
}

impl HiiDatabaseProtocol {
    pub const GUID: Guid = guid!("ef9fc172-a1b2-4693-b327-6d32fc416042");
}
