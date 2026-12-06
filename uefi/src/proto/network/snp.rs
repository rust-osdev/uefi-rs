// SPDX-License-Identifier: MIT OR Apache-2.0

//! Simple Network Protocol
//!
//! Provides a packet level interface to a network adapter.
//! Once the adapter is initialized, the protocol provides services that allows
//! packets to be transmitted and received.
//!
//! No interface function must be called until `SimpleNetwork.start` is successfully
//! called first.

use crate::boot::{self, EventType, TimerTrigger, Tpl};
use crate::data_types::Event;
use crate::proto::unsafe_protocol;
use crate::{Result, StatusExt};
use core::ffi::c_void;
use core::net::IpAddr;
use core::ptr::NonNull;
use core::time::Duration;
use core::{hint, ptr};
use uefi::Error;
use uefi_raw::protocol::network::snp::SimpleNetworkProtocol;
use uefi_raw::{Boolean, IpAddress as EfiIpAddr, MacAddress as EfiMacAddr, Status};

pub use uefi_raw::protocol::network::snp::{
    InterruptStatus, NetworkMode, NetworkState, NetworkStatistics, ReceiveFlags,
};

/// Simple Network [`Protocol`].
///
/// [`Protocol`]: uefi::proto::Protocol
#[derive(Debug)]
#[repr(transparent)]
#[unsafe_protocol(SimpleNetworkProtocol::GUID)]
pub struct SimpleNetwork(SimpleNetworkProtocol);

impl SimpleNetwork {
    /// Change the state of a network from "Stopped" to "Started".
    pub fn start(&mut self) -> Result {
        // SAFETY: `self.0` is a valid protocol instance.
        unsafe { (self.0.start)(&mut self.0) }.to_result()
    }

    /// Change the state of a network interface from "Started" to "Stopped".
    pub fn stop(&mut self) -> Result {
        // SAFETY: `self.0` is a valid protocol instance.
        unsafe { (self.0.stop)(&mut self.0) }.to_result()
    }

    /// Reset a network adapter and allocate the transmit and receive buffers
    /// required by the network interface; optionally, also request allocation of
    /// additional transmit and receive buffers.
    pub fn initialize(
        &mut self,
        extra_rx_buffer_size: usize,
        extra_tx_buffer_size: usize,
    ) -> Result {
        // SAFETY: `self.0` is a valid protocol instance.
        unsafe { (self.0.initialize)(&mut self.0, extra_rx_buffer_size, extra_tx_buffer_size) }
            .to_result()
    }

    /// Reset a network adapter and reinitialize it with the parameters that were
    /// provided in the previous call to `initialize`.
    pub fn reset(&mut self, extended_verification: bool) -> Result {
        // SAFETY: `self.0` is a valid protocol instance.
        unsafe { (self.0.reset)(&mut self.0, Boolean::from(extended_verification)) }.to_result()
    }

    /// Reset a network adapter, leaving it in a state that is safe
    /// for another driver to initialize
    pub fn shutdown(&mut self) -> Result {
        // SAFETY: `self.0` is a valid protocol instance.
        unsafe { (self.0.shutdown)(&mut self.0) }.to_result()
    }

    /// Manage the multicast receive filters of a network.
    pub fn receive_filters(
        &mut self,
        enable: ReceiveFlags,
        disable: ReceiveFlags,
        reset_mcast_filter: bool,
        mcast_filter: Option<&[EfiMacAddr]>,
    ) -> Result {
        let filter_count = mcast_filter.map(|filters| filters.len()).unwrap_or(0);
        let filters = mcast_filter
            .map(|filters| filters.as_ptr())
            .unwrap_or(ptr::null_mut());

        // SAFETY: `self.0` is a valid protocol instance, and `filters` is null or
        // valid for reads of `filter_count` addresses.
        unsafe {
            (self.0.receive_filters)(
                &mut self.0,
                enable,
                disable,
                Boolean::from(reset_mcast_filter),
                filter_count,
                filters,
            )
        }
        .to_result()
    }

    /// Modify or reset the current station address, if supported.
    pub fn station_address(&mut self, reset: bool, new: Option<&EfiMacAddr>) -> Result {
        // SAFETY: `self.0` is a valid protocol instance, and `new` is null or a
        // reference that outlives the call.
        unsafe {
            (self.0.station_address)(
                &mut self.0,
                Boolean::from(reset),
                new.map(ptr::from_ref).unwrap_or(ptr::null()),
            )
        }
        .to_result()
    }

    /// Reset statistics on a network interface.
    pub fn reset_statistics(&self) -> Result {
        // SAFETY: `self.0` is a valid protocol instance, which the firmware only
        // reads. Both statistics pointers may be null when only resetting.
        unsafe {
            (self.0.statistics)(
                ptr::from_ref(&self.0).cast_mut(),
                Boolean::from(true),
                ptr::null_mut(),
                ptr::null_mut(),
            )
        }
        .to_result()
    }

    /// Collect statistics on a network interface.
    pub fn collect_statistics(&self) -> Result<NetworkStatistics> {
        let mut stats_table: NetworkStatistics = Default::default();
        let mut stats_size = size_of::<NetworkStatistics>();
        // SAFETY: `self.0` is a valid protocol instance, which the firmware only
        // reads. `stats_table` is valid for writes of `stats_size` bytes.
        let status = unsafe {
            (self.0.statistics)(
                ptr::from_ref(&self.0).cast_mut(),
                Boolean::from(false),
                &mut stats_size,
                &mut stats_table,
            )
        };
        status.to_result_with_val(|| stats_table)
    }

    /// Convert a multicast IP address to a multicast HW MAC Address.
    pub fn mcast_ip_to_mac(&self, ipv6: bool, ip: IpAddr) -> Result<EfiMacAddr> {
        let mut mac_address = EfiMacAddr([0; 32]);
        let ip = EfiIpAddr::from(ip);
        // SAFETY: `self.0` is a valid protocol instance, and `ip` and `mac_address`
        // outlive the call.
        let status = unsafe {
            (self.0.multicast_ip_to_mac)(
                &self.0,
                Boolean::from(ipv6),
                &raw const ip,
                &mut mac_address,
            )
        };
        status.to_result_with_val(|| mac_address)
    }

    /// Reads data from the NVRAM device attached to the network interface into
    /// the provided `dst_buffer`.
    pub fn read_nv_data(&self, offset: usize, dst_buffer: &mut [u8]) -> Result {
        // SAFETY: `self.0` is a valid protocol instance, which the firmware only
        // reads. `dst_buffer` is valid for writes of its length.
        unsafe {
            (self.0.non_volatile_data)(
                ptr::from_ref(&self.0).cast_mut(),
                Boolean::from(true),
                offset,
                dst_buffer.len(),
                dst_buffer.as_mut_ptr().cast(),
            )
        }
        .to_result()
    }

    /// Writes data into the NVRAM device attached to the network interface from
    /// the provided `src_buffer`.
    pub fn write_nv_data(&self, offset: usize, src_buffer: &[u8]) -> Result {
        // SAFETY: `self.0` is a valid protocol instance, which the firmware only
        // reads. `src_buffer` is valid for reads of its length.
        unsafe {
            (self.0.non_volatile_data)(
                ptr::from_ref(&self.0).cast_mut(),
                Boolean::from(false),
                offset,
                src_buffer.len(),
                // SAFETY: The buffer is only used for reading.
                src_buffer.as_ptr().cast::<c_void>().cast_mut(),
            )
        }
        .to_result()
    }

    /// Read the current interrupt status from a network interface.
    ///
    /// Reading the status clears it. Use
    /// [`get_recycled_transmit_buffer_status`] to get the recycled transmit
    /// buffers.
    ///
    /// [`get_recycled_transmit_buffer_status`]: Self::get_recycled_transmit_buffer_status
    pub fn get_interrupt_status(&mut self) -> Result<InterruptStatus> {
        let mut interrupt_status = InterruptStatus::empty();
        let status =
            // SAFETY: `self.0` is a valid protocol instance, and `interrupt_status`
            // outlives the call. The spec allows a null `TxBuf`.
            unsafe { (self.0.get_status)(&mut self.0, &mut interrupt_status, ptr::null_mut()) };
        status.to_result_with_val(|| interrupt_status)
    }

    /// Read the current recycled transmit buffer status from a
    /// network interface.
    ///
    /// Returns the address of a buffer that was passed to [`transmit`] and
    /// that the network interface no longer uses, or `None` if there is no
    /// such buffer.
    ///
    /// Only use this function with exclusive access to the protocol, e.g. via
    /// [`boot::open_protocol_exclusive`]. Otherwise, it may take buffers that
    /// belong to other users of the network interface.
    ///
    /// [`boot::open_protocol_exclusive`]: crate::boot::open_protocol_exclusive
    /// [`transmit`]: Self::transmit
    pub fn get_recycled_transmit_buffer_status(&mut self) -> Result<Option<NonNull<u8>>> {
        let mut tx_buf: *mut c_void = ptr::null_mut();
        // SAFETY: `self.0` is a valid protocol instance, and `tx_buf` outlives the
        // call. The spec allows a null `InterruptStatus`.
        let status = unsafe { (self.0.get_status)(&mut self.0, ptr::null_mut(), &mut tx_buf) };
        status.to_result_with_val(|| NonNull::new(tx_buf.cast()))
    }

    /// Place a packet in the transmit queue of the network interface.
    ///
    /// The packet structure varies based on the type of network interface. In
    /// typical scenarios, the protocol is implemented for Ethernet devices,
    /// meaning this function transmits Ethernet frames.
    ///
    /// The header of the packet can be filled by the function with the given
    /// parameters, but the buffer must already reserve the space for the
    /// header.
    ///
    /// This function does not block: the network interface may still read
    /// `buffer` after it returns. Recycle transmitted buffers regularly with
    /// [`get_recycled_transmit_buffer_status`], as the network interface
    /// stops transmitting when it cannot store more recycled buffers.
    /// [`transmit_blocking`] does this for you.
    ///
    /// # Arguments
    /// - `header_size`: The size in bytes of the media header to be filled by
    ///   the `transmit()` function. If this is `0`, the (ethernet frame) header
    ///   will not be filled by the function and taken as-is from the buffer.
    ///   If it is nonzero, then it must be equal to `media_header_size` of
    ///   the corresponding [`NetworkMode`] and the `dst_addr` and `protocol`
    ///   parameters must not be `None`.
    /// - `buffer`: The buffer containing the whole network packet with all
    ///   its payload including the header for the medium. If `header_size`
    ///   is nonzero, the function writes the media header into the start of
    ///   the buffer.
    /// - `src_addr`: The optional source address.
    /// - `dst_addr`: The optional destination address.
    /// - `protocol`: Ether Type as of RFC 3232. See
    ///   [IANA IEEE 802 Numbers][ethertype] for examples. Typically, this is
    ///   `0x0800` (IPv4) or `0x0806` (ARP).
    ///
    /// # Safety
    ///
    /// If this function succeeds, `buffer` must not be modified or freed until
    /// [`get_recycled_transmit_buffer_status`] returns its address or until
    /// [`shutdown`] succeeds, which drops pending transmissions.
    ///
    /// [ethertype]: https://www.iana.org/assignments/ieee-802-numbers/ieee-802-numbers.xhtml#ieee-802-numbers-1
    /// [`get_recycled_transmit_buffer_status`]: Self::get_recycled_transmit_buffer_status
    /// [`shutdown`]: Self::shutdown
    /// [`transmit_blocking`]: Self::transmit_blocking
    pub unsafe fn transmit(
        &self,
        header_size: usize,
        buffer: &mut [u8],
        src_addr: Option<EfiMacAddr>,
        dst_addr: Option<EfiMacAddr>,
        protocol: Option<u16>,
    ) -> Result {
        // SAFETY: `self.0` is a valid protocol instance, and the address pointers
        // outlive the call. The caller keeps `buffer` valid until the firmware
        // no longer uses it.
        unsafe {
            (self.0.transmit)(
                ptr::from_ref(&self.0).cast_mut(),
                header_size,
                buffer.len(),
                buffer.as_mut_ptr().cast(),
                src_addr.as_ref().map(ptr::from_ref).unwrap_or(ptr::null()),
                dst_addr.as_ref().map(ptr::from_ref).unwrap_or(ptr::null()),
                protocol.as_ref().map(ptr::from_ref).unwrap_or(ptr::null()),
            )
        }
        .to_result()
    }

    /// Transmit a packet and wait until the network interface no longer uses
    /// the buffer.
    ///
    /// This is the safe, blocking variant of [`transmit`] and takes the same
    /// arguments. As recommended by the UEFI specification, it calls
    /// `Transmit()` and then `GetStatus()` until `buffer` shows up as a
    /// recycled transmit buffer. While the transmit engine is busy, it retries
    /// the transmission. There is no time limit.
    ///
    /// Only use this function with exclusive access to the protocol (see
    /// [`get_recycled_transmit_buffer_status`]), and not while other
    /// transmissions are pending. If another user of the network interface
    /// recycles `buffer`, this function never returns.
    ///
    /// # Errors
    ///
    /// - Errors of [`transmit`], except [`Status::NOT_READY`].
    /// - Errors of [`get_recycled_transmit_buffer_status`]. The network
    ///   interface is then shut down to release `buffer` (see [`shutdown`]),
    ///   so it must be initialized again before further use.
    /// - [`Status::ABORTED`]: The packet was transmitted, but the network
    ///   interface also recycled buffers of other pending transmissions. These
    ///   buffers are no longer in use, but their addresses are lost.
    ///
    /// # Panics
    ///
    /// Panics if the network interface cannot be shut down after an error, as
    /// it may then still use `buffer`.
    ///
    /// [`get_recycled_transmit_buffer_status`]: Self::get_recycled_transmit_buffer_status
    /// [`shutdown`]: Self::shutdown
    /// [`transmit`]: Self::transmit
    pub fn transmit_blocking(
        &mut self,
        header_size: usize,
        buffer: &mut [u8],
        src_addr: Option<EfiMacAddr>,
        dst_addr: Option<EfiMacAddr>,
        protocol: Option<u16>,
    ) -> Result {
        loop {
            // SAFETY: Before returning, we wait until the network interface
            // no longer uses `buffer`, either by recycling it or by shutting
            // the network interface down.
            match unsafe { self.transmit(header_size, buffer, src_addr, dst_addr, protocol) } {
                Err(err) if err.status() == Status::NOT_READY => hint::spin_loop(),
                result => break result?,
            }
        }

        let mut recycled_other_buffers = false;
        loop {
            match self.get_recycled_transmit_buffer_status() {
                Ok(Some(recycled)) if recycled.as_ptr() == buffer.as_mut_ptr() => break,
                Ok(Some(_)) => recycled_other_buffers = true,
                Ok(None) => hint::spin_loop(),
                Err(err) => {
                    // Shutdown() drops pending transmissions, so the network
                    // interface no longer uses `buffer` afterwards.
                    self.shutdown().expect(
                        "should shut down the network interface to release the transmit buffer",
                    );
                    return Err(err);
                }
            }
        }

        if recycled_other_buffers {
            Err(Status::ABORTED.into())
        } else {
            Ok(())
        }
    }

    /// Receive a packet from a network interface.
    ///
    /// On success, returns the size in bytes of the received packet, including
    /// the media header. A `buffer` of at least `media_header_size +
    /// max_packet_size` bytes (see [`NetworkMode`]) can hold any packet.
    ///
    /// Only use this function with exclusive access to the protocol, e.g. via
    /// [`boot::open_protocol_exclusive`]. Otherwise, other users of the
    /// network interface, such as the firmware's network stack, may receive
    /// the packets instead.
    ///
    /// # Errors
    ///
    /// - [`Status::NOT_READY`]: No packet has been received.
    /// - [`Status::BUFFER_TOO_SMALL`]: `buffer` is too small for the packet.
    ///   The error data contains the required size. The UEFI specification
    ///   does not define whether the packet stays queued, so depending on the
    ///   firmware, it may be lost.
    /// - [`Status::NOT_STARTED`]: The network interface has not been started.
    /// - [`Status::DEVICE_ERROR`]: The network interface has not been
    ///   initialized, or the command could not be sent to it.
    ///
    /// [`boot::open_protocol_exclusive`]: crate::boot::open_protocol_exclusive
    pub fn receive(
        &self,
        buffer: &mut [u8],
        header_size: Option<&mut usize>,
        src_addr: Option<&mut EfiMacAddr>,
        dest_addr: Option<&mut EfiMacAddr>,
        protocol: Option<&mut u16>,
    ) -> Result<usize, Option<usize>> {
        let mut buffer_size = buffer.len();
        // SAFETY: `self.0` is a valid protocol instance, which the firmware only
        // reads. `buffer` is valid for writes of `buffer_size` bytes, and the
        // other pointers are null or come from references that outlive the call.
        let status = unsafe {
            (self.0.receive)(
                ptr::from_ref(&self.0).cast_mut(),
                header_size.map(ptr::from_mut).unwrap_or(ptr::null_mut()),
                &mut buffer_size,
                buffer.as_mut_ptr().cast(),
                src_addr.map(ptr::from_mut).unwrap_or(ptr::null_mut()),
                dest_addr.map(ptr::from_mut).unwrap_or(ptr::null_mut()),
                protocol.map(ptr::from_mut).unwrap_or(ptr::null_mut()),
            )
        };
        status.to_result_with(
            || buffer_size,
            |status| (status == Status::BUFFER_TOO_SMALL).then_some(buffer_size),
        )
    }

    /// Receive a packet from a network interface, waiting until one is
    /// available.
    ///
    /// This is the blocking variant of [`receive`] and takes the same
    /// arguments. It polls [`receive`] until it returns anything other than
    /// [`Status::NOT_READY`], or until `timeout` expires. If `timeout` is
    /// `None`, it waits without time limit.
    ///
    /// Like [`receive`], only use this function with exclusive access to the
    /// protocol.
    ///
    /// # Errors
    ///
    /// - Errors of [`receive`], except [`Status::NOT_READY`].
    /// - [`Status::TIMEOUT`]: No packet was received within `timeout`.
    /// - Errors of [`boot::create_event`] and [`boot::set_timer`] for the
    ///   timeout.
    ///
    /// [`receive`]: Self::receive
    pub fn receive_blocking(
        &self,
        buffer: &mut [u8],
        mut header_size: Option<&mut usize>,
        mut src_addr: Option<&mut EfiMacAddr>,
        mut dest_addr: Option<&mut EfiMacAddr>,
        mut protocol: Option<&mut u16>,
        timeout: Option<Duration>,
    ) -> Result<usize, Option<usize>> {
        let without_size = |err: Error| Error::new(err.status(), None);

        let timer = match timeout {
            Some(timeout) => {
                // SAFETY: The event has no notification function.
                let timer =
                    unsafe { boot::create_event(EventType::TIMER, Tpl::APPLICATION, None, None) }
                        .map_err(without_size)?;
                if let Err(err) = boot::set_timer(&timer, TimerTrigger::Relative(timeout)) {
                    // The UEFI specification defines no errors for CloseEvent().
                    let _ = boot::close_event(timer);
                    return Err(without_size(err));
                }
                Some(timer)
            }
            None => None,
        };

        let result = loop {
            match self.receive(
                buffer,
                header_size.as_deref_mut(),
                src_addr.as_deref_mut(),
                dest_addr.as_deref_mut(),
                protocol.as_deref_mut(),
            ) {
                Err(err) if err.status() == Status::NOT_READY => {}
                result => break result,
            }

            if let Some(timer) = &timer {
                match boot::check_event(timer) {
                    Ok(true) => break Err(Error::new(Status::TIMEOUT, None)),
                    Ok(false) => {}
                    Err(err) => break Err(without_size(err)),
                }
            }
            hint::spin_loop();
        };

        if let Some(timer) = timer {
            // The UEFI specification defines no errors for CloseEvent().
            let _ = boot::close_event(timer);
        }
        result
    }

    /// Event that fires once a packet is available to be received.
    ///
    /// Not all firmware signals this event reliably, even when a packet is
    /// available. To wait for a packet, prefer [`receive_blocking`].
    ///
    /// [`receive_blocking`]: Self::receive_blocking
    pub fn wait_for_packet_event(&self) -> Result<Event> {
        // SAFETY: The firmware keeps `wait_for_packet` valid for the protocol's
        // lifetime.
        unsafe { Event::from_ptr(self.0.wait_for_packet) }.ok_or(Error::from(Status::UNSUPPORTED))
    }

    /// Returns a reference to the Simple Network mode.
    ///
    /// The firmware updates the mode from the methods that take `&mut self`,
    /// so the returned reference cannot be held across those calls.
    #[must_use]
    pub const fn mode(&self) -> &NetworkMode {
        // SAFETY: The firmware keeps `mode` valid for the protocol's lifetime and
        // only changes it in calls that take `&mut self`.
        unsafe { &*self.0.mode }
    }
}
