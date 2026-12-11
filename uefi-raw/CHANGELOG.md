# uefi-raw - [Unreleased]

## Added
- `Revision::EFI_2_110`.
- `BootServices::SIGNATURE` and `RuntimeServices::SIGNATURE`.
- `LocateSearchType`.
- `OpenProtocolAttributes`.
- `RuntimeServices::OPTIONAL_PTR`.
- `VariableVendor::HARDWARE_ERROR_VARIABLE`.
- `OsIndications`.
- `boot_manager` module with `LoadOption`, `LoadOptionAttributes`, and
  `BootOptionSupport`.
- `boot_manager::{KeyOption, BootKeyData}`.
- `ImageEntryPointFn`.
- `Status::{NETWORK_UNREACHABLE, HOST_UNREACHABLE, PROTOCOL_UNREACHABLE,
  PORT_UNREACHABLE, CONNECTION_FIN, CONNECTION_RESET, CONNECTION_REFUSED}`.
- `MemoryAttributesTable` and `MemoryAttributesFlags`.
- `ConformanceProfilesTable` and
  `ConfigurationTable::CONFORMANCE_PROFILES_GUID`.
- Debug support table types in `table::debug_image_info`.
- `SystemResourceTable` (ESRT), `SystemResourceEntry`, and `EsrtFwType`.
- `ConfigurationTable::DTB_GUID`.
- `MemoryRangeCapsule`, `MemoryRange`, `MemoryRangeCapsuleResult`, and
  `ConfigurationTable::MEMORY_RANGE_CAPSULE_GUID`.
- `CapsuleResultVariableHeader`, `CapsuleResultVariableFmp`,
  `CapsuleResultVariableJson`, and `VariableVendor::CAPSULE_REPORT`.
- `JsonCapsuleHeader`, `JsonConfigDataItem`, `JsonCapsuleConfigData`, and
  `ConfigurationTable::{JSON_CONFIG_DATA_GUID, JSON_CAPSULE_DATA_GUID,
  JSON_CAPSULE_RESULT_GUID}`.
- `FirmwareManagementCapsuleHeader::GUID`.
- `HashProtocol`.
- `Hash2Protocol`.
- `WinCertificate`, `WinCertificateEfiPkcs115`, `WinCertificateUefiGuid`, and
  `CertBlockRsa2048Sha256` in the new `secure_boot` module.
- `VariableAuthentication2`, `VariableAuthentication3`,
  `VariableAuthentication3CertId`, and `VariableAuthentication3Nonce`.
- `SignatureList`, `SignatureData`, `SignatureType`, `CertX509Sha256`,
  `CertX509Sha384`, `CertX509Sha512`, and `CertX509Sm3`.
- `VariableVendor::DEVICE_SECURITY_DATABASE`.
- `ImageExecutionInfoTable`, `ImageExecutionInfo`, and
  `ImageExecutionAction`.
- `Pkcs7VerifyProtocol`.
- `FirmwareImageAuthentication`.
- `LoadedImageProtocol::{REVISION, DEVICE_PATH_GUID}`.
- `DeferredImageLoadProtocol`.
- `PlatformDriverOverrideProtocol`.
- `BusSpecificDriverOverrideProtocol`.
- `DriverDiagnostics2Protocol`.
- `PlatformToDriverConfigurationProtocol`.
- `DriverSupportedEfiVersionProtocol`.
- `DriverFamilyOverrideProtocol`.
- `DriverHealthProtocol`.
- `AdapterInformationProtocol`.
- `AdapterInformationProtocol` information blocks: `AdapterInfoMediaState`,
  `AdapterInfoNetworkBoot`, `AdapterInfoSanMacAddress`,
  `AdapterInfoUndiIpv6Support`, `AdapterInfoMediaType`, and
  `AdapterInfoCdatType`.
- `DebugSupportProtocol`.
- `DebugPortProtocol`.
- `DecompressProtocol`.
- `RegularExpressionProtocol`.
- `BootManagerPolicyProtocol`.
- `ScanCode`.
- `SimpleTextOutputForegroundColor` and `SimpleTextOutputBackgroundColor`.
- `SimpleTextOutputDrawingChar`.
- `AbsolutePointerStateActiveButtons`.
- `SerialIoProtocol_1_1::TERMINAL_DEVICE_TYPE_GUID`.
- `HiiPackageType`.
- `HiiDevicePathPackageHdr`, `HiiGuidPackageHdr`, and `HiiKeyboardPackageHdr`.
- `HiiSimpleFontPackageHdr`, `NarrowGlyph`, and `WideGlyph`.
- `HiiFontPackageHdr` and the glyph blocks of the font package.
- `HiiStringPackageHdr` and the string blocks of the string package.
- `HiiImagePackageHdr` and the image blocks and palette records of the image
  package.
- `protocol::hii::animation` with the animation package data types.
- `KeyDescriptorAffectedAttribute`.
- `table::boot::event_group::HII_SET_KEYBOARD_LAYOUT`.
- `HiiPackageListProtocol`.
- `HiiImageDecoderProtocol`.
- `HiiFontGlyphGeneratorProtocol`.
- `ConfigKeywordHandlerError`.
- HII formset class GUIDs on `FormBrowser2Protocol` and
  `IfrFormMapMethod::STANDARD_FORM_GUID`.
- `IfrSpanFlags` and the `IfrDefaultStore::DEFAULT_CLASS_*` default store
  identifiers.
- `device_path::messaging::{UartFlowControl, UartFlowControlMap}` and
  `device_path::messaging::Vendor::UART_FLOW_CONTROL`.
- `device_path::messaging::Sas` and `device_path::messaging::Vendor::SAS`.
- `SimpleFileSystemProtocol::REVISION`.
- `ScsiIoTargetStatus::ACA_ACTIVE` and `ScsiIoTargetStatus::TASK_ABORTED`.
- `NvmExpressFusedOperation`.
- `EraseBlockProtocol`.
- `BlockIoCryptoProtocol`.
- `TapeIoProtocol` and `TapeHeader`.
- `SdMmcPassThruProtocol`.
- `RamDiskProtocol`.
- `UfsDeviceConfigProtocol`.
- `NvdimmLabelProtocol` and the Label Storage Area types.
- BTT layout types `BttInfoBlock`, `BttMapEntry`, and `BttFlog`.
- `GptHeader`.
- `MasterBootRecord`.
- `SimpleNetworkProtocol::REVISION`, `NetworkMode::MAX_MCAST_FILTER_COUNT`, and
  `Ip4Config2InterfaceInfo::NAME_SIZE`.
- `ManagedNetworkProtocol`.
- `Ip4Protocol`.
- `Ip6Protocol`.
- `Ip6ConfigProtocol`.
- `ArpProtocol`.
- `VlanConfigProtocol`.
- `NetworkInterfaceIdentifierProtocol`.
- `Udp4Protocol`.
- `Dhcp6Protocol`.
- `Udp6Protocol`.
- `Dns4Protocol`.
- `Dns6Protocol`.
- `Mtftp4Protocol`.
- `Mtftp6Protocol`.
- `HttpConnectRequestData`.
- `TlsProtocol` and its session data types.
- `HttpUtilitiesProtocol`.
- `HttpBootCallbackProtocol`.
- `PxeBaseCodeProtocol::{REVISION, BOOT_LAYER_MASK, BOOT_LAYER_INITIAL}`,
  `PxeBaseCodeMode::{MAX_ARP_ENTRIES, MAX_ROUTE_ENTRIES, DEFAULT_TTL,
  DEFAULT_TOS}`, and `PxeBaseCodeIpFilter::MAX_IPCNT`.
- `PxeBaseCodeCallbackProtocol`.
- `IScsiInitiatorNameProtocol`.
- `RestProtocol`.
- `RestExProtocol` and related types.
- `RestJsonStructureProtocol` and related types.
- `RngAlgorithmType::ALGORITHM_ARM_RNDR`.
- `Usb2HostControllerProtocol::{MAX_BULK_BUFFER_NUM, MAX_ISO_BUFFER_NUM,
  MAX_ISO_BUFFER_NUM1}`.
- `FirmwareManagementUpdateImageProgressFn`.
- `ShellStatus`.
- `ShellProtocol::{MAJOR_VERSION, MINOR_VERSION}`.
- `ShellDynamicCommandProtocol`.
- `protocol::tcg::EventType::{EFI_SPDM_DEVICE_POLICY,
  EFI_SPDM_DEVICE_AUTHORITY}`.
- `Tcg2Event` and `Tcg2EventHeader::VERSION`.
- `Tcg2FinalEventsTable` and `ConfigurationTable::TCG2_FINAL_EVENTS_GUID`.
- `CcMeasurementProtocol`.
- `CcFinalEventsTable` and `ConfigurationTable::CC_FINAL_EVENTS_GUID`.
- `UsbFunctionIoProtocol`.
- `dxe_services` module with the GCD types `GcdMemoryType`, `GcdIoType`,
  `GcdAllocateType`, `GcdMemorySpaceDescriptor`, and `GcdIoSpaceDescriptor`.
- `DxeServicesTable`.
- `hob` module with `HobType` and `HobGenericHeader`.
- `BootMode` and `HobHandoffInfoTable`.
- `HobMemoryAllocationHeader`, `HobMemoryAllocation`,
  `HobMemoryAllocationStack`, `HobMemoryAllocationBspStore`, and
  `HobMemoryAllocationModule`.
- `ResourceType`, `ResourceAttributeType`, `HobResourceDescriptor`, and
  `HobResourceDescriptor2`.
- `HobFirmwareVolume`, `HobFirmwareVolume2`, and `HobFirmwareVolume3`.
- `HobGuidType`, `HobCpu`, `HobMemoryPool`, and `HobUefiCapsule`.
- `MpServicesProtocol`.
- `protocol::i2c` with `I2cOperation`, `I2cOperationFlags`,
  `I2cRequestPacket`, `I2cDevice`, and `I2cControllerCapabilities`.
- `I2cMasterProtocol`.
- `I2cHostProtocol`.
- `I2cIoProtocol`.
- `I2cBusConfigurationManagementProtocol`.
- `I2cEnumerateProtocol`.
- `SpiConfigurationProtocol` and related types.
- `LegacySpiControllerProtocol`.
- `SpiIoProtocol` and related types.
- `SpiHcProtocol` and `SpiHcAttributes`.
- `SpiNorFlashProtocol`.
- `LegacySpiFlashProtocol`.
- `SioProtocol`, `SioRegisterModify`, `AcpiResourceHeaderPtr`,
  `AcpiSmallResourceHeader`, and `AcpiLargeResourceHeader`.
- `SioControlProtocol`.
- `IsaHcProtocol`.
- `PciRootBridgeIoProtocolPciAddress`.
- `PciHostBridgeResourceAllocationProtocol`.
- `PciHostBridgeResourceAllocationProtocol::ENUMERATION_COMPLETE_GUID`.
- `PciPlatformProtocol` and `PciPlatformProtocol::OVERRIDE_GUID`.
- `IncompatiblePciDeviceSupportProtocol`.
- `PciHotPlugInitProtocol`.
- `PciHotPlugRequestProtocol`.

## Changed
- **Breaking**: The `search_ty` parameter of
  `BootServices::{locate_handle, locate_handle_buffer}` is now a
  `LocateSearchType` instead of an `i32`.
- **Breaking**: The `attributes` parameter of `BootServices::open_protocol`
  and `OpenProtocolInformationEntry::attributes` are now
  `OpenProtocolAttributes` instead of `u32`.
- **Breaking**: `InputKey::scan_code` is now a `ScanCode` instead of a `u16`.
  `ScanCode` implements `Default`, which is `ScanCode::NULL`.
- **Breaking**: `AbsolutePointerState::active_buttons` is now an
  `AbsolutePointerStateActiveButtons` instead of a `u32`.
- **Breaking**: `KeyDescriptor::affected_attribute` is now a
  `KeyDescriptorAffectedAttribute` instead of a `u16`.
- **Breaking**: The `progress_err` parameter of
  `ConfigKeywordHandlerProtocol::{set_data, get_data}` is now a
  `*mut ConfigKeywordHandlerError` instead of a `*mut u32`.
- **Breaking**: `IfrSpan::flags` is now an `IfrSpanFlags` instead of a `u8`.
- **Breaking**: Moved `SERVICE_BINDING_GUID` from `TlsConfigurationProtocol` to
  `TlsProtocol`, where the spec defines it.
- **Breaking**: The `event` parameter of `Tcg2Protocol::hash_log_extend_event`
  is now a `*const Tcg2Event` instead of a `*const c_void`.

## Removed


# uefi-raw - v0.18.0 (2026-12-06)

This release adds bindings for several protocols, such as PCI I/O, SMBIOS,
TCP6, and EDID override, and GUID constants for standard event groups and
configuration tables. Many protocol pointer declarations now express who
writes through a pointer and who owns the pointee, as described in
`api_guidelines.md`. Breaking changes are listed under `## Changed`, most
notably the MSRV bump to 1.95.

## Added

- `PciIoProtocol` and supporting types under `protocol::pci::io`.
- `SmbiosProtocol`, `SecurityArchProtocol`, `Security2ArchProtocol`, and `StatusCodeProtocol`.
- Standard UEFI and PI event group GUID constants under `table::boot::event_group`.
- Standard configuration table GUID constants on `table::configuration::ConfigurationTable`.
- `RtPropertiesTable`, `RtSupported`, and
  `ConfigurationTable::RT_PROPERTIES_GUID`.
- `PartitionInfoProtocol` and MBR/GPT partition record types under `protocol::disk`.
- `Tcp6Protocol` and supporting types under `protocol::network::tcp6`.
- `EdidActiveProtocol`.
- `EdidOverrideProtocol`.
- `LastAttemptStatus`.
- Terminal GUIDs `PC_ANSI`, `VT_100`, `VT_100_PLUS`, and `VT_UTF8` on
  `device_path::messaging::Vendor`.
- `Clone`, `Copy`, `Default`, `PartialEq`, `Eq`, and `Hash` derives for
  `Ip4ConfigData` and `Ip4IcmpType`.

## Changed
- **Breaking**: MSRV increased to 1.95.
- **Breaking**: Changed ABI of c-variadic function pointers from `extern "C"`
  to `extern "efiapi"`.
- **Breaking**: `udp_read()`'s `header_size` parameter is now mutable. The spec
  declares it as in but EDK2 may shrink if the payload is too small to fill in a
  whole header.
- **Breaking**: All functions of `SimpleNetworkProtocol` except
  `multicast_ip_to_mac` take `this` as `*mut Self`, as they change the state of
  the driver.
- **Breaking**: The `buffer` parameter of `SimpleNetworkProtocol::transmit` is
  now `*mut c_void`, as the driver fills in the media header.
- **Breaking**: The `this` parameter of `Dhcp4Protocol::build` and
  `Dhcp4Protocol::parse` is now `*const`, as neither function changes the
  driver state.
- **Breaking**: Renamed `Tcp4FragmentData::fragment_buf` to `fragment_buffer`,
  now a `*mut c_void`, and `Tcp4ReceiveData::urgent` to `urgent_flag`, to match
  the spec.
- **Breaking**: `Tcp4Protocol::get_mode_data` takes `this` as `*const Self`, as
  it only reads state, and its `managed_network_config_data` parameter is now a
  `*mut ManagedNetworkConfigData` instead of `*mut c_void`.
- **Breaking**: `ExtScsiPassThruMode::attributes` is now of the new type
  `ExtScsiPassThruAttributes` instead of `u32`.
- **Breaking**: `HiiGlyphInfo` is now packed to match EDK2, which declares it
  inside `#pragma pack(1)`. The font package embeds it at odd offsets.
- **Breaking**: Renamed `PortFeature::OVER_CURRENT_CHARGE` to
  `OVER_CURRENT_CHANGE` to match `EfiUsbPortOverCurrentChange`.
- **Breaking**: The `lang_id_table` parameter of
  `UsbIoProtocol::get_supported_languages` is now `*mut *const u16`, as the
  table is owned by the firmware.
- **Breaking**: `MemoryAttributeProtocol::{set_memory_attributes,
  clear_memory_attributes}` take `this` as `*mut Self`, as they change the
  memory attributes.
- **Breaking**: Pointer fields to firmware-owned structures are `*mut` again,
  following `api_guidelines.md`. The firmware may change these structures in
  any call that changes the state of the protocol, so whether they are constant
  depends on the context. Consumers that only read them can use `cast_const()`.
  This affects the `mode` fields of
  `AbsolutePointerProtocol`, `SimplePointerProtocol`,
  `SimpleTextOutputProtocol`, `GraphicsOutputProtocol`, `SerialIoProtocol`,
  `SimpleNetworkProtocol`, `PxeBaseCodeProtocol`, `AtaPassThruProtocol`, and
  `NvmExpressPassThruProtocol`, as well as
  `ExtScsiPassThruProtocol::passthru_mode`, `GraphicsOutputProtocolMode::info`,
  `{BlockIoProtocol, BlockIo2Protocol}::media`,
  `{EdidDiscoveredProtocol, EdidActiveProtocol}::edid`,
  `Ip4ModeData::{group_table, route_table, icmp_type_list}`, and
  `Dhcp4ModeData::reply_packet`.
- **Breaking**: `FirmwareImageDescriptor::last_attempt_status` is now a
  `LastAttemptStatus` instead of a `u32`.
- **Breaking**: `RuntimeServices::reset_system` now returns `()` instead of
  `!`. After `ExitBootServices()`, firmware that does not support it returns,
  which was undefined behavior.

## Fixed
- `Time`'s `Display` implementation printed the time zone with the wrong sign.
  The spec defines `Localtime = UTC - TimeZone`, so `480` is UTC-8, not UTC+8.
- The documentation of `Ip4ConfigData::{receive_timeout, transmit_timeout}`
  stated milliseconds, but the unit is microseconds.

## Removed


# uefi-raw - v0.17.0 (2026-09-21)

Most of this release is the outcome of an LLM-assisted audit of the crate
against UEFI 2.11 and the EDK2 headers. Accordingly, the bulk of the entries
below are pointer declarations that now express who writes through a pointer and
who owns the pointee, as described in `api_guidelines.md`. None of them change
the ABI or the memory that the firmware sees, so adapting to them usually means
adding or dropping a `cast_mut()`/`cast_const()`. Everything under `## Changed`
is breaking.

We use LLMs to find problems, not to write code we do not understand. Nothing
unreviewed lands in this crate.

## Added
- HII Internal Forms Representation (IFR) bindings in `protocol::hii::ifr`.
- `EdidDiscoveredProtocol`.
- `MemoryAttribute::HOT_PLUGGABLE` (UEFI 2.11) and
  `HttpStatusCode::STATUS_429_TOO_MANY_REQUESTS`.
- `Clone` and `Copy` derives for `PciRootBridgeIoAccess`.

## Fixed
- `IpAddress::new_v4` and the corresponding `From` impl left 12 of the 16 union
  bytes uninitialized, which is undefined behavior.
- `EdkiiIommuAttribute::INVALID_FOR_ALLOCATE_BUFFER` was always `0`, because
  `from_bits_truncate` drops every bit that is not a named attribute.

## Changed

### Callee-allocated results are `*mut`, as the caller must free them
- The pool-allocating functions of `DevicePathUtilitiesProtocol`,
  `DevicePathToTextProtocol` and `DevicePathFromTextProtocol`.
- `device_path` of `build_device_path` of `ExtScsiPassThruProtocol`,
  `AtaPassThruProtocol` and `NvmExpressPassThruProtocol`.
- `info` of `GraphicsOutputProtocol::query_mode`.
- The result strings of `ConfigKeywordHandlerProtocol::get_data`,
  `HiiConfigAccessProtocol::extract_config` and
  `HiiConfigRoutingProtocol::{extract_config, export_config, block_to_config,
  get_alt_cfg}`.
- `ShellProtocol::{get_device_path_from_file_path,
  get_file_path_from_device_path, get_file_info}`, plus `ShellFileHandle`,
  which is now `*mut c_void` like the other opaque handles.
- `host_addr` of `PciRootBridgeIoProtocol::allocate_buffer`, which is writable
  memory owned by the caller.

### Pointers whose pointee the firmware writes are `*mut`
- `data` of `Usb2HostControllerProtocol::{bulk_transfer, isochronous_transfer,
  async_isochronous_transfer}` is `*const *mut c_void`. The buffers are
  `IN OUT`; the controller writes received data into them.
- `target` of `ExtScsiPassThruProtocol::get_target_lun` and
  `ScsiIoProtocol::get_device_location` is `*const *mut u8`. The firmware fills
  the caller's array and only reads the pointer to it.
- `HttpRequestOrResponse::response` and `HttpAccessPoint::{ipv4_node,
  ipv6_node}`.
- The inner pointer of the outputs `registration` of
  `BootServices::register_protocol_notify`, `entry_buffer` of
  `BootServices::open_protocol_information` and `address` of
  `RuntimeServices::convert_pointer`.
- `ShellProtocol::{free_file_list, remove_dup_in_file_list}` take
  `*mut *mut ShellFileInfo`, as the shell frees the list and clears the pointer.
- The `new_packet` output of the DHCP4 callback is `*mut *mut Dhcp4Packet`, as
  the driver takes ownership of the returned packet.
- `this` of `AbsolutePointerProtocol::get_state`. The call consumes the state
  it reports: it returns `EFI_NOT_READY` unless the state changed since the
  last call, and clears the change flag. `SimplePointerProtocol::get_state`
  already declares `this` this way.

### Inputs that the firmware only reads are `*const`
- USB: `request` of `UsbIoProtocol::control_transfer`, `data` of
  `AsyncUsbTransferCallback`, and the `context` parameters of the asynchronous
  transfer functions and the callback.
- Boot services: `event_group` and `notify_ctx` of `create_event_ex`, `events`
  of `wait_for_event`, and `registration` of `locate_protocol`.
- `virtual_map` of `RuntimeServices::set_virtual_address_map`.
- `EdkiiIommuProtocol`: `host_address` of `free_buffer`, and `mapping` of
  `set_attribute` and `unmap`.
- `buffer` of `FirmwareVolumeBlock2Protocol::write`.
- DHCP4: `seed_packet` and `delete_list` of `build`, and `packet` of `parse`.
- `notify_handle` of `SimpleTextInputExProtocol::unregister_key_notify`.
- The `write_file` buffer of `ShellProtocol`.
- `this` of `SimpleTextOutputProtocol::query_mode`, which only reads the
  protocol.

### Firmware-owned memory that consumers only read is `*const`
- The mode and info pointers `SimpleNetworkProtocol::mode`,
  `AbsolutePointerProtocol::mode`, `SimpleTextOutputProtocol::mode`,
  `GraphicsOutputProtocol::mode` and `GraphicsOutputProtocolMode::info`,
  matching the other mode pointers in the crate.
- The name returned by `ShellProtocol::get_guid_name` and
  `ShellFileInfo::{full_name, file_name}`, which point into the shell.

### Types, layout and module paths
- `PxeBaseCodeSrvlist::server_type` and the `server_type` parameter of
  `PxeBaseCodeSrvlist::new` use the newtype-enum `PxeBaseCodeBootType` instead
  of `u16`.
- The callback of `UsbIoProtocol::async_interrupt_transfer` and
  `Usb2HostControllerProtocol::async_interrupt_transfer` is
  `Option<AsyncUsbTransferCallback>`. The specification marks it `OPTIONAL`,
  and NULL cancels the transfer.
- `HiiPackageListHeader` and `HiiPackageHeader` are packed, as the
  specification mandates.
- `HiiRef`, `HiiTime` and `HiiDate` moved from `protocol::hii::config` to
  `protocol::hii`, and `IfrTypeValue` moved to `protocol::hii::ifr`.

# uefi-raw - v0.16.0 (2026-08-25)

## Added
- Added the revision constants `BlockIoProtocol::{REVISION, REVISION_2,
  REVISION_3}`.
- Added `Boolean::is_true()` and  `Boolean::is_false()` for a quick conversion
  of an EFI boolean to a Rust boolean.

## Changed
- **Breaking**: `MemoryDescriptor` now has a new member to ensure correct
  layout on all non-UEFI 32-bit targets.
- **Breaking**: Corrected the `volatile` parameter of
  `ShellProtocol::get_alias` from `Boolean` to `*mut Boolean`.
- **Breaking**: The USB descriptor types in `protocol::usb` are now packed to
  match their layout in the USB specification. `ConfigDescriptor` and
  `EndpointDescriptor` previously had a too-large `size_of`.
- **Breaking**: `HiiKeyboardLayout` and `KeyDescriptor` are now packed to
  match the layout mandated by the UEFI specification. Previously, all
  `HiiKeyboardLayout` fields after `layout_length` were at wrong offsets.
- **Breaking**: `IfrTypeValue`, `HiiRef`, `HiiTime`, and `HiiDate` are now
  packed to match the size and alignment mandated by the UEFI specification.

## Removed


# uefi-raw - v0.15.1 (2026-07-11)

## Added
- Added additional derives to IOMMU types.

# uefi-raw - v0.15.0 (2026-06-21)

## Added
- Added `SimpleTextInputExProtocol`.
- Added `PciRootBridgeIoProtocolAttributes`

## Changed
- Corrected the type of the `driver_image` parameter in
  `BootServices::connect_controller` from `Handle` to `*const Handle`.
- Corrected signature of `BootServices::exit` from `!` to `Status`.
- We made changes to the `Boolean` type, especially switching to manual
  implementations of `PartialEq`, `Eq`, `PartialOrd`, `Ord`, and `Hash` to match
  the type's logical properties. If you rely on the specific bit pattern,
  please use `.0` to access the underlying value.
- Added `PxeBaseCodeDhcpV4Flags`.
- Added `PxeBaseCodeDhcpV4Packet::{DHCP_MAGIK, bootp_ident(), bootp_seconds(),
  bootp_flags(), dhcp_magik()}`.
- Added `PxeBaseCodeDhcpV6Packet::transaction_id()`.
- Added `AsRef` implementations to `PxeBaseCodePacket`.
- Added `PxeBaseCodeIpFilter::{new(), ip_list()}`.
- Added `PxeBaseCodeSrvlist::{new(), ip_addr()}`.
- `PxeBaseCodeIcmpError` and `PxeBaseCodeTftpError` now implement `Display` and
  `core::error::Error`.


# uefi-raw - v0.14.0 (2026-03-22)

## Added
- Added `Tcpv4Protocol`.
- Added `StorageSecurityCommandProtocol`.
- Added `FirmwareManagementProtocol`.
- Added `HiiFontProtocol`, `HiiFontExProtocol`.
- Added `HiiImageProtocol`, `HiiImageExProtocol`.
- Added `HiiStringProtocol`.
- Added `HiiPopupProtocol`.
- Added `FormBrowser2Protocol`.
- Added new type `SerialIoProtocolRevision`
- Added new type `SerialIoProtocol_1_1` as companion for `SerialIoProtocol`
  that includes the  `device_type_guid` parameter

## Changed
- Switched `*const Self` to `*mut Self` in `SerialIoProtocol::set_attributes()`
- Switched field `revision` in `SerialIoProtocol` from `u32` to new type
  `SerialIoProtocolRevision`


# uefi-raw - v0.13.0 (2025-11-05)

## Changed
- **Breaking:** Various uses of `bool` have been replaced with `Boolean`.
- Fixing build on <https://docs.rs/uefi>


# uefi-raw - v0.12 (2025-10-21)

## Added
- Added `AllocateType`.
- Added `PciRootBridgeIoProtocol`.
- Added `ConfigKeywordHandlerProtocol`.
- Added `HiiConfigAccessProtocol`.
- Added `::octets()` for `Ipv4Address`, `Ipv6Address`, and
  `MacAddress` to streamline the API with `core::net`.
- Added `::into_core_addr()` for `IpAddress`
- Added `::into_ethernet_addr()` for `MacAddress`
- Added `::ZERO` constant for `IpAddress`
- `Ipv4Address` and `Ipv6Address` now implement `Display`. They
  use the same formatting as `core::net::{Ipv4Addr, Ipv6Addr}`
- Added comprehensive integration with `core::net::{IpAddr, Ipv4Addr, Ipv6Addr}`
  via `From` impls to better integrate uefi-raw types `IpAddress`,
  `Ipv4Address`, and `Ipv6Address` with the Rust ecosystem.
- Added convenient `From` impls:
  - `[u8; 6]`  <--> `MacAddress`
  - `[u8; 32]`  --> `MacAddress`
  - `[u8; 4]`   --> `Ipv4Address`, `IpAddress`
  - `[u8; 16]`  --> `Ipv6Address`, `IpAddress`
- Added `HiiConfigRoutingProtocol`.

## Changed
- **Breaking:** The MSRV is now 1.85.1 and the crate uses the Rust 2024 edition.
- The documentation for UEFI protocols has been streamlined and improved.


# uefi-raw - 0.11.0 (2025-05-04)

## Added
- MSRV increased to 1.77.
- Added `Boolean` type
- Added `protocol::network::pxe` module.
- Added conversions between `MacAddress` and the `[u8; 6]` type that's more commonly used to represent MAC addresses.
- Implemented `From` conversions between the `core::net` and `uefi_raw` IP
  address types.
- Added `DiskInfoProtocol`.
- Added `ExtScsiPassThruProtocol`.
- Added `NvmExpressPassThruProtocol`.
- Added `AtaPassThruProtocol`.
- Added `DevicePathUtilitiesProtocol`.
- Added `UsbIoProtocol`.
- Added `Usb2HostControllerProtocol`.
- Added  `DevicePathProtocol::length()` properly constructing the `u16` value

## Changed
- `DevicePathProtocol` now derives
  `Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash`


# uefi-raw - 0.10.0 (2025-02-07)

As of this release, the project has been relicensed from MPL-2.0 to
Apache-2.0/MIT, to better align with the Rust crate ecosystem. (This does not
alter the license of previous releases.)
Details at <https://github.com/rust-osdev/uefi-rs/issues/1470>.

## Added

- Added `protocol::string::UnicodeCollationProtocol`.
- Added `protocol::tcg` module, containing the TCG v1 and v2 protocols.
- Added `DriverBindingProtocol`.
- Added `FirmwareVolume2Protocol`.
- Added `FirmwareVolumeBlock2Protocol`.
- Added `HiiDatabaseProtocol`.
- Added `ScsiIoProtocol`.
- Added `Default` and other common impls for HTTP types.
- Added `boot::TimerDelay`.

## Changed
- The definition of `BootServices::set_timer` now uses `TimerDelay` rather than
  a plain integer.


# uefi-raw - 0.9.0 (2024-10-23)

## Added

- Added `DeviceType` and `DeviceSubType` enums.
- Added device path node types in the `protocol::device_path` module.


# uefi-raw - 0.8.0 (2024-09-09)

## Added

- Added `PAGE_SIZE` constant.


# uefi-raw - 0.7.0 (2024-08-20)

## Added
- New `MemoryType` constants: `UNACCEPTED`, `MAX`, `RESERVED_FOR_OEM`, and
  `RESERVED_FOR_OS_LOADER`.


# uefi-raw - 0.6.0 (2024-07-02)

## Added
- Added `ResetNotificationProtocol`.

## Changed
- `maximum_capsule_size` of `query_capsule_capabilities` now takes a *mut u64 instead of a *mut usize.
- `ResetType` now derives the `Default` trait.


# uefi-raw - 0.5.2 (2024-04-19)

## Added
- Added `TimestampProtocol`.
- Added `DevicePathToTextProtocol` and `DevicePathFromTextProtocol`.


# uefi-raw - 0.5.1 (2024-03-17)

## Added
- Added `IpAddress`, `Ipv4Address`, `Ipv6Address`, and `MacAddress` types.
- Added `ServiceBindingProtocol`, `Dhcp4Protocol`, `HttpProtocol`,
  `Ip4Config2Protocol`, `TlsConfigurationProtocol`, and related types.
- Added `LoadFileProtocol` and `LoadFile2Protocol`.
- Added `firmware_storage` module.


# uefi-raw - 0.5.0 (2023-11-12)

## Added
- Added `AbsolutePointerProtocol`.
- Added `SimpleFileSystemProtocol` and related types.

## Changed
- `{install,reinstall,uninstall}_protocol_interface` now take `const` interface pointers.
- `{un}install_multiple_protocol_interfaces` are now defined as c-variadic
  function pointers. The ABI is `extern "C"` until such time as
  [`extended_varargs_abi_support`](https://github.com/rust-lang/rust/issues/100189)
  is stabilized.
