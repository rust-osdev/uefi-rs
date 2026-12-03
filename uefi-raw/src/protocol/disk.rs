// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::{Char16, Event, Guid, Status, guid, newtype_enum};
use bitflags::bitflags;
use core::ffi::c_void;
use core::fmt::{self, Debug, Formatter};

#[derive(Debug)]
#[repr(C)]
pub struct DiskIoProtocol {
    pub revision: u64,
    pub read_disk: unsafe extern "efiapi" fn(
        this: *const Self,
        media_id: u32,
        offset: u64,
        buffer_size: usize,
        buffer: *mut c_void,
    ) -> Status,
    pub write_disk: unsafe extern "efiapi" fn(
        this: *mut Self,
        media_id: u32,
        offset: u64,
        buffer_size: usize,
        buffer: *const c_void,
    ) -> Status,
}

impl DiskIoProtocol {
    pub const GUID: Guid = guid!("ce345171-ba0b-11d2-8e4f-00a0c969723b");
    pub const REVISION: u64 = 0x00010000;
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct DiskIo2Token {
    pub event: Event,
    pub transaction_status: Status,
}

#[derive(Debug)]
#[repr(C)]
pub struct DiskIo2Protocol {
    pub revision: u64,
    pub cancel: unsafe extern "efiapi" fn(this: *mut Self) -> Status,
    pub read_disk_ex: unsafe extern "efiapi" fn(
        this: *const Self,
        media_id: u32,
        offset: u64,
        token: *mut DiskIo2Token,
        buffer_size: usize,
        buffer: *mut c_void,
    ) -> Status,
    pub write_disk_ex: unsafe extern "efiapi" fn(
        this: *mut Self,
        media_id: u32,
        offset: u64,
        token: *mut DiskIo2Token,
        buffer_size: usize,
        buffer: *const c_void,
    ) -> Status,
    pub flush_disk_ex:
        unsafe extern "efiapi" fn(this: *mut Self, token: *mut DiskIo2Token) -> Status,
}

impl DiskIo2Protocol {
    pub const GUID: Guid = guid!("151c8eae-7f2c-472c-9e54-9828194f6a88");
    pub const REVISION: u64 = 0x00020000;
}

/// DiskInfo protocol (EFI_DISK_INFO_PROTOCOL)
///
/// See: UEFI Platform Initialization Specification
#[derive(Debug)]
#[repr(C)]
pub struct DiskInfoProtocol {
    pub interface: Guid,
    pub inquiry: unsafe extern "efiapi" fn(
        this: *const Self,
        inquiry_data: *mut c_void,
        inquiry_data_size: *mut u32,
    ) -> Status,
    pub identify: unsafe extern "efiapi" fn(
        this: *const Self,
        identify_data: *mut c_void,
        identify_data_size: *mut u32,
    ) -> Status,
    pub sense_data: unsafe extern "efiapi" fn(
        this: *const Self,
        sense_data: *mut c_void,
        sense_data_size: *mut u32,
        sense_data_number: *mut u8,
    ) -> Status,
    pub which_ide: unsafe extern "efiapi" fn(
        this: *const Self,
        ide_channel: *mut u32,
        ide_device: *mut u32,
    ) -> Status,
}

impl DiskInfoProtocol {
    pub const GUID: Guid = guid!("d432a67f-14dc-484b-b3bb-3f0291849327");

    pub const IDE_INTERFACE_GUID: Guid = guid!("5e948fe3-26d3-42b5-af17-610287188dec");
    pub const UFS_INTERFACE_GUID: Guid = guid!("4b3029cc-6b98-47fb-bc96-76dcb80441f0");
    pub const USB_INTERFACE_GUID: Guid = guid!("cb871572-c11a-47b5-b492-675eafa77727");
    pub const AHCI_INTERFACE_GUID: Guid = guid!("9e498932-4abc-45af-a34d-0247787be7c6");
    pub const NVME_INTERFACE_GUID: Guid = guid!("3ab14680-5d3f-4a4d-bcdc-cc380018c7f7");
    pub const SCSI_INTERFACE_GUID: Guid = guid!("08f74baa-ea36-41d9-9521-21a70f8780bc");
    pub const SD_MMC_INTERFACE_GUID: Guid = guid!("8deec992-d39c-4a5c-ab6b-986e14242b9d");
}

newtype_enum! {
    /// MBR OS type.
    ///
    /// Only two values are defined in the UEFI specification; other
    /// values are used by legacy operating systems.
    pub enum MbrOsType: u8 => {
        /// A fake partition covering the entire disk.
        GPT_PROTECTIVE = 0xee,

        /// UEFI system partition.
        UEFI_SYSTEM_PARTITION = 0xef,
    }
}

/// Legacy MBR Partition Record (`MBR_PARTITION_RECORD`).
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct MbrPartitionRecord {
    /// If `0x80`, this is the bootable legacy partition.
    pub boot_indicator: u8,

    /// Start of the partition in CHS address format.
    pub starting_chs: [u8; 3],

    /// Type of partition.
    pub os_type: MbrOsType,

    /// End of the partition in CHS address format.
    pub ending_chs: [u8; 3],

    /// Starting LBA of the partition on the disk.
    pub starting_lba: u32,

    /// Size of the partition in LBA units of logical blocks.
    pub size_in_lba: u32,
}

impl MbrPartitionRecord {
    /// True if the partition is a bootable legacy partition.
    #[must_use]
    pub const fn is_bootable(&self) -> bool {
        self.boot_indicator == 0x80
    }
}

/// Legacy Master Boot Record (`MASTER_BOOT_RECORD`), see UEFI 2.11 section
/// 5.2.1.
///
/// It is located at LBA 0 of a disk with the MBR disk layout. A GPT disk has
/// a protective MBR with the same layout there. The rest of the block after
/// the MBR is reserved.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct MasterBootRecord {
    /// x86 code used on a non-UEFI system. UEFI firmware does not execute it.
    ///
    /// The spec's Legacy MBR table gives a length of 424 bytes, but the next
    /// field starts at byte offset 440, as in EDK2.
    pub boot_code: [u8; 440],
    /// Disk signature written by the OS, never by the firmware.
    pub unique_mbr_disk_signature: u32,
    /// Must not be used by UEFI firmware.
    pub unknown: u16,
    pub partition_record: [MbrPartitionRecord; 4],
    /// Must be [`MasterBootRecord::SIGNATURE`].
    pub signature: u16,
}

impl MasterBootRecord {
    pub const SIGNATURE: u16 = 0xaa55;
}

newtype_enum! {
    /// GUID that defines the type of partition. Only three values are
    /// defined in the UEFI specification; OS vendors define their own
    /// Partition Type GUIDs.
    pub enum GptPartitionType: Guid => {
        /// Indicates a partition entry is unused.
        UNUSED_ENTRY = guid!("00000000-0000-0000-0000-000000000000"),

        /// EFI System Partition.
        EFI_SYSTEM_PARTITION = guid!("c12a7328-f81f-11d2-ba4b-00a0c93ec93b"),

        /// Partition containing a legacy MBR.
        LEGACY_MBR = guid!("024dee41-33e7-11d3-9d69-0008c781f39f"),
    }
}

bitflags! {
    /// Attributes describing a GPT partition.
    ///
    /// * Bit 0: [`REQUIRED_PARTITION`][Self::REQUIRED_PARTITION]
    /// * Bit 1: [`NO_BLOCK_IO_PROTOCOL`][Self::NO_BLOCK_IO_PROTOCOL]
    /// * Bit 2: [`LEGACY_BIOS_BOOTABLE`][Self::LEGACY_BIOS_BOOTABLE]
    /// * Bits `3..=47`: reserved for future use and must be zero.
    /// * Bits `48..=63`: See
    /// [`type_specific_bits`][Self::type_specific_bits] and
    /// [`RESERVED_FOR_PARTITION_TYPE`][Self::RESERVED_FOR_PARTITION_TYPE].
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
    #[repr(transparent)]
    pub struct GptPartitionAttributes: u64 {
        /// Bit: Partition is required for the platform to function.
        const REQUIRED_PARTITION = 1;

        /// Bit: No [`BlockIoProtocol`] will be created for this partition.
        ///
        /// [`BlockIoProtocol`]: super::block::BlockIoProtocol
        const NO_BLOCK_IO_PROTOCOL = 1 << 1;

        /// Bit: Indicates that special software on a legacy BIOS system may
        /// treat this partition as bootable. UEFI boot managers must
        /// ignore the partition.
        const LEGACY_BIOS_BOOTABLE = 1 << 2;

        /// Mask for bits `48..=63`. The meaning of these bits depends
        /// on the partition type.
        const RESERVED_FOR_PARTITION_TYPE = 0xffff_0000_0000_0000;

        /// The meaning of this bit depends on the partition type.
        const TYPE_SPECIFIC_BIT_0 = 1 << 48;

        /// The meaning of this bit depends on the partition type.
        const TYPE_SPECIFIC_BIT_1 = 1 << 49;

        /// The meaning of this bit depends on the partition type.
        const TYPE_SPECIFIC_BIT_2 = 1 << 50;

        /// The meaning of this bit depends on the partition type.
        const TYPE_SPECIFIC_BIT_3 = 1 << 51;

        /// The meaning of this bit depends on the partition type.
        const TYPE_SPECIFIC_BIT_4 = 1 << 52;

        /// The meaning of this bit depends on the partition type.
        const TYPE_SPECIFIC_BIT_5 = 1 << 53;

        /// The meaning of this bit depends on the partition type.
        const TYPE_SPECIFIC_BIT_6 = 1 << 54;

        /// The meaning of this bit depends on the partition type.
        const TYPE_SPECIFIC_BIT_7 = 1 << 55;

        /// The meaning of this bit depends on the partition type.
        const TYPE_SPECIFIC_BIT_8 = 1 << 56;

        /// The meaning of this bit depends on the partition type.
        const TYPE_SPECIFIC_BIT_9 = 1 << 57;

        /// The meaning of this bit depends on the partition type.
        const TYPE_SPECIFIC_BIT_10 = 1 << 58;

        /// The meaning of this bit depends on the partition type.
        const TYPE_SPECIFIC_BIT_11 = 1 << 59;

        /// The meaning of this bit depends on the partition type.
        const TYPE_SPECIFIC_BIT_12 = 1 << 60;

        /// The meaning of this bit depends on the partition type.
        const TYPE_SPECIFIC_BIT_13 = 1 << 61;

        /// The meaning of this bit depends on the partition type.
        const TYPE_SPECIFIC_BIT_14 = 1 << 62;

        /// The meaning of this bit depends on the partition type.
        const TYPE_SPECIFIC_BIT_15 = 1 << 63;
    }
}

impl GptPartitionAttributes {
    /// Get bits `48..=63` as a [`u16`]. The meaning of these bits depends
    /// on the partition's type (see [`GptPartitionEntry::partition_type_guid`]).
    #[must_use]
    pub const fn type_specific_bits(&self) -> u16 {
        (self.0.bits() >> 48) as u16
    }
}

/// GPT/EFI Partition Entry (`EFI_PARTITION_ENTRY`).
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GptPartitionEntry {
    /// GUID that defines the type of this Partition. A value of zero
    /// indicates that this partition entry is unused.
    pub partition_type_guid: GptPartitionType,

    /// GUID that is unique for every partition entry.
    pub unique_partition_guid: Guid,

    /// Starting LBA of the partition.
    pub starting_lba: u64,

    /// Ending LBA of the partition.
    pub ending_lba: u64,

    /// All attribute bits of the partition.
    pub attributes: GptPartitionAttributes,

    /// Null-terminated string containing a human-readable name of the
    /// partition.
    pub partition_name: [Char16; 36],
}

impl GptPartitionEntry {
    /// Get the number of blocks in the partition. Returns `None` if the
    /// end block is before the start block, or if the number doesn't
    /// fit in a `u64`.
    #[must_use]
    pub fn num_blocks(&self) -> Option<u64> {
        self.ending_lba
            .checked_sub(self.starting_lba)?
            .checked_add(1)
    }
}

/// GPT Header (`EFI_PARTITION_TABLE_HEADER`), see UEFI 2.11 section 5.3.2.
///
/// The primary GPT Header is located at LBA 1, the backup at the last LBA of
/// the disk. The rest of the block after the header is reserved and must be
/// zero.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C, packed)]
pub struct GptHeader {
    /// Must be [`GptHeader::SIGNATURE`].
    pub signature: u64,
    /// Must be [`GptHeader::REVISION`].
    pub revision: u32,
    /// Size of the header in bytes, at least 92 and at most the block size.
    pub header_size: u32,
    /// CRC32 of the first `header_size` bytes, computed with this field set
    /// to zero.
    pub header_crc32: u32,
    pub reserved: u32,
    /// LBA of this header.
    pub my_lba: u64,
    /// LBA of the other GPT Header.
    pub alternate_lba: u64,
    pub first_usable_lba: u64,
    pub last_usable_lba: u64,
    pub disk_guid: Guid,
    /// Starting LBA of the GPT Partition Entry Array.
    pub partition_entry_lba: u64,
    pub number_of_partition_entries: u32,
    /// Size of each partition entry in bytes, `128 * 2^n` with `n >= 0`.
    pub size_of_partition_entry: u32,
    pub partition_entry_array_crc32: u32,
}

impl GptHeader {
    /// `EFI PART` in ASCII.
    pub const SIGNATURE: u64 = 0x5452_4150_2049_4645;
    pub const REVISION: u32 = 0x0001_0000;
}

newtype_enum! {
    /// Partition type reported by [`PartitionInfoProtocol`].
    pub enum PartitionType: u32 => {
        /// Partition is not MBR or GPT.
        OTHER = 0x00,
        /// MBR partition.
        MBR = 0x01,
        /// GPT partition.
        GPT = 0x02,
    }
}

/// Union payload of [`PartitionInfoProtocol`].
#[repr(C)]
#[derive(Clone, Copy)]
pub union PartitionInfoRecord {
    /// Legacy MBR partition entry (valid when `partition_type == PartitionType::MBR`).
    pub mbr: MbrPartitionRecord,
    /// GPT partition entry (valid when `partition_type == PartitionType::GPT`).
    pub gpt: GptPartitionEntry,
}

impl Debug for PartitionInfoRecord {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("PartitionInfoRecord").finish()
    }
}

newtype_enum! {
    /// Partition info protocol revision.
    pub enum PartitionInfoRevision: u32 => {
        /// Revision of `EFI_PARTITION_INFO_PROTOCOL_REVISION`.
        PROTOCOL_REVISION = 0x0001000,
    }
}

/// Partition Info Protocol (`EFI_PARTITION_INFO_PROTOCOL`) per UEFI Specification Section 13.18.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug)]
pub struct PartitionInfoProtocol {
    /// Revision of the partition info protocol.
    pub revision: PartitionInfoRevision,

    /// Type of partition.
    pub partition_type: PartitionType,

    /// `1` if the partition is an EFI system partition, `0` otherwise.
    pub system: u8,

    /// Reserved bytes; must be zero.
    pub reserved: [u8; 7],

    /// Partition entry union (`mbr` or `gpt`).
    pub record: PartitionInfoRecord,
}

impl PartitionInfoProtocol {
    pub const GUID: Guid = guid!("8cf2f62c-bc9b-4821-808d-ec9ec421a1a0");
    pub const REVISION: PartitionInfoRevision = PartitionInfoRevision::PROTOCOL_REVISION;
}

// Compile-time ABI checks verified against EDK2 MdePkg/Include/Protocol/PartitionInfo.h.
const _: () = {
    use core::mem::offset_of;

    assert!(size_of::<MbrPartitionRecord>() == 16);
    assert!(align_of::<MbrPartitionRecord>() == 1);
    assert!(size_of::<MasterBootRecord>() == 512);
    assert!(offset_of!(MasterBootRecord, unique_mbr_disk_signature) == 440);
    assert!(offset_of!(MasterBootRecord, partition_record) == 446);
    assert!(size_of::<GptPartitionEntry>() == 128);
    assert!(align_of::<GptPartitionEntry>() == 1);
    assert!(size_of::<GptHeader>() == 92);
    assert!(align_of::<GptHeader>() == 1);
    assert!(size_of::<PartitionInfoProtocol>() == 144);
    assert!(align_of::<PartitionInfoProtocol>() == 1);
    assert!(offset_of!(PartitionInfoProtocol, record) == 16);
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_partition_attributes() {
        let attr: GptPartitionAttributes =
            GptPartitionAttributes::from_bits_retain(0xabcd_0000_0000_0007);
        assert_eq!(attr.type_specific_bits(), 0xabcd);
    }

    /// Check that the type-specific bit constants cover exactly the
    /// reserved range, bits 48 to 63.
    #[test]
    fn test_type_specific_bits() {
        let all = GptPartitionAttributes::TYPE_SPECIFIC_BIT_0
            | GptPartitionAttributes::TYPE_SPECIFIC_BIT_1
            | GptPartitionAttributes::TYPE_SPECIFIC_BIT_2
            | GptPartitionAttributes::TYPE_SPECIFIC_BIT_3
            | GptPartitionAttributes::TYPE_SPECIFIC_BIT_4
            | GptPartitionAttributes::TYPE_SPECIFIC_BIT_5
            | GptPartitionAttributes::TYPE_SPECIFIC_BIT_6
            | GptPartitionAttributes::TYPE_SPECIFIC_BIT_7
            | GptPartitionAttributes::TYPE_SPECIFIC_BIT_8
            | GptPartitionAttributes::TYPE_SPECIFIC_BIT_9
            | GptPartitionAttributes::TYPE_SPECIFIC_BIT_10
            | GptPartitionAttributes::TYPE_SPECIFIC_BIT_11
            | GptPartitionAttributes::TYPE_SPECIFIC_BIT_12
            | GptPartitionAttributes::TYPE_SPECIFIC_BIT_13
            | GptPartitionAttributes::TYPE_SPECIFIC_BIT_14
            | GptPartitionAttributes::TYPE_SPECIFIC_BIT_15;
        assert_eq!(all, GptPartitionAttributes::RESERVED_FOR_PARTITION_TYPE);
    }
}
