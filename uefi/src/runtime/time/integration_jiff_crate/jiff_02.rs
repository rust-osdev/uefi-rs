// SPDX-License-Identifier: MIT OR Apache-2.0

//! Integration with `jiff` v0.2.

use jiff_02 as jiff;
use jiff_02::Zoned as ZonedDateTime;

// Each jiff version compiles the shared code against its own types.
#[allow(
    clippy::duplicate_mod,
    reason = "intended, and not a duplicate if only one jiff feature is on"
)]
#[path = "common.rs"]
mod common;
