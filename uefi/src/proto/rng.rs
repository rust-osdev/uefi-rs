// SPDX-License-Identifier: MIT OR Apache-2.0

//! `Rng` protocol.

use crate::proto::unsafe_protocol;
use crate::{Result, Status, StatusExt};
use core::ptr;
use uefi_raw::protocol::rng::RngProtocol;

pub use uefi_raw::protocol::rng::RngAlgorithmType;

/// Random Number Generator [`Protocol`] (RNG).
///
/// [`Protocol`]: uefi::proto::Protocol
#[derive(Debug)]
#[repr(transparent)]
#[unsafe_protocol(RngProtocol::GUID)]
pub struct Rng(RngProtocol);

impl Rng {
    /// Returns information about the random number generation implementation.
    pub fn get_info<'buf>(
        &mut self,
        algorithm_list: &'buf mut [RngAlgorithmType],
    ) -> Result<&'buf [RngAlgorithmType], Option<usize>> {
        let mut algorithm_list_size = size_of_val(algorithm_list);

        // SAFETY: `self.0` is a valid protocol instance, and `algorithm_list` is
        // valid for writes of `algorithm_list_size` bytes.
        unsafe {
            (self.0.get_info)(
                &mut self.0,
                &mut algorithm_list_size,
                algorithm_list.as_mut_ptr(),
            )
            .to_result_with(
                || {
                    let len = algorithm_list_size / size_of::<RngAlgorithmType>();
                    &algorithm_list[..len]
                },
                |status| {
                    if status == Status::BUFFER_TOO_SMALL {
                        Some(algorithm_list_size)
                    } else {
                        None
                    }
                },
            )
        }
    }

    /// Returns the next set of random numbers
    pub fn get_rng(&mut self, algorithm: Option<RngAlgorithmType>, buffer: &mut [u8]) -> Result {
        let buffer_length = buffer.len();

        let algo = match algorithm.as_ref() {
            None => ptr::null(),
            Some(algo) => ptr::from_ref(algo),
        };

        // SAFETY: `self.0` is a valid protocol instance, `algo` is null or points
        // to a local, and `buffer` is valid for writes of `buffer_length` bytes.
        unsafe {
            (self.0.get_rng)(&mut self.0, algo, buffer_length, buffer.as_mut_ptr()).to_result()
        }
    }
}
