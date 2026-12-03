// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::{Boolean, Event, Guid, Status, guid, newtype_enum};
use core::ffi::c_void;

/// Logical block address.
pub type Lba = u64;

/// Media information structure
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct BlockIoMedia {
    pub media_id: u32,
    pub removable_media: Boolean,
    pub media_present: Boolean,
    pub logical_partition: Boolean,
    pub read_only: Boolean,
    pub write_caching: Boolean,
    pub block_size: u32,
    pub io_align: u32,
    pub last_block: Lba,

    // Added in revision 2.
    pub lowest_aligned_lba: Lba,
    pub logical_blocks_per_physical_block: u32,

    // Added in revision 3.
    pub optimal_transfer_length_granularity: u32,
}

#[derive(Debug)]
#[repr(C)]
pub struct BlockIoProtocol {
    pub revision: u64,
    pub media: *mut BlockIoMedia,
    pub reset: unsafe extern "efiapi" fn(this: *mut Self, extended_verification: Boolean) -> Status,
    pub read_blocks: unsafe extern "efiapi" fn(
        this: *const Self,
        media_id: u32,
        lba: Lba,
        buffer_size: usize,
        buffer: *mut c_void,
    ) -> Status,
    pub write_blocks: unsafe extern "efiapi" fn(
        this: *mut Self,
        media_id: u32,
        lba: Lba,
        buffer_size: usize,
        buffer: *const c_void,
    ) -> Status,
    pub flush_blocks: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
}

impl BlockIoProtocol {
    pub const GUID: Guid = guid!("964e5b21-6459-11d2-8e39-00a0c969723b");

    // Revision 1 is only indirectly defined in the spec, but present in edk2.
    /// EFI_BLOCK_IO_PROTOCOL_REVISION
    pub const REVISION: u64 = 0x0001_0000;
    /// EFI_BLOCK_IO_PROTOCOL_REVISION2
    pub const REVISION_2: u64 = 0x0002_0001;
    /// EFI_BLOCK_IO_PROTOCOL_REVISION3
    pub const REVISION_3: u64 = (2 << 16) | 31;
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct BlockIo2Token {
    pub event: Event,
    pub transaction_status: Status,
}

#[derive(Debug)]
#[repr(C)]
pub struct BlockIo2Protocol {
    pub media: *mut BlockIoMedia,
    pub reset: unsafe extern "efiapi" fn(this: *mut Self, extended_verification: Boolean) -> Status,
    pub read_blocks_ex: unsafe extern "efiapi" fn(
        this: *const Self,
        media_id: u32,
        lba: Lba,
        token: *mut BlockIo2Token,
        buffer_size: usize,
        buffer: *mut c_void,
    ) -> Status,
    pub write_blocks_ex: unsafe extern "efiapi" fn(
        this: *mut Self,
        media_id: u32,
        lba: Lba,
        token: *mut BlockIo2Token,
        buffer_size: usize,
        buffer: *const c_void,
    ) -> Status,
    pub flush_blocks_ex:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut BlockIo2Token) -> Status,
}

impl BlockIo2Protocol {
    pub const GUID: Guid = guid!("a77b2472-e282-4e9f-a245-c2c0e27bbcc1");
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct EraseBlockToken {
    /// If null, blocking I/O is performed. Otherwise, non-blocking I/O is
    /// performed if supported, and the event is signaled when the erase
    /// request is completed.
    pub event: Event,
    pub transaction_status: Status,
}

/// Erase Block protocol (`EFI_ERASE_BLOCK_PROTOCOL`), see UEFI 2.11
/// section 13.12.
///
/// This optional protocol is installed on the same handle as the
/// [`BlockIoProtocol`] or [`BlockIo2Protocol`].
#[derive(Debug)]
#[repr(C)]
pub struct EraseBlockProtocol {
    pub revision: u64,
    /// Erase length granularity as a number of logical blocks.
    pub erase_length_granularity: u32,
    pub erase_blocks: unsafe extern "efiapi" fn(
        this: *mut Self,
        media_id: u32,
        lba: Lba,
        token: *mut EraseBlockToken,
        size: usize,
    ) -> Status,
}

impl EraseBlockProtocol {
    pub const GUID: Guid = guid!("95a9a93e-a86e-4926-aaef-9918e772d987");
    /// EFI_ERASE_BLOCK_PROTOCOL_REVISION
    pub const REVISION: u64 = (2 << 16) | 60;
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct BlockIoCryptoToken {
    pub event: Event,
    pub transaction_status: Status,
}

newtype_enum! {
    /// Crypto algorithm of an inline cryptographic interface
    /// (`EFI_BLOCK_IO_CRYPTO_ALGO_GUID_*`).
    ///
    /// The list is not exhaustive: further algorithms may be defined with
    /// their own GUIDs.
    pub enum BlockIoCryptoAlgorithm: Guid => {
        /// AES XTS as described in IEEE Std 1619-2007. The matching IV input
        /// is [`BlockIoCryptoIvInputAesXts`].
        AES_XTS = guid!("2f87ba6a-5c04-4385-a780-f3bf78a97bec"),

        /// AES CBC in the non-diffuser mode of Microsoft BitLocker. The
        /// matching IV input is [`BlockIoCryptoIvInputAesCbcMicrosoftBitlocker`].
        AES_CBC_MICROSOFT_BITLOCKER = guid!("689e4c62-70bf-4cf3-88bb-33b318268670"),
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BlockIoCryptoCapability {
    pub algorithm: BlockIoCryptoAlgorithm,
    /// Key size in bits.
    pub key_size: u64,
    /// Bit `j` set means that a crypto block size of `2^j` bytes is
    /// supported.
    pub crypto_block_size_bit_mask: u64,
}

/// Common header of the `crypto_iv_input` parameter of
/// [`BlockIoCryptoProtocol::read_extended`] and
/// [`BlockIoCryptoProtocol::write_extended`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BlockIoCryptoIvInput {
    /// Size of the entire IV input structure in bytes.
    pub input_size: u64,
}

/// IV input for [`BlockIoCryptoAlgorithm::AES_XTS`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BlockIoCryptoIvInputAesXts {
    pub header: BlockIoCryptoIvInput,
    pub crypto_block_number: u64,
    pub crypto_block_byte_size: u64,
}

/// IV input for [`BlockIoCryptoAlgorithm::AES_CBC_MICROSOFT_BITLOCKER`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BlockIoCryptoIvInputAesCbcMicrosoftBitlocker {
    pub header: BlockIoCryptoIvInput,
    pub crypto_block_byte_offset: u64,
    pub crypto_block_byte_size: u64,
}

/// Capabilities of an inline cryptographic interface.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BlockIoCryptoCapabilities {
    pub supported: Boolean,
    pub key_count: u64,
    pub capability_count: u64,
    /// Start of the array of supported capabilities.
    ///
    /// Note that this field is actually a variable-length array. The C
    /// definition declares one element, so its `sizeof` is larger than
    /// `size_of::<Self>()` by one [`BlockIoCryptoCapability`]. The caller
    /// provides a buffer with room for `capability_count` elements.
    pub capabilities: [BlockIoCryptoCapability; 0],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct BlockIoCryptoConfigurationTableEntry {
    /// Configuration table index, or [`BlockIoCryptoProtocol::INDEX_ANY`].
    pub index: u64,
    pub key_owner_guid: Guid,
    pub capability: BlockIoCryptoCapability,
    /// Key of `capability.key_size` bits.
    pub crypto_key: *const c_void,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BlockIoCryptoResponseConfigurationEntry {
    pub index: u64,
    pub key_owner_guid: Guid,
    pub capability: BlockIoCryptoCapability,
}

/// Inline Cryptographic Interface protocol (`EFI_BLOCK_IO_CRYPTO_PROTOCOL`),
/// see UEFI 2.11 section 13.11.
#[derive(Debug)]
#[repr(C)]
pub struct BlockIoCryptoProtocol {
    pub media: *mut BlockIoMedia,
    pub reset: unsafe extern "efiapi" fn(this: *mut Self, extended_verification: Boolean) -> Status,
    pub get_capabilities: unsafe extern "efiapi" fn(
        this: *const Self,
        capabilities: *mut BlockIoCryptoCapabilities,
    ) -> Status,
    pub set_configuration: unsafe extern "efiapi" fn(
        this: *mut Self,
        configuration_count: u64,
        configuration_table: *const BlockIoCryptoConfigurationTableEntry,
        resulting_table: *mut BlockIoCryptoResponseConfigurationEntry,
    ) -> Status,
    pub get_configuration: unsafe extern "efiapi" fn(
        this: *const Self,
        start_index: u64,
        configuration_count: u64,
        key_owner_guid: *const Guid,
        configuration_table: *mut BlockIoCryptoResponseConfigurationEntry,
    ) -> Status,
    pub read_extended: unsafe extern "efiapi" fn(
        this: *const Self,
        media_id: u32,
        lba: Lba,
        token: *mut BlockIoCryptoToken,
        buffer_size: u64,
        buffer: *mut c_void,
        index: *const u64,
        crypto_iv_input: *const c_void,
    ) -> Status,
    pub write_extended: unsafe extern "efiapi" fn(
        this: *mut Self,
        media_id: u32,
        lba: Lba,
        token: *mut BlockIoCryptoToken,
        buffer_size: u64,
        buffer: *const c_void,
        index: *const u64,
        crypto_iv_input: *const c_void,
    ) -> Status,
    pub flush_blocks:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut BlockIoCryptoToken) -> Status,
}

impl BlockIoCryptoProtocol {
    pub const GUID: Guid = guid!("a00490ba-3f1a-4b4c-ab90-4fa99726a1e8");
    /// Special configuration table index to use any available entry.
    pub const INDEX_ANY: u64 = 0xffff_ffff_ffff_ffff;
}

// Compile-time ABI checks, derived from the C definitions.
const _: () = {
    use core::mem::offset_of;

    assert!(size_of::<BlockIoCryptoCapability>() == 32);
    assert!(size_of::<BlockIoCryptoIvInputAesXts>() == 24);
    assert!(size_of::<BlockIoCryptoIvInputAesCbcMicrosoftBitlocker>() == 24);
    assert!(size_of::<BlockIoCryptoCapabilities>() == 24);
    assert!(offset_of!(BlockIoCryptoCapabilities, capabilities) == 24);
    assert!(offset_of!(BlockIoCryptoConfigurationTableEntry, crypto_key) == 56);
    assert!(size_of::<BlockIoCryptoResponseConfigurationEntry>() == 56);
};
