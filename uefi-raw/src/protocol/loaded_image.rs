// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::protocol::device_path::DevicePathProtocol;
use crate::table::boot::MemoryType;
use crate::table::system::SystemTable;
use crate::{Boolean, Guid, Handle, Status, guid};
use core::ffi::c_void;

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct LoadedImageProtocol {
    pub revision: u32,
    pub parent_handle: Handle,
    pub system_table: *const SystemTable,

    // Source location of the image.
    pub device_handle: Handle,
    pub file_path: *const DevicePathProtocol,

    pub reserved: *const c_void,

    // Image load options.
    pub load_options_size: u32,
    pub load_options: *const c_void,

    // Location where image was loaded.
    pub image_base: *const c_void,
    pub image_size: u64,
    pub image_code_type: MemoryType,
    pub image_data_type: MemoryType,
    pub unload: Option<unsafe extern "efiapi" fn(image_handle: Handle) -> Status>,
}

impl LoadedImageProtocol {
    pub const GUID: Guid = guid!("5b1b31a1-9562-11d2-8e3f-00a0c969723b");

    /// Current value of the `revision` field.
    pub const REVISION: u32 = 0x1000;

    /// GUID of `EFI_LOADED_IMAGE_DEVICE_PATH_PROTOCOL`.
    ///
    /// Its interface is the [`DevicePathProtocol`] passed to `LoadImage()`, or
    /// null if the image was loaded from a buffer.
    pub const DEVICE_PATH_GUID: Guid = guid!("bc62157e-3e33-4fec-9920-2d3b36d750df");
}

/// Lists images whose loading was deferred for security reasons
/// (`EFI_DEFERRED_IMAGE_LOAD_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct DeferredImageLoadProtocol {
    /// Gets the deferred image at `image_index`. The caller must not free the
    /// device path, and may free the image only after `LoadImage()` succeeded.
    pub get_image_info: unsafe extern "efiapi" fn(
        this: *const Self,
        image_index: usize,
        image_device_path: *mut *const DevicePathProtocol,
        image: *mut *const c_void,
        image_size: *mut usize,
        boot_option: *mut Boolean,
    ) -> Status,
}

impl DeferredImageLoadProtocol {
    pub const GUID: Guid = guid!("15853d7c-3ddf-43e0-a1cb-ebf85b8f872c");
}
