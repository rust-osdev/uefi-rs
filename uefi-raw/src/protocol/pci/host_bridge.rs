// SPDX-License-Identifier: MIT OR Apache-2.0

//! PCI Host Bridge Resource Allocation protocol. See PI 1.8 volume 5
//! section 10.8.

use super::root_bridge::PciRootBridgeIoProtocolPciAddress;
use crate::{Guid, Handle, Status, guid, newtype_enum};
use bitflags::bitflags;
use core::ffi::c_void;

newtype_enum! {
    /// Phase of the PCI enumeration
    /// (`EFI_PCI_HOST_BRIDGE_RESOURCE_ALLOCATION_PHASE`).
    pub enum PciHostBridgeResourceAllocationPhase: u32 => {
        BEGIN_ENUMERATION = 0,
        BEGIN_BUS_ALLOCATION = 1,
        END_BUS_ALLOCATION = 2,
        BEGIN_RESOURCE_ALLOCATION = 3,
        ALLOCATE_RESOURCES = 4,
        SET_RESOURCES = 5,
        FREE_RESOURCES = 6,
        END_RESOURCE_ALLOCATION = 7,
        END_ENUMERATION = 8,
        MAXIMUM = 9,
    }
}

newtype_enum! {
    /// Phase of the enumeration of a single PCI controller
    /// (`EFI_PCI_CONTROLLER_RESOURCE_ALLOCATION_PHASE`).
    pub enum PciControllerResourceAllocationPhase: u32 => {
        BEFORE_CHILD_BUS_ENUMERATION = 0,
        BEFORE_RESOURCE_COLLECTION = 1,
    }
}

bitflags! {
    /// Allocation attributes of a PCI root bridge
    /// (`EFI_PCI_HOST_BRIDGE_RESOURCE_ALLOCATION_ATTRIBUTES`).
    #[repr(transparent)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct PciHostBridgeResourceAllocationAttributes: u64 {
        /// Prefetchable and non-prefetchable memory share one window.
        const COMBINE_MEM_PMEM = 1;
        /// The root bridge supports 64-bit memory windows.
        const MEM64_DECODE = 2;
    }
}

newtype_enum! {
    /// Allocation status of a resource request
    /// (`EFI_RESOURCE_ALLOCATION_STATUS`).
    ///
    /// Returned in the Address Translation Offset field of the ACPI resource
    /// descriptors from
    /// [`PciHostBridgeResourceAllocationProtocol::get_proposed_resources`].
    pub enum ResourceAllocationStatus: u64 => {
        SATISFIED = 0,
        NOT_SATISFIED = u64::MAX,
    }
}

/// PCI Host Bridge Resource Allocation protocol
/// (`EFI_PCI_HOST_BRIDGE_RESOURCE_ALLOCATION_PROTOCOL`).
///
/// All `configuration` buffers are lists of ACPI QWORD Address Space
/// Descriptors, terminated by an End Tag descriptor.
#[derive(Debug)]
#[repr(C)]
pub struct PciHostBridgeResourceAllocationProtocol {
    pub notify_phase: unsafe extern "efiapi" fn(
        this: *mut Self,
        phase: PciHostBridgeResourceAllocationPhase,
    ) -> Status,
    pub get_next_root_bridge:
        unsafe extern "efiapi" fn(this: *const Self, root_bridge_handle: *mut Handle) -> Status,
    pub get_alloc_attributes: unsafe extern "efiapi" fn(
        this: *const Self,
        root_bridge_handle: Handle,
        attributes: *mut PciHostBridgeResourceAllocationAttributes,
    ) -> Status,
    /// The callee allocates `configuration`.
    pub start_bus_enumeration: unsafe extern "efiapi" fn(
        this: *mut Self,
        root_bridge_handle: Handle,
        configuration: *mut *mut c_void,
    ) -> Status,
    pub set_bus_numbers: unsafe extern "efiapi" fn(
        this: *mut Self,
        root_bridge_handle: Handle,
        configuration: *const c_void,
    ) -> Status,
    pub submit_resources: unsafe extern "efiapi" fn(
        this: *mut Self,
        root_bridge_handle: Handle,
        configuration: *const c_void,
    ) -> Status,
    /// The callee allocates `configuration`, the caller frees it.
    pub get_proposed_resources: unsafe extern "efiapi" fn(
        this: *const Self,
        root_bridge_handle: Handle,
        configuration: *mut *mut c_void,
    ) -> Status,
    pub preprocess_controller: unsafe extern "efiapi" fn(
        this: *mut Self,
        root_bridge_handle: Handle,
        pci_address: PciRootBridgeIoProtocolPciAddress,
        phase: PciControllerResourceAllocationPhase,
    ) -> Status,
}

impl PciHostBridgeResourceAllocationProtocol {
    pub const GUID: Guid = guid!("cf8034be-6768-4d8b-b739-7cce683a9fbe");

    /// Protocol with a null interface on the host bridge handle that signals
    /// the end of PCI enumeration (`EFI_PCI_ENUMERATION_COMPLETE_GUID`).
    ///
    /// See PI 1.8 volume 5 section 10.9.
    pub const ENUMERATION_COMPLETE_GUID: Guid = guid!("30cfe3e7-3de1-4586-be20-deaba1b3b793");
}
