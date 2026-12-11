// SPDX-License-Identifier: MIT OR Apache-2.0

//! PCI Hot Plug protocols. See PI 1.8 volume 5 sections 12.6 and 12.7.

use crate::protocol::device_path::DevicePathProtocol;
use crate::{Event, Guid, Handle, Status, guid, newtype_enum};
use bitflags::bitflags;
use core::ffi::c_void;

bitflags! {
    /// State of a hot plug controller (`EFI_HPC_STATE`).
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct HpcState: u16 {
        const INITIALIZED = 0x01;
        const ENABLED = 0x02;
    }
}

/// Location of a root hot plug controller (`EFI_HPC_LOCATION`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct HpcLocation {
    /// Device path of the hot plug controller.
    pub hpc_device_path: *const DevicePathProtocol,
    /// Device path of the hot plug bus that the controller controls.
    pub hpb_device_path: *const DevicePathProtocol,
}

newtype_enum! {
    /// Level at which resource padding applies
    /// (`EFI_HPC_PADDING_ATTRIBUTES`).
    pub enum HpcPaddingAttributes: u32 => {
        PCI_BUS = 0,
        PCI_ROOT_BRIDGE = 1,
    }
}

/// PCI Hot Plug Init protocol (`EFI_PCI_HOT_PLUG_INIT_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct PciHotPlugInitProtocol {
    /// The callee allocates `hpc_list`.
    pub get_root_hpc_list: unsafe extern "efiapi" fn(
        this: *const Self,
        hpc_count: *mut usize,
        hpc_list: *mut *mut HpcLocation,
    ) -> Status,
    /// If `event` is null, the call blocks until the initialization is
    /// complete.
    pub initialize_root_hpc: unsafe extern "efiapi" fn(
        this: *mut Self,
        hpc_device_path: *const DevicePathProtocol,
        hpc_pci_address: u64,
        event: Event,
        hpc_state: *mut HpcState,
    ) -> Status,
    /// The callee allocates `padding`, the caller frees it. It holds ACPI
    /// resource descriptors.
    pub get_resource_padding: unsafe extern "efiapi" fn(
        this: *const Self,
        hpc_device_path: *const DevicePathProtocol,
        hpc_pci_address: u64,
        hpc_state: *mut HpcState,
        padding: *mut *mut c_void,
        attributes: *mut HpcPaddingAttributes,
    ) -> Status,
}

impl PciHotPlugInitProtocol {
    pub const GUID: Guid = guid!("aa0e8bc1-dabc-46b0-a844-37b8169b2bea");
}

newtype_enum! {
    /// Operation requested from the PCI bus driver
    /// (`EFI_PCI_HOTPLUG_OPERATION`).
    pub enum PciHotPlugOperation: u32 => {
        ADD = 0,
        REMOVE = 1,
    }
}

/// PCI Hot Plug Request protocol (`EFI_PCI_HOTPLUG_REQUEST_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct PciHotPlugRequestProtocol {
    /// `remaining_device_path` may be null. `child_handle_buffer` is owned by
    /// the caller and may be null if `number_of_children` is 0.
    ///
    /// The spec passes `number_of_children` by value, but it is an output
    /// for [`PciHotPlugOperation::ADD`], so it is a pointer as in EDK2.
    pub notify: unsafe extern "efiapi" fn(
        this: *mut Self,
        operation: PciHotPlugOperation,
        controller: Handle,
        remaining_device_path: *const DevicePathProtocol,
        number_of_children: *mut u8,
        child_handle_buffer: *mut Handle,
    ) -> Status,
}

impl PciHotPlugRequestProtocol {
    pub const GUID: Guid = guid!("19cb87ab-2cb9-4665-8360-ddcf6054f79d");
}
