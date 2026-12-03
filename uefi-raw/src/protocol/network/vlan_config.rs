// SPDX-License-Identifier: MIT OR Apache-2.0

//! VLAN Configuration Protocol.
//!
//! This protocol manages IEEE 802.1Q VLAN devices on top of a physical
//! Ethernet device. It is defined in the UEFI Specification, Section 27.1.

use crate::{Guid, Status, guid};

#[derive(Debug)]
#[repr(C)]
pub struct VlanConfigProtocol {
    /// Creates a VLAN device or updates its configuration.
    ///
    /// `vlan_id` is 1 to 4094, or zero for untagged frames. `priority` is
    /// 0 to 7 and ignored if `vlan_id` is zero.
    pub set: unsafe extern "efiapi" fn(this: *mut Self, vlan_id: u16, priority: u8) -> Status,

    /// Finds the configuration of one VLAN, or of all VLANs if `vlan_id`
    /// is null.
    ///
    /// The driver allocates `entries`, which the caller must free.
    pub find: unsafe extern "efiapi" fn(
        this: *const Self,
        vlan_id: *const u16,
        number_of_vlan: *mut u16,
        entries: *mut *mut VlanFindData,
    ) -> Status,

    pub remove: unsafe extern "efiapi" fn(this: *mut Self, vlan_id: u16) -> Status,
}

impl VlanConfigProtocol {
    pub const GUID: Guid = guid!("9e23d768-d2f3-4366-9fc3-3a7aba864374");
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct VlanFindData {
    pub vlan_id: u16,
    pub priority: u8,
}

const _: () = assert!(size_of::<VlanFindData>() == 4);
