// SPDX-License-Identifier: MIT OR Apache-2.0

//! PCI Platform protocols. See PI 1.8 volume 5 section 11.6.

use super::host_bridge::{
    PciControllerResourceAllocationPhase, PciHostBridgeResourceAllocationPhase,
};
use super::root_bridge::PciRootBridgeIoProtocolPciAddress;
use crate::{Guid, Handle, Status, guid, newtype_enum};
use bitflags::bitflags;
use core::ffi::c_void;

bitflags! {
    /// Platform policy for PCI enumeration (`EFI_PCI_PLATFORM_POLICY`).
    ///
    /// The empty set is `EFI_RESERVE_NONE_IO_ALIAS`.
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct PciPlatformPolicy: u32 {
        const RESERVE_ISA_IO_ALIAS = 0x0001;
        const RESERVE_ISA_IO_NO_ALIAS = 0x0002;
        const RESERVE_VGA_IO_ALIAS = 0x0004;
        const RESERVE_VGA_IO_NO_ALIAS = 0x0008;
    }
}

newtype_enum! {
    /// Whether a platform hook runs before or after the host bridge driver
    /// is called (`EFI_PCI_EXECUTION_PHASE`).
    pub enum PciExecutionPhase: u32 => {
        BEFORE_PCI_HOST_BRIDGE = 0,
        AFTER_PCI_HOST_BRIDGE = 1,
        MAXIMUM = 2,
    }
}

impl PciExecutionPhase {
    pub const CHIPSET_ENTRY: Self = Self::BEFORE_PCI_HOST_BRIDGE;
    pub const CHIPSET_EXIT: Self = Self::AFTER_PCI_HOST_BRIDGE;
}

/// `EFI_PCI_CHIPSET_EXECUTION_PHASE`.
pub type PciChipsetExecutionPhase = PciExecutionPhase;

/// PCI Platform protocol (`EFI_PCI_PLATFORM_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct PciPlatformProtocol {
    pub platform_notify: unsafe extern "efiapi" fn(
        this: *const Self,
        host_bridge: Handle,
        phase: PciHostBridgeResourceAllocationPhase,
        exec_phase: PciExecutionPhase,
    ) -> Status,
    pub platform_prep_controller: unsafe extern "efiapi" fn(
        this: *const Self,
        host_bridge: Handle,
        root_bridge: Handle,
        pci_address: PciRootBridgeIoProtocolPciAddress,
        phase: PciControllerResourceAllocationPhase,
        exec_phase: PciExecutionPhase,
    ) -> Status,
    pub get_platform_policy:
        unsafe extern "efiapi" fn(this: *const Self, pci_policy: *mut PciPlatformPolicy) -> Status,
    /// The callee allocates `rom_image` with `AllocatePool()`, the caller
    /// frees it.
    pub get_pci_rom: unsafe extern "efiapi" fn(
        this: *const Self,
        pci_handle: Handle,
        rom_image: *mut *mut c_void,
        rom_size: *mut usize,
    ) -> Status,
}

impl PciPlatformProtocol {
    pub const GUID: Guid = guid!("07d75280-27d4-4d69-90d0-5643e238b341");

    /// GUID of the PCI Override protocol (`EFI_PCI_OVERRIDE_PROTOCOL`), which
    /// has the same layout as this protocol.
    pub const OVERRIDE_GUID: Guid = guid!("b5b35764-460c-4a06-99fc-77a17c1b5ceb");
}

/// Incompatible PCI Device Support protocol
/// (`EFI_INCOMPATIBLE_PCI_DEVICE_SUPPORT_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct IncompatiblePciDeviceSupportProtocol {
    /// IDs set to `usize::MAX` are ignored. The callee allocates
    /// `configuration`, the caller frees it. It is null for compatible
    /// devices.
    pub check_device: unsafe extern "efiapi" fn(
        this: *const Self,
        vendor_id: usize,
        device_id: usize,
        revision_id: usize,
        subsystem_vendor_id: usize,
        subsystem_device_id: usize,
        configuration: *mut *mut c_void,
    ) -> Status,
}

impl IncompatiblePciDeviceSupportProtocol {
    pub const GUID: Guid = guid!("eb23f55a-7863-4ac2-8d3d-956535de0375");
}
