// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::data_types::PhysicalAddress;
use crate::mem::memory_map::MemoryAttribute;
use crate::proto::unsafe_protocol;
use crate::{Result, StatusExt};
use core::ops::Range;
use uefi_raw::protocol::memory_protection::MemoryAttributeProtocol;

#[cfg(doc)]
use crate::Status;

/// Memory Attribute [`Protocol`] for Memory Protection.
///
/// Protocol for getting and setting memory protection attributes.
///
/// Corresponds to the C type `EFI_MEMORY_ATTRIBUTE_PROTOCOL`.
///
/// [`Protocol`]: uefi::proto::Protocol
#[repr(transparent)]
#[derive(Debug)]
#[unsafe_protocol(MemoryAttributeProtocol::GUID)]
pub struct MemoryProtection(MemoryAttributeProtocol);

impl MemoryProtection {
    /// Get the attributes of a memory region.
    ///
    /// The attribute mask this returns will only contain bits in the
    /// set of [`READ_PROTECT`], [`EXECUTE_PROTECT`], and [`READ_ONLY`].
    ///
    /// If the attributes are not consistent within the region,
    /// [`Status::NO_MAPPING`] is returned.
    ///
    /// Implementations typically require that the start and end of the memory
    /// region are aligned to the [UEFI page size].
    ///
    /// [`READ_PROTECT`]: MemoryAttribute::READ_PROTECT
    /// [`EXECUTE_PROTECT`]: MemoryAttribute::EXECUTE_PROTECT
    /// [`READ_ONLY`]: MemoryAttribute::READ_ONLY
    /// [UEFI page size]: uefi::boot::PAGE_SIZE
    pub fn get_memory_attributes(
        &self,
        byte_region: Range<PhysicalAddress>,
    ) -> Result<MemoryAttribute> {
        let mut attributes = MemoryAttribute::empty();
        let (base_address, length) = range_to_base_and_len(byte_region);
        // SAFETY: `self.0` is a valid protocol instance.
        unsafe {
            (self.0.get_memory_attributes)(&self.0, base_address, length, &mut attributes)
                .to_result_with_val(|| attributes)
        }
    }

    /// Set the attributes of a memory region.
    ///
    /// The valid attributes to set are [`READ_PROTECT`],
    /// [`EXECUTE_PROTECT`], and [`READ_ONLY`].
    ///
    /// Implementations typically require that the start and end of the memory
    /// region are aligned to the [UEFI page size].
    ///
    /// # Safety
    ///
    /// Setting attributes restricts how the memory region can be accessed.
    /// The caller must ensure that no code accesses the region in a way the
    /// new attributes forbid, for example by writing to it after setting
    /// [`READ_ONLY`], executing it after setting [`EXECUTE_PROTECT`], or
    /// accessing it at all after setting [`READ_PROTECT`]. This includes the
    /// code and data of the running image, such as its stack and heap.
    ///
    /// [`READ_PROTECT`]: MemoryAttribute::READ_PROTECT
    /// [`EXECUTE_PROTECT`]: MemoryAttribute::EXECUTE_PROTECT
    /// [`READ_ONLY`]: MemoryAttribute::READ_ONLY
    /// [UEFI page size]: uefi::boot::PAGE_SIZE
    pub unsafe fn set_memory_attributes(
        &mut self,
        byte_region: Range<PhysicalAddress>,
        attributes: MemoryAttribute,
    ) -> Result {
        let (base_address, length) = range_to_base_and_len(byte_region);
        // SAFETY: The caller upholds the safety contract of this function.
        unsafe {
            (self.0.set_memory_attributes)(&mut self.0, base_address, length, attributes)
                .to_result()
        }
    }

    /// Clear the attributes of a memory region.
    ///
    /// The valid attributes to clear are [`READ_PROTECT`],
    /// [`EXECUTE_PROTECT`], and [`READ_ONLY`].
    ///
    /// Implementations typically require that the start and end of the memory
    /// region are aligned to the [UEFI page size].
    ///
    /// # Safety
    ///
    /// Clearing attributes weakens the protection of the memory region, for
    /// example it makes data executable or read-only memory writable. The
    /// caller must ensure that no code relies on the protection of the region,
    /// such as firmware or images that expect their code to stay read-only or
    /// their data to stay non-executable.
    ///
    /// [`READ_PROTECT`]: MemoryAttribute::READ_PROTECT
    /// [`EXECUTE_PROTECT`]: MemoryAttribute::EXECUTE_PROTECT
    /// [`READ_ONLY`]: MemoryAttribute::READ_ONLY
    /// [UEFI page size]: uefi::boot::PAGE_SIZE
    pub unsafe fn clear_memory_attributes(
        &mut self,
        byte_region: Range<PhysicalAddress>,
        attributes: MemoryAttribute,
    ) -> Result {
        let (base_address, length) = range_to_base_and_len(byte_region);
        // SAFETY: The caller upholds the safety contract of this function.
        unsafe {
            (self.0.clear_memory_attributes)(&mut self.0, base_address, length, attributes)
                .to_result()
        }
    }
}

/// Convert a byte `Range` to `(base_address, length)`.
const fn range_to_base_and_len(r: Range<PhysicalAddress>) -> (PhysicalAddress, PhysicalAddress) {
    (r.start, r.end.checked_sub(r.start).unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_range_conversion() {
        assert_eq!(range_to_base_and_len(2..5), (2, 3));
    }
}
