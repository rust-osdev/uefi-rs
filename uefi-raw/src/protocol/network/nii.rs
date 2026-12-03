// SPDX-License-Identifier: MIT OR Apache-2.0

//! Network Interface Identifier protocol (NII). See UEFI 2.11 section 24.2.

use crate::{Boolean, Char8, Guid, guid, newtype_enum};

#[derive(Debug)]
#[repr(C)]
pub struct NetworkInterfaceIdentifierProtocol {
    pub revision: u64,
    /// Address of the `!PXE` structure, or zero if the interface is stopped.
    pub id: u64,
    /// Address of the unrelocated interface image. Zero for H/W UNDI.
    pub image_addr: u64,
    /// Size of the unrelocated interface image. Zero for H/W UNDI.
    pub image_size: u32,
    /// ASCII class identifier for DHCP option 60, not null-terminated.
    pub string_id: [Char8; 4],
    pub type_: NetworkInterfaceType,
    pub major_ver: u8,
    pub minor_ver: u8,
    pub ipv6_supported: Boolean,
    pub if_num: u16,
}

impl NetworkInterfaceIdentifierProtocol {
    /// `EFI_NETWORK_INTERFACE_IDENTIFIER_PROTOCOL_GUID_31`.
    pub const GUID: Guid = guid!("1aced566-76ed-4218-bc81-767f1f977a89");

    pub const REVISION: u64 = 0x00020000;
}

newtype_enum! {
    /// Type of the network interface (`EFI_NETWORK_INTERFACE_TYPE`).
    pub enum NetworkInterfaceType: u8 => {
        UNDI = 1,
    }
}

const _: () = {
    assert!(size_of::<NetworkInterfaceIdentifierProtocol>() == 40);
    assert!(align_of::<NetworkInterfaceIdentifierProtocol>() == 8);
};
