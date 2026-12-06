// SPDX-License-Identifier: MIT OR Apache-2.0

//! Partition information protocol.

use crate::proto::unsafe_protocol;
use uefi_raw::protocol::disk::PartitionInfoProtocol;

pub use uefi_raw::protocol::disk::{
    GptPartitionAttributes, GptPartitionEntry, GptPartitionType, MbrOsType, MbrPartitionRecord,
    PartitionInfoRevision, PartitionType,
};

/// Partition Info [`Protocol`].
///
/// Protocol for accessing partition information.
///
/// [`Protocol`]: uefi::proto::Protocol
#[derive(Debug)]
#[repr(transparent)]
#[unsafe_protocol(PartitionInfoProtocol::GUID)]
pub struct PartitionInfo(PartitionInfoProtocol);

impl PartitionInfo {
    /// Revision of the partition info protocol.
    #[must_use]
    pub const fn revision(&self) -> PartitionInfoRevision {
        self.0.revision
    }

    /// Type of partition.
    #[must_use]
    pub const fn partition_type(&self) -> PartitionType {
        self.0.partition_type
    }

    /// True if the partition is an EFI system partition.
    #[must_use]
    pub const fn is_system(&self) -> bool {
        self.0.system == 1
    }

    /// Get the MBR partition record. Returns None if the partition
    /// type is not MBR.
    #[must_use]
    pub fn mbr_partition_record(&self) -> Option<&MbrPartitionRecord> {
        if self.revision() != PartitionInfoRevision::PROTOCOL_REVISION {
            return None;
        }

        if self.partition_type() == PartitionType::MBR {
            // SAFETY: `partition_type` is MBR, so `mbr` is the active union field, and
            // `MbrPartitionRecord` has alignment 1.
            Some(unsafe { &self.0.record.mbr })
        } else {
            None
        }
    }

    /// Get the GPT partition entry. Returns None if the partition
    /// type is not GPT.
    #[must_use]
    pub fn gpt_partition_entry(&self) -> Option<&GptPartitionEntry> {
        if self.revision() != PartitionInfoRevision::PROTOCOL_REVISION {
            return None;
        }

        if self.partition_type() == PartitionType::GPT {
            // SAFETY: `partition_type` is GPT, so `gpt` is the active union field, and
            // `GptPartitionEntry` has alignment 1.
            Some(unsafe { &self.0.record.gpt })
        } else {
            None
        }
    }
}
