// SPDX-License-Identifier: MIT OR Apache-2.0

//! Integration of the UEFI [`Time`] type with the [`jiff`] crate.
//!
//! [`Time`]: super::Time
//! [`jiff`]: https://docs.rs/jiff/latest/jiff/

#[cfg(feature = "jiff02")]
mod jiff_02;
#[cfg(feature = "jiff10")]
mod jiff_10;
