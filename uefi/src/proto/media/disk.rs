// SPDX-License-Identifier: MIT OR Apache-2.0

//! Disk I/O protocols [`DiskIo`] and [`DiskIo2`].

use crate::proto::unsafe_protocol;
use crate::util::opt_nonnull_to_ptr;
use crate::{Event, Result, Status, StatusExt};
use core::ptr::NonNull;
use uefi_raw::protocol::disk::{DiskIo2Protocol, DiskIoProtocol};

/// Disk I/O [`Protocol`].
///
/// This protocol is used to abstract the block accesses of the block I/O
/// protocol to a more general offset-length protocol. Firmware is
/// responsible for adding this protocol to any block I/O interface that
/// appears in the system that does not already have a disk I/O protocol.
///
/// [`Protocol`]: uefi::proto::Protocol
#[derive(Debug)]
#[repr(transparent)]
#[unsafe_protocol(DiskIoProtocol::GUID)]
pub struct DiskIo(DiskIoProtocol);

impl DiskIo {
    /// Reads bytes from the disk device.
    ///
    /// # Arguments
    /// * `media_id` - ID of the medium to be read.
    /// * `offset` - Starting byte offset on the logical block I/O device to read from.
    /// * `buffer` - Pointer to a buffer to read into.
    ///
    /// # Errors
    /// * [`Status::INVALID_PARAMETER`] The read request contains device addresses that are not valid for the device.
    /// * [`Status::DEVICE_ERROR`]      The device reported an error while performing the read operation.
    /// * [`Status::NO_MEDIA`]          There is no medium in the device.
    /// * [`Status::MEDIA_CHANGED`]     `media_id` is not for the current medium.
    pub fn read_disk(&self, media_id: u32, offset: u64, buffer: &mut [u8]) -> Result {
        // SAFETY: `self.0` is a valid protocol instance, and `buffer` is valid for
        // writes of `buffer.len()` bytes.
        unsafe {
            (self.0.read_disk)(
                &self.0,
                media_id,
                offset,
                buffer.len(),
                buffer.as_mut_ptr().cast(),
            )
        }
        .to_result()
    }

    /// Writes bytes to the disk device.
    ///
    /// # Arguments
    /// * `media_id` - ID of the medium to be written.
    /// * `offset` - Starting byte offset on the logical block I/O device to write to.
    /// * `buffer` - Pointer to a buffer to write from.
    ///
    /// # Errors
    /// * [`Status::INVALID_PARAMETER`] The write request contains device addresses that are not valid for the device.
    /// * [`Status::DEVICE_ERROR`]      The device reported an error while performing the write operation.
    /// * [`Status::NO_MEDIA`]          There is no medium in the device.
    /// * [`Status::MEDIA_CHANGED`]     `media_id` is not for the current medium.
    /// * [`Status::WRITE_PROTECTED`]   The device cannot be written to.
    pub fn write_disk(&mut self, media_id: u32, offset: u64, buffer: &[u8]) -> Result {
        // SAFETY: `self.0` is a valid protocol instance, and `buffer` is valid for
        // reads of `buffer.len()` bytes.
        unsafe {
            (self.0.write_disk)(
                &mut self.0,
                media_id,
                offset,
                buffer.len(),
                buffer.as_ptr().cast(),
            )
        }
        .to_result()
    }
}

/// Asynchronous transaction token for disk I/O 2 operations.
#[repr(C)]
#[derive(Debug)]
pub struct DiskIo2Token {
    /// Event to be signalled when an asynchronous disk I/O operation completes.
    pub event: Option<Event>,
    /// Transaction status code.
    pub transaction_status: Status,
}

/// Disk I/O 2 [`Protocol`].
///
/// This protocol provides an extension to the disk I/O protocol to enable
/// non-blocking / asynchronous byte-oriented disk operation.
///
/// [`Protocol`]: uefi::proto::Protocol
#[derive(Debug)]
#[repr(transparent)]
#[unsafe_protocol(DiskIo2Protocol::GUID)]
pub struct DiskIo2(DiskIo2Protocol);

impl DiskIo2 {
    /// Terminates outstanding asynchronous requests to the device.
    ///
    /// # Errors
    /// * [`Status::DEVICE_ERROR`] The device reported an error while performing
    pub fn cancel(&mut self) -> Result {
        // SAFETY: `self.0` is a valid protocol instance.
        unsafe { (self.0.cancel)(&mut self.0) }.to_result()
    }

    /// Reads bytes from the disk device.
    ///
    /// # Arguments
    /// * `media_id` - ID of the medium to be read from.
    /// * `offset` - Starting byte offset on the logical block I/O device to read from.
    /// * `token` - Transaction token for asynchronous read.
    /// * `len` - Buffer size.
    /// * `buffer` - Buffer to read into.
    ///
    /// # Safety
    ///
    /// Because of the asynchronous nature of the disk transaction, manual lifetime
    /// tracking is required.
    ///
    /// `buffer` must be valid for writes of `len` bytes. `buffer` and `token`
    /// (if any) must stay valid until the request completes, which may be after
    /// this function returns.
    ///
    /// # Errors
    /// * [`Status::INVALID_PARAMETER`] The read request contains device addresses that are not valid for the device.
    /// * [`Status::OUT_OF_RESOURCES`]  The request could not be completed due to a lack of resources.
    /// * [`Status::MEDIA_CHANGED`]     `media_id` is not for the current medium.
    /// * [`Status::NO_MEDIA`]          There is no medium in the device.
    /// * [`Status::DEVICE_ERROR`]      The device reported an error while performing the read operation.
    pub unsafe fn read_disk_raw(
        &self,
        media_id: u32,
        offset: u64,
        token: Option<NonNull<DiskIo2Token>>,
        len: usize,
        buffer: *mut u8,
    ) -> Result {
        let token = opt_nonnull_to_ptr(token);
        // SAFETY: `self.0` is a valid protocol instance. Per this function's safety
        // contract, `buffer` (`len` bytes) and `token` stay valid until the request
        // completes.
        unsafe {
            (self.0.read_disk_ex)(&self.0, media_id, offset, token.cast(), len, buffer.cast())
        }
        .to_result()
    }

    /// Writes bytes to the disk device.
    ///
    /// # Arguments
    /// * `media_id` - ID of the medium to write to.
    /// * `offset` - Starting byte offset on the logical block I/O device to write to.
    /// * `token` - Transaction token for asynchronous write.
    /// * `len` - Buffer size.
    /// * `buffer` - Buffer to write from.
    ///
    /// # Safety
    ///
    /// Because of the asynchronous nature of the disk transaction, manual lifetime
    /// tracking is required.
    ///
    /// `buffer` must be valid for reads of `len` bytes. `buffer` and `token`
    /// (if any) must stay valid until the request completes, which may be after
    /// this function returns.
    ///
    /// # Errors
    /// * [`Status::INVALID_PARAMETER`] The write request contains device addresses that are not valid for the device.
    /// * [`Status::OUT_OF_RESOURCES`]  The request could not be completed due to a lack of resources.
    /// * [`Status::MEDIA_CHANGED`      `media_id` is not for the current medium.
    /// * [`Status::NO_MEDIA`]          There is no medium in the device.
    /// * [`Status::DEVICE_ERROR`]      The device reported an error while performing the write operation.
    /// * [`Status::WRITE_PROTECTED`]   The device cannot be written to.
    pub unsafe fn write_disk_raw(
        &mut self,
        media_id: u32,
        offset: u64,
        token: Option<NonNull<DiskIo2Token>>,
        len: usize,
        buffer: *const u8,
    ) -> Result {
        let token = opt_nonnull_to_ptr(token);
        // SAFETY: `self.0` is a valid protocol instance. Per this function's safety
        // contract, `buffer` (`len` bytes) and `token` stay valid until the request
        // completes.
        unsafe {
            (self.0.write_disk_ex)(
                &mut self.0,
                media_id,
                offset,
                token.cast(),
                len,
                buffer.cast(),
            )
        }
        .to_result()
    }

    /// Flushes all modified data to the physical device.
    ///
    /// # Arguments
    /// * `token` - Transaction token for the asynchronous flush.
    ///
    /// # Safety
    ///
    /// `token` (if any) must stay valid until the request completes, which may
    /// be after this function returns.
    ///
    /// # Errors
    /// * [`Status::OUT_OF_RESOURCES`]  The request could not be completed due to a lack of resources.
    /// * [`Status::MEDIA_CHANGED`]     The medium in the device has changed since the last access.
    /// * [`Status::NO_MEDIA`]          There is no medium in the device.
    /// * [`Status::DEVICE_ERROR`]      The device reported an error while performing the flush operation.
    /// * [`Status::WRITE_PROTECTED`]   The device cannot be written to.
    pub unsafe fn flush_disk(&mut self, token: Option<NonNull<DiskIo2Token>>) -> Result {
        let token = opt_nonnull_to_ptr(token);
        // SAFETY: `self.0` is a valid protocol instance. Per this function's safety
        // contract, `token` stays valid until the request completes.
        unsafe { (self.0.flush_disk_ex)(&mut self.0, token.cast()) }.to_result()
    }
}
