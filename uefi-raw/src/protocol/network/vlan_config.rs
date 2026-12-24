// SPDX-License-Identifier: MIT OR Apache-2.0

//! VLAN configuration protocol. See UEFI 2.11 section 27.1.

use crate::{Guid, Status, guid};

#[derive(Debug)]
#[repr(C)]
pub struct VlanConfigProtocol {
    /// A `vlan_id` of zero means untagged frames and ignores `priority`.
    pub set: unsafe extern "efiapi" fn(this: *mut Self, vlan_id: u16, priority: u8) -> Status,

    /// If `vlan_id` is null, finds all VLANs. The caller must free `entries`.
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
