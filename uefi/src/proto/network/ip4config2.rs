// SPDX-License-Identifier: MIT OR Apache-2.0

#![cfg(feature = "alloc")]

//! IP4 Config2 Protocol.

use alloc::vec;
use alloc::vec::Vec;
use core::ffi::c_void;
use core::net::Ipv4Addr;
use core::ptr;
use core::time::Duration;
use log::{debug, trace};
use uefi::boot::ScopedProtocol;
use uefi::prelude::*;
use uefi::proto::unsafe_protocol;
use uefi_raw::protocol::network::ip4_config2::{
    Ip4Config2DataType, Ip4Config2InterfaceInfo, Ip4Config2Policy, Ip4Config2Protocol,
};

/// IP4 Config2 [`Protocol`]. Configure IPv4 networking.
///
/// [`Protocol`]: uefi::proto::Protocol
#[derive(Debug)]
#[unsafe_protocol(Ip4Config2Protocol::GUID)]
#[repr(transparent)]
pub struct Ip4Config2(pub Ip4Config2Protocol);

impl Ip4Config2 {
    /// Open IP4 Config2 protocol for the given NIC handle.
    pub fn new(nic_handle: Handle) -> uefi::Result<ScopedProtocol<Self>> {
        let protocol;
        // SAFETY: `GetProtocol` does not track this opener. The protocol is assumed to
        // stay installed on `nic_handle` while the returned `ScopedProtocol` lives.
        unsafe {
            protocol = boot::open_protocol::<Self>(
                boot::OpenProtocolParams {
                    handle: nic_handle,
                    agent: boot::image_handle(),
                    controller: None,
                },
                boot::OpenProtocolAttributes::GetProtocol,
            )?;
        }
        Ok(protocol)
    }

    /// Set configuration data.  It is recommended to type-specific set_* helpers instead of calling this directly.
    pub fn set_data(&mut self, data_type: Ip4Config2DataType, data: &mut [u8]) -> uefi::Result<()> {
        // SAFETY: `self.0` is a valid protocol instance, and `data` is valid for reads
        // of `data.len()` bytes.
        let status = unsafe {
            let data_ptr = data.as_mut_ptr().cast::<c_void>();
            (self.0.set_data)(&mut self.0, data_type, data.len(), data_ptr)
        };
        match status {
            Status::SUCCESS => Ok(()),
            _ => Err(status.into()),
        }
    }

    /// Get configuration data.  It is recommended to type-specific get_* helpers instead of calling this directly.
    pub fn get_data(&mut self, data_type: Ip4Config2DataType) -> uefi::Result<Vec<u8>> {
        let mut data_size = 0;

        // call #1: figure return buffer size
        // SAFETY: `self.0` is a valid protocol instance. With a null buffer and a
        // `data_size` of 0, the firmware only writes the required size.
        let status = unsafe {
            let null = ptr::null_mut();
            (self.0.get_data)(&mut self.0, data_type, &mut data_size, null)
        };
        if status != Status::BUFFER_TOO_SMALL {
            return Err(status.into());
        }

        // call #2: get data
        let mut data = vec![0; data_size];
        // SAFETY: `self.0` is a valid protocol instance, and `data` is valid for writes
        // of `data_size` bytes.
        let status = unsafe {
            let data_ptr = data.as_mut_ptr().cast::<c_void>();
            (self.0.get_data)(&mut self.0, data_type, &mut data_size, data_ptr)
        };
        match status {
            Status::SUCCESS => Ok(data),
            _ => Err(status.into()),
        }
    }

    /// Set config policy (static vs. dhcp).
    pub fn set_policy(&mut self, policy: Ip4Config2Policy) -> uefi::Result<()> {
        let mut data: [u8; 4] = policy.0.to_ne_bytes();
        self.set_data(Ip4Config2DataType::POLICY, &mut data)
    }

    /// Get current interface configuration.
    pub fn get_interface_info(&mut self) -> uefi::Result<Ip4Config2InterfaceInfo> {
        let data = self.get_data(Ip4Config2DataType::INTERFACE_INFO)?;
        if data.len() < size_of::<Ip4Config2InterfaceInfo>() {
            return Err(Status::BAD_BUFFER_SIZE.into());
        }
        // SAFETY: `data` holds at least a full `Ip4Config2InterfaceInfo`.
        let info = unsafe {
            data.as_ptr()
                .cast::<Ip4Config2InterfaceInfo>()
                // The buffer is a `Vec<u8>` and thus only byte-aligned, while
                // `Ip4Config2InterfaceInfo` has a larger alignment.
                .read_unaligned()
        };
        Ok(Ip4Config2InterfaceInfo {
            route_table_size: 0,
            route_table: ptr::null_mut(),
            ..info
        })
    }

    /// Bring up network interface.
    ///
    /// Does nothing in case the network is already set up. Otherwise turns on
    /// DHCP and waits until an IPv4 address has been assigned.
    ///
    /// Returns TIMEOUT error in case DHCP configuration does not finish within
    /// 30 seconds.
    pub fn ifup(&mut self) -> uefi::Result<()> {
        const TIMEOUT_SECS: u64 = 30;

        let no_address = Ipv4Addr::from_bits(0);

        let info = self.get_interface_info()?;
        if info.station_addr != no_address.into() {
            debug!("Network is already up: addr v4: {}", info.station_addr);
            return Ok(());
        }

        debug!("DHCP ");
        self.set_policy(Ip4Config2Policy::DHCP)?;

        for _ in 0..TIMEOUT_SECS {
            boot::stall(Duration::from_secs(1));
            trace!(".\r");
            let info = self.get_interface_info()?;
            if info.station_addr != no_address.into() {
                debug!("OK: addr v4: {}", info.station_addr);
                return Ok(());
            }
        }

        Err(Status::TIMEOUT.into())
    }
}
