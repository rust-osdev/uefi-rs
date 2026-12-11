// SPDX-License-Identifier: MIT OR Apache-2.0

//! Super I/O and ISA host controller protocols.
//!
//! See PI 1.8 volume 5 chapters 13 and 14.

use crate::{Boolean, Guid, Status, guid};
use core::fmt::{self, Debug, Formatter};

/// Header of an ACPI small resource descriptor (`ACPI_SMALL_RESOURCE_HEADER`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct AcpiSmallResourceHeader {
    /// Bits 0..=2: length of the data after the header in bytes. Bits 3..=6:
    /// item name. Bit 7: type, always 0.
    pub byte: u8,
}

/// Header of an ACPI large resource descriptor (`ACPI_LARGE_RESOURCE_HEADER`).
///
/// The struct is packed to match the ACPI layout, although the PI spec does
/// not state it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C, packed)]
pub struct AcpiLargeResourceHeader {
    /// Bits 0..=6: item name. Bit 7: type, always 1.
    pub header: u8,
    /// Length of the data after the header in bytes.
    pub length: u16,
}

const _: () = assert!(size_of::<AcpiLargeResourceHeader>() == 3);

/// Pointer to an ACPI resource descriptor list (`ACPI_RESOURCE_HEADER_PTR`).
///
/// Bit 7 of the first byte selects the variant. The list ends with an end tag
/// descriptor.
#[derive(Clone, Copy)]
#[repr(C)]
pub union AcpiResourceHeaderPtr {
    pub small_header: *const AcpiSmallResourceHeader,
    pub large_header: *const AcpiLargeResourceHeader,
}

impl Debug for AcpiResourceHeaderPtr {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // This is a union type, so we can't access the internal data.
        f.debug_struct("AcpiResourceHeaderPtr").finish()
    }
}

const _: () = assert!(size_of::<AcpiResourceHeaderPtr>() == size_of::<usize>());

/// One read-modify-write operation of [`SioProtocol::modify`]
/// (`EFI_SIO_REGISTER_MODIFY`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct SioRegisterModify {
    /// Register number.
    pub register: u8,
    /// Mask that is ANDed with the current register value.
    pub and_mask: u8,
    /// Mask that is ORed into the result before it is written back.
    pub or_mask: u8,
}

/// Super I/O protocol (`EFI_SIO_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct SioProtocol {
    pub register_access: unsafe extern "efiapi" fn(
        this: *mut Self,
        write: Boolean,
        exit_cfg_mode: Boolean,
        register: u8,
        value: *mut u8,
    ) -> Status,
    pub get_resources: unsafe extern "efiapi" fn(
        this: *const Self,
        resource_list: *mut AcpiResourceHeaderPtr,
    ) -> Status,
    pub set_resources:
        unsafe extern "efiapi" fn(this: *mut Self, resource_list: AcpiResourceHeaderPtr) -> Status,
    pub possible_resources: unsafe extern "efiapi" fn(
        this: *const Self,
        resource_collection: *mut AcpiResourceHeaderPtr,
    ) -> Status,
    pub modify: unsafe extern "efiapi" fn(
        this: *mut Self,
        command: *const SioRegisterModify,
        number_of_commands: usize,
    ) -> Status,
}

impl SioProtocol {
    pub const GUID: Guid = guid!("215fdd18-bd50-4feb-890b-58ca0b4739e9");
}

/// Super I/O control protocol (`EFI_SIO_CONTROL_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct SioControlProtocol {
    /// Protocol version, 0 in PI 1.8.
    pub version: u32,
    pub enable_device: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
    pub disable_device: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
}

impl SioControlProtocol {
    pub const GUID: Guid = guid!("b91978df-9fc1-427d-bb05-4c828455ca27");
}

/// ISA host controller protocol (`EFI_ISA_HC_PROTOCOL`).
#[derive(Debug)]
#[repr(C)]
pub struct IsaHcProtocol {
    /// Protocol version, 0 in PI 1.8.
    pub version: u32,
    pub open_io_aperture: unsafe extern "efiapi" fn(
        this: *mut Self,
        io_address: u16,
        io_length: u16,
        io_aperture_handle: *mut u64,
    ) -> Status,
    pub close_io_aperture:
        unsafe extern "efiapi" fn(this: *mut Self, io_aperture_handle: u64) -> Status,
}

impl IsaHcProtocol {
    pub const GUID: Guid = guid!("bcdaf080-1bde-4e22-ae6a-43541e128ec4");
    pub const SERVICE_BINDING_GUID: Guid = guid!("fad7933a-6c21-4234-a434-0a8a0d2b0781");
}
