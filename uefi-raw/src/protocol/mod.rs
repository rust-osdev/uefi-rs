// SPDX-License-Identifier: MIT OR Apache-2.0

//! Protocol definitions.
//!
//! # TL;DR
//! Technically, a protocol is a `C` struct holding functions and/or data, with
//! an associated [`GUID`].
//!
//! # Overview
//! UEFI protocols are a structured collection of functions and/or data,
//! identified by a [`GUID`], which defines an interface between components in
//! the UEFI environment, such as between drivers, applications, or firmware
//! services.
//!
//! Protocols are central to UEFI’s handle-based object model, and they provide
//! a clean, extensible way for components to discover and use services from one
//! another.
//!
//! Implementation-wise, a protocol is a `C` struct holding function pointers
//! and/or data. Please note that some protocols may use [`core::ptr::null`] as
//! interface. For example, the device path protocol can be implemented but
//! return `null`.
//!
//! [`GUID`]: crate::Guid

// Not every type or field needs to be documented.
#![expect(missing_docs)]

pub mod acpi;
pub mod ata;
pub mod block;
pub mod boot_manager_policy;
pub mod cc_measurement;
pub mod console;
pub mod debug;
pub mod decompress;
pub mod device_path;
pub mod disk;
pub mod driver;
pub mod file_system;
pub mod firmware_management;
pub mod firmware_volume;
pub mod hash;
pub mod hash2;
pub mod hii;
pub mod i2c;
pub mod iommu;
pub mod loaded_image;
pub mod media;
pub mod memory_protection;
pub mod misc;
pub mod mp;
pub mod network;
pub mod nvdimm;
pub mod nvme;
pub mod pci;
pub mod pkcs7_verify;
pub mod ram_disk;
pub mod regex;
pub mod rng;
pub mod scsi;
pub mod sd_mmc;
pub mod security;
pub mod shell;
pub mod shell_dynamic_command;
pub mod shell_params;
pub mod sio;
pub mod spi;
pub mod status_code;
pub mod string;
pub mod tape;
pub mod tcg;
pub mod ufs;
pub mod usb;
