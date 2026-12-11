// SPDX-License-Identifier: MIT OR Apache-2.0

//! Standard UEFI tables.

mod header;
mod revision;

pub mod boot;
pub mod configuration;
pub mod conformance_profiles;
pub mod debug_image_info;
pub mod dxe_services;
pub mod hob;
pub mod memory_attributes;
pub mod rt_properties;
pub mod runtime;
pub mod system;
pub mod system_resource;

pub use header::Header;
pub use revision::Revision;
