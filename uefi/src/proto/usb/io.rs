// SPDX-License-Identifier: MIT OR Apache-2.0

//! USB I/O protocol.

use core::{ffi, mem, ptr, slice};

use uefi_macros::unsafe_protocol;
use uefi_raw::protocol::usb::io::UsbIoProtocol;
use uefi_raw::protocol::usb::{
    ConfigDescriptor, DataDirection, DeviceDescriptor, DeviceRequest, EndpointDescriptor,
    InterfaceDescriptor, UsbTransferStatus,
};

use crate::data_types::PoolString;
use crate::{Char16, Result, StatusExt};

/// USB I/O protocol.
#[derive(Debug)]
#[repr(transparent)]
#[unsafe_protocol(UsbIoProtocol::GUID)]
pub struct UsbIo(UsbIoProtocol);

impl UsbIo {
    /// Performs a USB Control transfer, allowing the driver to communicate with the USB device.
    pub fn control_transfer(
        &mut self,
        request_type: u8,
        request: u8,
        value: u16,
        index: u16,
        transfer: ControlTransfer,
        timeout: u32,
    ) -> Result<(), UsbTransferStatus> {
        let (direction, buffer_ptr, length) = match transfer {
            ControlTransfer::None => (DataDirection::NO_DATA, ptr::null_mut(), 0),
            ControlTransfer::DataIn(buffer) => {
                (DataDirection::DATA_IN, buffer.as_mut_ptr(), buffer.len())
            }
            ControlTransfer::DataOut(buffer) => (
                DataDirection::DATA_OUT,
                buffer.as_ptr().cast_mut(),
                buffer.len(),
            ),
        };

        let request_type = if direction == DataDirection::DATA_IN {
            request_type | 0x80
        } else if direction == DataDirection::DATA_OUT {
            request_type & !0x80
        } else {
            request_type
        };

        let device_request = DeviceRequest {
            request_type,
            request,
            value,
            index,
            length: length as u16,
        };
        let mut status = UsbTransferStatus::default();

        // SAFETY: `self.0` is a valid protocol instance, and `device_request` and
        // `status` outlive the call. `buffer_ptr` is null or valid for `length`
        // bytes, and the firmware only writes to it for `DATA_IN`.
        unsafe {
            (self.0.control_transfer)(
                &mut self.0,
                &device_request,
                direction,
                timeout,
                buffer_ptr.cast::<ffi::c_void>(),
                length,
                &mut status,
            )
        }
        .to_result_with_err(|_| status)
    }

    /// Sends the provided buffer to a USB device over a bulk transfer pipe.
    ///
    /// Returns the number of bytes that were actually sent to the device.
    pub fn sync_bulk_send(
        &mut self,
        endpoint: u8,
        buffer: &[u8],
        timeout: usize,
    ) -> Result<usize, UsbTransferStatus> {
        let mut status = UsbTransferStatus::default();
        let mut length = buffer.len();

        // SAFETY: `self.0` is a valid protocol instance. `buffer` is valid for reads
        // of `length` bytes, which suffices for an OUT endpoint.
        unsafe {
            (self.0.bulk_transfer)(
                &mut self.0,
                endpoint & !0x80,
                buffer.as_ptr().cast_mut().cast::<ffi::c_void>(),
                &mut length,
                timeout,
                &mut status,
            )
        }
        .to_result_with_err(|_| status)
        .map(|()| length)
    }

    /// Fills the provided buffer with data from a USB device over a bulk transfer pipe.
    ///
    /// Returns the number of bytes that were actually received from the device.
    pub fn sync_bulk_receive(
        &mut self,
        endpoint: u8,
        buffer: &mut [u8],
        timeout: usize,
    ) -> Result<usize, UsbTransferStatus> {
        let mut status = UsbTransferStatus::default();
        let mut length = buffer.len();

        // SAFETY: `self.0` is a valid protocol instance, and `buffer` is valid for
        // writes of `length` bytes.
        unsafe {
            (self.0.bulk_transfer)(
                &mut self.0,
                endpoint | 0x80,
                buffer.as_mut_ptr().cast::<ffi::c_void>(),
                &mut length,
                timeout,
                &mut status,
            )
        }
        .to_result_with_err(|_| status)
        .map(|()| length)
    }

    /// Sends the provided buffer to a USB device through a synchronous interrupt transfer.
    pub fn sync_interrupt_send(
        &mut self,
        endpoint: u8,
        buffer: &[u8],
        timeout: usize,
    ) -> Result<usize, UsbTransferStatus> {
        let mut status = UsbTransferStatus::default();
        let mut length = buffer.len();

        // SAFETY: `self.0` is a valid protocol instance. `buffer` is valid for reads
        // of `length` bytes, which suffices for an OUT endpoint.
        unsafe {
            (self.0.sync_interrupt_transfer)(
                &mut self.0,
                endpoint & !0x80,
                buffer.as_ptr().cast_mut().cast::<ffi::c_void>(),
                &mut length,
                timeout,
                &mut status,
            )
        }
        .to_result_with_err(|_| status)
        .map(|()| length)
    }

    /// Fills the provided buffer with data from a USB device through a synchronous interrupt
    /// transfer.
    pub fn sync_interrupt_receive(
        &mut self,
        endpoint: u8,
        buffer: &mut [u8],
        timeout: usize,
    ) -> Result<usize, UsbTransferStatus> {
        let mut status = UsbTransferStatus::default();
        let mut length = buffer.len();

        // SAFETY: `self.0` is a valid protocol instance, and `buffer` is valid for
        // writes of `length` bytes.
        unsafe {
            (self.0.sync_interrupt_transfer)(
                &mut self.0,
                endpoint | 0x80,
                buffer.as_mut_ptr().cast::<ffi::c_void>(),
                &mut length,
                timeout,
                &mut status,
            )
        }
        .to_result_with_err(|_| status)
        .map(|()| length)
    }

    /// Sends the provided buffer to a USB device over an isochronous transfer pipe.
    pub fn sync_isochronous_send(
        &mut self,
        endpoint: u8,
        buffer: &[u8],
    ) -> Result<(), UsbTransferStatus> {
        let mut status = UsbTransferStatus::default();

        // SAFETY: `self.0` is a valid protocol instance. `buffer` is valid for reads
        // of its length, which suffices for an OUT endpoint.
        unsafe {
            (self.0.isochronous_transfer)(
                &mut self.0,
                endpoint & !0x80,
                buffer.as_ptr().cast_mut().cast::<ffi::c_void>(),
                buffer.len(),
                &mut status,
            )
        }
        .to_result_with_err(|_| status)
    }

    /// Fills the provided buffer with data from a USB device over an isochronous transfer pipe.
    pub fn sync_isochronous_receive(
        &mut self,
        endpoint: u8,
        buffer: &mut [u8],
    ) -> Result<(), UsbTransferStatus> {
        let mut status = UsbTransferStatus::default();

        // SAFETY: `self.0` is a valid protocol instance, and `buffer` is valid for
        // writes of its length.
        unsafe {
            (self.0.isochronous_transfer)(
                &mut self.0,
                endpoint | 0x80,
                buffer.as_mut_ptr().cast::<ffi::c_void>(),
                buffer.len(),
                &mut status,
            )
        }
        .to_result_with_err(|_| status)
    }

    /// Returns information about USB devices, including the device's class, subclass, and number
    /// of configurations.
    pub fn device_descriptor(&mut self) -> Result<DeviceDescriptor> {
        // SAFETY: `DeviceDescriptor` has only integer fields, so all zeroes are valid.
        let mut device_descriptor = unsafe { mem::zeroed() };

        // SAFETY: `self.0` is a valid protocol instance, and `device_descriptor`
        // outlives the call.
        unsafe { (self.0.get_device_descriptor)(&mut self.0, &mut device_descriptor) }
            .to_result_with_val(|| device_descriptor)
    }

    /// Returns information about the active configuration of the USB device.
    pub fn config_descriptor(&mut self) -> Result<ConfigDescriptor> {
        // SAFETY: `ConfigDescriptor` has only integer fields, so all zeroes are valid.
        let mut config_descriptor = unsafe { mem::zeroed() };

        // SAFETY: `self.0` is a valid protocol instance, and `config_descriptor`
        // outlives the call.
        unsafe { (self.0.get_config_descriptor)(&mut self.0, &mut config_descriptor) }
            .to_result_with_val(|| config_descriptor)
    }

    /// Returns information about the interface of the USB device.
    pub fn interface_descriptor(&mut self) -> Result<InterfaceDescriptor> {
        // SAFETY: `InterfaceDescriptor` has only integer fields, so all zeroes are valid.
        let mut interface_descriptor = unsafe { mem::zeroed() };

        // SAFETY: `self.0` is a valid protocol instance, and `interface_descriptor`
        // outlives the call.
        unsafe { (self.0.get_interface_descriptor)(&mut self.0, &mut interface_descriptor) }
            .to_result_with_val(|| interface_descriptor)
    }

    /// Returns information about the interface of the USB device.
    pub fn endpoint_descriptor(&mut self, endpoint: u8) -> Result<EndpointDescriptor> {
        // SAFETY: `EndpointDescriptor` has only integer fields, so all zeroes are valid.
        let mut endpoint_descriptor = unsafe { mem::zeroed() };

        // SAFETY: `self.0` is a valid protocol instance, and `endpoint_descriptor`
        // outlives the call.
        unsafe { (self.0.get_endpoint_descriptor)(&mut self.0, endpoint, &mut endpoint_descriptor) }
            .to_result_with_val(|| endpoint_descriptor)
    }

    /// Returns the string associated with `string_id` in the language associated with `lang_id`.
    pub fn string_descriptor(&mut self, lang_id: u16, string_id: u8) -> Result<PoolString> {
        let mut string_ptr = ptr::null_mut();

        // SAFETY: `self.0` is a valid protocol instance, and `string_ptr` outlives
        // the call.
        unsafe { (self.0.get_string_descriptor)(&mut self.0, lang_id, string_id, &mut string_ptr) }
            .to_result()?;
        // SAFETY: On success, the firmware returns a NUL-terminated string that it
        // allocated from pool and that the caller must free (UEFI spec).
        unsafe { PoolString::new(string_ptr.cast::<Char16>()) }
    }

    /// Returns all of the language ID codes that the USB device supports.
    pub fn supported_languages(&mut self) -> Result<&[u16]> {
        let mut lang_id_table_ptr = ptr::null();
        let mut lang_id_table_size = 0;

        // SAFETY: `self.0` is a valid protocol instance, and both out-pointers
        // outlive the call.
        unsafe {
            (self.0.get_supported_languages)(
                &mut self.0,
                &mut lang_id_table_ptr,
                &mut lang_id_table_size,
            )
        }
        .to_result_with_val(|| {
            let lang_count = usize::from(lang_id_table_size) / size_of::<u16>();
            // A device without string descriptors has no language table and
            // the firmware may report it as NULL.
            if lang_id_table_ptr.is_null() || lang_count == 0 {
                &[]
            } else {
                // SAFETY: The firmware owns the non-null table of
                // `lang_id_table_size` bytes and keeps it valid while the
                // protocol exists. The slice borrows `self`.
                unsafe { slice::from_raw_parts(lang_id_table_ptr, lang_count) }
            }
        })
    }

    /// Resets and reconfigures the USB controller.
    ///
    /// This function should work for all USB devices except USB Hub Controllers.
    pub fn port_reset(&mut self) -> Result {
        // SAFETY: `self.0` is a valid protocol instance.
        unsafe { (self.0.port_reset)(&mut self.0) }.to_result()
    }
}

/// Controls what type of USB control transfer operation should occur.
#[derive(Debug)]
pub enum ControlTransfer<'buffer> {
    /// The USB control transfer has no data phase.
    None,
    /// The USB control transfer has an input data phase.
    DataIn(&'buffer mut [u8]),
    /// The USB control transfer has an output data phase.
    DataOut(&'buffer [u8]),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Status;
    use core::ptr;
    use uefi_raw::Boolean;
    use uefi_raw::protocol::usb::AsyncUsbTransferCallback;

    /// Byte the mocked device sends on every receive transfer.
    const RX_BYTE: u8 = 0xAB;

    /// Mock of `control_transfer`. Fills the whole data buffer for DATA_IN
    /// transfers.
    ///
    /// # Safety
    /// `data` must be valid for writing `data_length` bytes.
    unsafe extern "efiapi" fn mock_control_transfer(
        _: *mut UsbIoProtocol,
        _: *const DeviceRequest,
        direction: DataDirection,
        _: u32,
        data: *mut ffi::c_void,
        data_length: usize,
        _: *mut UsbTransferStatus,
    ) -> Status {
        if direction == DataDirection::DATA_IN {
            // SAFETY: Guaranteed by the caller.
            unsafe { data.cast::<u8>().write_bytes(RX_BYTE, data_length) };
        }
        Status::SUCCESS
    }

    /// Mock of `bulk_transfer` and `sync_interrupt_transfer`. Fills the
    /// whole data buffer for receive transfers (endpoint bit 7 set).
    ///
    /// # Safety
    /// `data` must be valid for writing `*data_length` bytes.
    unsafe extern "efiapi" fn mock_sync_transfer(
        _: *mut UsbIoProtocol,
        endpoint: u8,
        data: *mut ffi::c_void,
        data_length: *mut usize,
        _: usize,
        _: *mut UsbTransferStatus,
    ) -> Status {
        if endpoint & 0x80 != 0 {
            // SAFETY: Guaranteed by the caller.
            unsafe { data.cast::<u8>().write_bytes(RX_BYTE, *data_length) };
        }
        Status::SUCCESS
    }

    /// Mock of `get_supported_languages` for a device without string
    /// descriptors: no language table at all.
    ///
    /// # Safety
    /// `lang_id_table` and `table_size` must be valid for writing.
    unsafe extern "efiapi" fn mock_no_supported_languages(
        _: *mut UsbIoProtocol,
        lang_id_table: *mut *const u16,
        table_size: *mut u16,
    ) -> Status {
        // SAFETY: Guaranteed by the caller.
        unsafe {
            *lang_id_table = ptr::null();
            *table_size = 0;
        }
        Status::SUCCESS
    }

    // Stubs for the operations the tests do not exercise.

    extern "efiapi" fn stub_async_interrupt_transfer(
        _: *mut UsbIoProtocol,
        _: u8,
        _: Boolean,
        _: usize,
        _: usize,
        _: Option<AsyncUsbTransferCallback>,
        _: *const ffi::c_void,
    ) -> Status {
        unimplemented!()
    }

    extern "efiapi" fn stub_isochronous_transfer(
        _: *mut UsbIoProtocol,
        _: u8,
        _: *mut ffi::c_void,
        _: usize,
        _: *mut UsbTransferStatus,
    ) -> Status {
        unimplemented!()
    }

    extern "efiapi" fn stub_async_isochronous_transfer(
        _: *mut UsbIoProtocol,
        _: u8,
        _: *mut ffi::c_void,
        _: usize,
        _: AsyncUsbTransferCallback,
        _: *const ffi::c_void,
    ) -> Status {
        unimplemented!()
    }

    extern "efiapi" fn stub_get_device_descriptor(
        _: *mut UsbIoProtocol,
        _: *mut DeviceDescriptor,
    ) -> Status {
        unimplemented!()
    }

    extern "efiapi" fn stub_get_config_descriptor(
        _: *mut UsbIoProtocol,
        _: *mut ConfigDescriptor,
    ) -> Status {
        unimplemented!()
    }

    extern "efiapi" fn stub_get_interface_descriptor(
        _: *mut UsbIoProtocol,
        _: *mut InterfaceDescriptor,
    ) -> Status {
        unimplemented!()
    }

    extern "efiapi" fn stub_get_endpoint_descriptor(
        _: *mut UsbIoProtocol,
        _: u8,
        _: *mut EndpointDescriptor,
    ) -> Status {
        unimplemented!()
    }

    extern "efiapi" fn stub_get_string_descriptor(
        _: *mut UsbIoProtocol,
        _: u16,
        _: u8,
        _: *mut *mut uefi_raw::Char16,
    ) -> Status {
        unimplemented!()
    }

    extern "efiapi" fn stub_port_reset(_: *mut UsbIoProtocol) -> Status {
        unimplemented!()
    }

    const fn mock_protocol() -> UsbIoProtocol {
        UsbIoProtocol {
            control_transfer: mock_control_transfer,
            bulk_transfer: mock_sync_transfer,
            async_interrupt_transfer: stub_async_interrupt_transfer,
            sync_interrupt_transfer: mock_sync_transfer,
            isochronous_transfer: stub_isochronous_transfer,
            async_isochronous_transfer: stub_async_isochronous_transfer,
            get_device_descriptor: stub_get_device_descriptor,
            get_config_descriptor: stub_get_config_descriptor,
            get_interface_descriptor: stub_get_interface_descriptor,
            get_endpoint_descriptor: stub_get_endpoint_descriptor,
            get_string_descriptor: stub_get_string_descriptor,
            get_supported_languages: mock_no_supported_languages,
            port_reset: stub_port_reset,
        }
    }

    /// The receive transfers hand the firmware a pointer into the caller's
    /// buffer, which the firmware writes through. This test is mainly useful
    /// under Miri, which checks that the pointer grants write access.
    #[test]
    fn test_receive_writes_through_buffer_ptr() {
        let mut usb = UsbIo(mock_protocol());

        let mut buffer = [0; 4];
        usb.control_transfer(0, 0, 0, 0, ControlTransfer::DataIn(&mut buffer), 0)
            .unwrap();
        assert_eq!(buffer, [RX_BYTE; 4]);

        let mut buffer = [0; 4];
        assert_eq!(usb.sync_bulk_receive(1, &mut buffer, 0).unwrap(), 4);
        assert_eq!(buffer, [RX_BYTE; 4]);

        let mut buffer = [0; 4];
        assert_eq!(usb.sync_interrupt_receive(1, &mut buffer, 0).unwrap(), 4);
        assert_eq!(buffer, [RX_BYTE; 4]);
    }

    /// A device without string descriptors reports no language table.
    #[test]
    fn test_supported_languages_empty() {
        let mut usb = UsbIo(mock_protocol());
        assert_eq!(usb.supported_languages().unwrap(), &[]);
    }
}
