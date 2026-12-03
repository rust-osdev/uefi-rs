// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::protocol::device_path::DevicePathProtocol;
use crate::protocol::hii::{HiiHandle, StringId};
use crate::{Boolean, Char8, Char16, Guid, Handle, MacAddress, Status, guid, newtype_enum};
use core::ffi::c_void;

#[derive(Debug)]
#[repr(C)]
pub struct DriverBindingProtocol {
    pub supported: unsafe extern "efiapi" fn(
        this: *const Self,
        controller_handle: Handle,
        remaining_device_path: *const DevicePathProtocol,
    ) -> Status,
    pub start: unsafe extern "efiapi" fn(
        this: *const Self,
        controller_handle: Handle,
        remaining_device_path: *const DevicePathProtocol,
    ) -> Status,
    pub stop: unsafe extern "efiapi" fn(
        this: *const Self,
        controller_handle: Handle,
        number_of_children: usize,
        child_handle_buffer: *const Handle,
    ) -> Status,
    pub version: u32,
    pub image_handle: Handle,
    pub driver_binding_handle: Handle,
}

impl DriverBindingProtocol {
    pub const GUID: Guid = guid!("18a031ab-b443-4d1a-a5c0-0c09261e9f71");
}

/// Lets the platform override the drivers that `ConnectController()` matches
/// to a controller.
///
/// Drivers returned by this protocol have the highest precedence. See UEFI
/// 2.11 section 11.2.
#[derive(Debug)]
#[repr(C)]
pub struct PlatformDriverOverrideProtocol {
    /// Returns the next override driver image handle for a controller. Pass a
    /// null handle to get the first one.
    pub get_driver: unsafe extern "efiapi" fn(
        this: *const Self,
        controller_handle: Handle,
        driver_image_handle: *mut Handle,
    ) -> Status,

    /// Returns the next override driver device path for a controller. Pass a
    /// pointer to null to get the first one.
    pub get_driver_path: unsafe extern "efiapi" fn(
        this: *const Self,
        controller_handle: Handle,
        driver_image_path: *mut *const DevicePathProtocol,
    ) -> Status,

    /// Associates the image handle of a loaded driver with a device path that
    /// `get_driver_path` returned.
    pub driver_loaded: unsafe extern "efiapi" fn(
        this: *mut Self,
        controller_handle: Handle,
        driver_image_path: *const DevicePathProtocol,
        driver_image_handle: Handle,
    ) -> Status,
}

impl PlatformDriverOverrideProtocol {
    pub const GUID: Guid = guid!("6b30c738-a391-11d4-9a3b-0090273fc14d");
}

/// Lets a bus driver override the drivers that `ConnectController()` matches
/// to a child controller.
///
/// Drivers returned by this protocol have a lower precedence than those of
/// [`PlatformDriverOverrideProtocol`]. See UEFI 2.11 section 11.3.
#[derive(Debug)]
#[repr(C)]
pub struct BusSpecificDriverOverrideProtocol {
    /// Returns the next override driver image handle. Pass a null handle to
    /// get the first one.
    pub get_driver:
        unsafe extern "efiapi" fn(this: *const Self, driver_image_handle: *mut Handle) -> Status,
}

impl BusSpecificDriverOverrideProtocol {
    pub const GUID: Guid = guid!("3bc1b285-8a15-4a82-aabf-4d7d13fb3265");
}

newtype_enum! {
    /// Type of diagnostics to run with [`DriverDiagnostics2Protocol`].
    pub enum DriverDiagnosticType: i32 => {
        /// Standard diagnostics. Every implementation must support this type.
        STANDARD      = 0,
        /// Diagnostics that may take an extended amount of time.
        EXTENDED      = 1,
        /// Diagnostics for a manufacturing and test environment.
        MANUFACTURING = 2,
        /// Cancels diagnostics that are still running after a previous call
        /// returned `NOT_READY`.
        CANCEL        = 3,
        MAXIMUM       = 4,
    }
}

/// Runs diagnostics on a controller that a driver manages.
///
/// See UEFI 2.11 section 11.4.
#[derive(Debug)]
#[repr(C)]
pub struct DriverDiagnostics2Protocol {
    /// Runs diagnostics on a controller.
    ///
    /// On return, `buffer` holds a null-terminated string followed by data
    /// whose format `error_type` defines. The caller must free `buffer` with
    /// `FreePool()`.
    pub run_diagnostics: unsafe extern "efiapi" fn(
        this: *const Self,
        controller_handle: Handle,
        child_handle: Handle,
        diagnostic_type: DriverDiagnosticType,
        language: *const Char8,
        error_type: *mut *const Guid,
        buffer_size: *mut usize,
        buffer: *mut *mut Char16,
    ) -> Status,

    /// Null-terminated ASCII string of supported RFC 4646 language codes.
    pub supported_languages: *const Char8,
}

impl DriverDiagnostics2Protocol {
    pub const GUID: Guid = guid!("4d330321-025f-4aac-90d8-5ed900173b63");
}

#[derive(Debug)]
#[repr(C)]
pub struct ComponentName2Protocol {
    pub get_driver_name: unsafe extern "efiapi" fn(
        this: *const Self,
        language: *const u8,
        driver_name: *mut *const u16,
    ) -> Status,
    pub get_controller_name: unsafe extern "efiapi" fn(
        this: *const Self,
        controller_handle: Handle,
        child_handle: Handle,
        language: *const u8,
        controller_name: *mut *const u16,
    ) -> Status,
    pub supported_languages: *const u8,
}

impl ComponentName2Protocol {
    pub const GUID: Guid = guid!("6a7a5cff-e8d9-4f70-bada-75ab3025ce14");

    /// GUID of the original `EFI_COMPONENT_NAME_PROTOCOL`. This protocol was
    /// deprecated in UEFI 2.1 in favor of the new
    /// `EFI_COMPONENT_NAME2_PROTOCOL`. The two protocols are identical
    /// except the encoding of supported languages changed from ISO 639-2 to RFC
    /// 4646.
    pub const DEPRECATED_COMPONENT_NAME_GUID: Guid = guid!("107a772c-d5e1-11d4-9a46-0090273fc14d");
}

#[derive(Debug)]
#[repr(C)]
pub struct ServiceBindingProtocol {
    pub create_child:
        unsafe extern "efiapi" fn(this: *mut Self, child_handle: *mut Handle) -> Status,
    pub destroy_child: unsafe extern "efiapi" fn(this: *mut Self, child_handle: Handle) -> Status,
}

newtype_enum! {
    /// Action that a driver reports with
    /// [`PlatformToDriverConfigurationProtocol::response`].
    pub enum PlatformConfigurationAction: i32 => {
        /// The controller is usable with the updated configuration.
        NONE               = 0,
        /// The controller is not usable and must be stopped.
        STOP_CONTROLLER    = 1,
        /// The controller must be restarted before it can be used again.
        RESTART_CONTROLLER = 2,
        /// The platform must be restarted before the controller can be used
        /// again.
        RESTART_PLATFORM   = 3,
        /// The controller is usable with the updated configuration, but saving
        /// it to the driver's NVRAM store failed.
        NVRAM_FAILED       = 4,
        /// The driver does not support the parameter block format.
        UNSUPPORTED_GUID   = 5,
        MAXIMUM            = 6,
    }
}

/// Lets a driver query configuration information from the platform in its
/// `Start()` function.
///
/// See UEFI 2.11 section 11.7.
#[derive(Debug)]
#[repr(C)]
pub struct PlatformToDriverConfigurationProtocol {
    /// Returns the parameter block at `instance` for a controller.
    ///
    /// The platform owns the returned GUID and parameter block. Every
    /// successful call must be followed by a call to `response`.
    pub query: unsafe extern "efiapi" fn(
        this: *const Self,
        controller_handle: Handle,
        child_handle: Handle,
        instance: *const usize,
        parameter_type_guid: *mut *const Guid,
        parameter_block: *mut *mut c_void,
        parameter_block_size: *mut usize,
    ) -> Status,

    /// Tells the platform which action the driver took for the parameter
    /// block that `query` returned.
    pub response: unsafe extern "efiapi" fn(
        this: *mut Self,
        controller_handle: Handle,
        child_handle: Handle,
        instance: *const usize,
        parameter_type_guid: *const Guid,
        parameter_block: *const c_void,
        parameter_block_size: usize,
        configuration_action: PlatformConfigurationAction,
    ) -> Status,
}

impl PlatformToDriverConfigurationProtocol {
    pub const GUID: Guid = guid!("642cd590-8059-4c0a-a958-c5ec07d23c4b");
}

/// Parameter block for DMTF SM CLP commands, returned by
/// [`PlatformToDriverConfigurationProtocol::query`].
///
/// See UEFI 2.11 section 11.7.4.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct ConfigureClpParameterBlk {
    /// Null-terminated UTF-8 CLP command line, allocated by the platform.
    pub clp_command: *const Char8,
    /// Length of `clp_command` in bytes.
    pub clp_command_length: u32,
    /// Null-terminated UTF-8 CLP return status, allocated and filled in by
    /// the driver.
    pub clp_return_string: *mut Char8,
    /// Length of `clp_return_string` in bytes.
    pub clp_return_string_length: u32,
    /// SM CLP command status.
    pub clp_cmd_status: u8,
    /// SM CLP processing error value.
    pub clp_error_value: u8,
    /// SM CLP message code. Bit 15 is the OEM message code flag.
    pub clp_msg_code: u16,
}

impl ConfigureClpParameterBlk {
    /// Parameter type GUID of this parameter block
    /// (`EFI_PLATFORM_TO_DRIVER_CONFIGURATION_CLP_GUID`).
    pub const GUID: Guid = guid!("345ecc0e-0cb6-4b75-bb57-1b129c47333e");
}

/// Reports the latest UEFI specification version that a driver conforms to.
///
/// Required for drivers on PCI and other plug-in cards. See UEFI 2.11 section
/// 11.8.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct DriverSupportedEfiVersionProtocol {
    /// Size of the entire structure in bytes.
    pub length: u32,
    /// Version in the format of `EFI_SPECIFICATION_VERSION`.
    pub firmware_version: u32,
}

impl DriverSupportedEfiVersionProtocol {
    pub const GUID: Guid = guid!("5c198761-16a8-4e69-972c-89d67954f81d");
}

/// Gives a driver a higher precedence in `ConnectController()` than the
/// drivers of [`BusSpecificDriverOverrideProtocol`].
///
/// See UEFI 2.11 section 11.9.
#[derive(Debug)]
#[repr(C)]
pub struct DriverFamilyOverrideProtocol {
    /// Returns the version of the driver. Drivers with higher values have a
    /// higher precedence.
    pub get_version: unsafe extern "efiapi" fn(this: *const Self) -> u32,
}

impl DriverFamilyOverrideProtocol {
    pub const GUID: Guid = guid!("b1ee129e-da36-4181-91f8-04a4923766a7");
}

newtype_enum! {
    /// Health status of a controller, returned by
    /// [`DriverHealthProtocol::get_health_status`].
    pub enum DriverHealthStatus: i32 => {
        /// The controller is healthy.
        HEALTHY                = 0,
        /// The controller requires a call to
        /// [`DriverHealthProtocol::repair`].
        REPAIR_REQUIRED        = 1,
        /// The controller requires configuration changes by the user, for
        /// example through the HII form of the returned HII handle. That form
        /// is the first enabled form in the formset class
        /// [`FormBrowser2Protocol::DRIVER_HEALTH_FORMSET_GUID`].
        ///
        /// [`FormBrowser2Protocol::DRIVER_HEALTH_FORMSET_GUID`]: crate::protocol::hii::form_browser::FormBrowser2Protocol::DRIVER_HEALTH_FORMSET_GUID
        CONFIGURATION_REQUIRED = 2,
        /// The controller failed and cannot be repaired.
        FAILED                 = 3,
        /// The controller must be disconnected and connected again.
        RECONNECT_REQUIRED     = 4,
        /// The platform must be rebooted.
        REBOOT_REQUIRED        = 5,
    }
}

/// Warning or error message of a controller, returned by
/// [`DriverHealthProtocol::get_health_status`].
///
/// Lists of messages end with an entry whose `hii_handle` is null.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct DriverHealthHiiMessage {
    /// HII handle of the string package that contains `string_id`.
    pub hii_handle: HiiHandle,
    pub string_id: StringId,
    /// Numeric code of the message, or 0 if not specified.
    pub message_code: u64,
}

/// Reports the health of the controllers that a driver manages, and repairs
/// them.
///
/// See UEFI 2.11 section 11.10.
#[derive(Debug)]
#[repr(C)]
pub struct DriverHealthProtocol {
    /// Returns the health status of a controller, or the combined status of
    /// all controllers that the driver manages if `controller_handle` is null.
    ///
    /// The caller must free the returned `message_list` with `FreePool()`.
    pub get_health_status: unsafe extern "efiapi" fn(
        this: *const Self,
        controller_handle: Handle,
        child_handle: Handle,
        health_status: *mut DriverHealthStatus,
        message_list: *mut *mut DriverHealthHiiMessage,
        form_hii_handle: *mut HiiHandle,
    ) -> Status,

    /// Repairs a controller. The driver may report the progress through
    /// `repair_notify`.
    pub repair: unsafe extern "efiapi" fn(
        this: *mut Self,
        controller_handle: Handle,
        child_handle: Handle,
        repair_notify: Option<unsafe extern "efiapi" fn(value: usize, limit: usize) -> Status>,
    ) -> Status,
}

impl DriverHealthProtocol {
    pub const GUID: Guid = guid!("2a534210-9280-41d8-ae79-cada01a2b127");
}

/// Gets and sets dynamic state information of an adapter, such as its media
/// state.
///
/// Each information block type is identified by a GUID. See UEFI 2.11 section
/// 11.11.
#[derive(Debug)]
#[repr(C)]
pub struct AdapterInformationProtocol {
    /// Returns the information block of type `information_type`. The caller
    /// must free it with `FreePool()`.
    pub get_information: unsafe extern "efiapi" fn(
        this: *const Self,
        information_type: *const Guid,
        information_block: *mut *mut c_void,
        information_block_size: *mut usize,
    ) -> Status,

    /// Sets the information block of type `information_type`.
    pub set_information: unsafe extern "efiapi" fn(
        this: *mut Self,
        information_type: *const Guid,
        information_block: *const c_void,
        information_block_size: usize,
    ) -> Status,

    /// Returns the array of supported information type GUIDs. The caller must
    /// free it with `FreePool()`.
    pub get_supported_types: unsafe extern "efiapi" fn(
        this: *const Self,
        info_types_buffer: *mut *mut Guid,
        info_types_buffer_count: *mut usize,
    ) -> Status,
}

impl AdapterInformationProtocol {
    pub const GUID: Guid = guid!("e5dd1403-d622-c24e-8488-c71b17f5e802");
}

/// Network media state information block of [`AdapterInformationProtocol`].
///
/// See UEFI 2.11 section 11.12.1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct AdapterInfoMediaState {
    /// `SUCCESS` if media is attached, `NOT_READY` if media is reattaching,
    /// or `NO_MEDIA` if no media is attached.
    pub media_state: Status,
}

impl AdapterInfoMediaState {
    pub const GUID: Guid = guid!("d7c74207-a831-4a26-b1f5-d193065ce8b6");
}

/// Network boot information block of [`AdapterInformationProtocol`], for
/// iSCSI and FCoE host bus adapters.
///
/// See UEFI 2.11 section 11.12.2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct AdapterInfoNetworkBoot {
    /// The adapter supports booting from iSCSI IPv4 targets.
    pub iscsi_ipv4_boot_capability: Boolean,
    /// The adapter supports booting from iSCSI IPv6 targets.
    pub iscsi_ipv6_boot_capability: Boolean,
    /// The adapter supports booting from FCoE targets.
    pub fcoe_boot_capability: Boolean,
    /// The adapter supports an offload engine for iSCSI or FCoE boot.
    pub offload_capability: Boolean,
    /// The adapter supports multipath I/O for iSCSI boot.
    pub iscsi_mpio_capability: Boolean,
    /// The adapter is configured to boot from iSCSI IPv4 targets.
    pub iscsi_ipv4_boot: Boolean,
    /// The adapter is configured to boot from iSCSI IPv6 targets.
    pub iscsi_ipv6_boot: Boolean,
    /// The adapter is configured to boot from FCoE targets.
    pub fcoe_boot: Boolean,
}

impl AdapterInfoNetworkBoot {
    pub const GUID: Guid = guid!("1fbd2960-4130-41e5-94ac-d2cf037fb37c");
}

/// SAN MAC address information block of [`AdapterInformationProtocol`], for
/// FCoE-aware network adapters.
///
/// See UEFI 2.11 section 11.12.3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct AdapterInfoSanMacAddress {
    /// Fabric-provided MAC address that the adapter port got after the fabric
    /// login.
    pub san_mac_address: MacAddress,
}

impl AdapterInfoSanMacAddress {
    pub const GUID: Guid = guid!("114da5ef-2cf1-4e12-9bbb-c470b55205d9");
}

/// UNDI IPv6 support information block of [`AdapterInformationProtocol`].
///
/// See UEFI 2.11 section 11.12.4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct AdapterInfoUndiIpv6Support {
    /// The UNDI supports IPv6 traffic.
    pub ipv6_support: Boolean,
}

impl AdapterInfoUndiIpv6Support {
    pub const GUID: Guid = guid!("4bd56be3-4975-4d8a-a0ad-c491204b5d4d");
}

/// Network media type information block of [`AdapterInformationProtocol`].
///
/// See UEFI 2.11 section 11.12.5.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct AdapterInfoMediaType {
    /// 1 for an Ethernet adapter, 2 for an Ethernet wireless adapter. Other
    /// values are reserved.
    pub media_type: u8,
}

impl AdapterInfoMediaType {
    pub const GUID: Guid = guid!("8484472f-71ec-411a-b39c-62cd94d9916e");
}

/// Coherent Device Attribute Table (CDAT) information block of
/// [`AdapterInformationProtocol`], for CXL and similar devices.
///
/// Named `EFI_ADAPTER_INFO_CDAT_TYPE_TYPE` in the spec. See UEFI 2.11 section
/// 11.12.6.
#[derive(Debug)]
#[repr(C)]
pub struct AdapterInfoCdatType {
    /// Size of `cdat` in bytes.
    pub cdat_size: usize,
    /// CDAT structures.
    pub cdat: [u8; 0],
}

impl AdapterInfoCdatType {
    pub const GUID: Guid = guid!("77af24d1-b6f0-42b9-83f5-8fe6e83eb6f0");
}

// Compile-time ABI checks.
const _: () = {
    assert!(size_of::<AdapterInfoMediaState>() == size_of::<usize>());
    assert!(size_of::<AdapterInfoNetworkBoot>() == 8);
    assert!(size_of::<AdapterInfoSanMacAddress>() == 32);
    assert!(size_of::<AdapterInfoUndiIpv6Support>() == 1);
    assert!(size_of::<AdapterInfoMediaType>() == 1);
    assert!(size_of::<AdapterInfoCdatType>() == size_of::<usize>());
};
