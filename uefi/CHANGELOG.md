# uefi - [Unreleased]

## Added

## Changed

## Removed


# uefi - v0.42.0 (2026-12-06)

This release adds support for `jiff` v1.x via the new `jiff10` feature and new
safe wrappers, for example for the monotonic counter and for installing and
uninstalling multiple protocol interfaces at once. It also fixes the inverted
time zone in the `jiff` and `time` conversions of `runtime::Time` and two
soundness bugs. Breaking changes are listed under `## Changed`, most notably
the MSRV bump to 1.95.

## Added

- `boot::get_next_monotonic_count` and `runtime::get_next_high_monotonic_count`,
  safe wrappers around the UEFI monotonic counter services.
- `CStr8::as_slice`, `CStr8::as_slice_with_nul`, `CStr8::num_chars`, `CStr8::is_empty`,
  `CStr8::num_bytes`, `CStr8::is_ascii`, and `Char8::is_ascii`.
- `CString16::pop`.
- `boot::install_multiple_protocol_interfaces` and
  `boot::uninstall_multiple_protocol_interfaces`, which install or remove up to
  eight protocol interfaces atomically.
- `jiff10` feature: integration of `runtime::Time` with `jiff` v1.x, analogous
  to `jiff02` for `jiff` v0.2. It provides `TryFrom` conversions between `Time`
  and `jiff::civil::DateTime` and `jiff::ZonedDateTime`.
- `proto::console::gop::EdidActive`.
- `proto::console::gop::EdidOverride`, `EdidOverrideAttributes`, and
  `EdidOverrideData`.
- `proto::console::text::ScanCode::PAUSE`.
- `proto::network::snp::SimpleNetwork::transmit_blocking`, which transmits a
  packet and waits until the network interface no longer uses the buffer.
- `proto::network::snp::SimpleNetwork::receive_blocking`, which waits until a
  packet is received, with an optional timeout.

## Changed

- **Breaking**: MSRV increased to 1.95.
- **Breaking**: `runtime::reset` now returns `()` instead of `!`. After
  `ExitBootServices()`, firmware that does not support resets returns, which
  was undefined behavior. Callers can then fall back to a platform-specific
  reset mechanism.
- **Breaking**: `proto::media::partition::GptPartitionEntry::partition_name` now
  uses `uefi_raw::Char16` (`u16`) instead of `uefi::Char16`, and `PartitionInfo`
  now wraps `uefi_raw::protocol::disk::PartitionInfoProtocol` (exposing
  `revision()` and `partition_type()` methods instead of public fields).
- Improve the debug format of `CStr8`, `CStr16`, and `CString16`.
- Preserve the leading separator in `fs::Path::parent`.
- **Breaking**: The `attributes` field of the `ExtScsiPassThruMode` returned by
  `ExtScsiPassThru::mode` is now of type `ExtScsiPassThruAttributes` instead
  of `u32`.
- **Breaking**: `MemoryProtection::{set_memory_attributes,
  clear_memory_attributes}` are now `unsafe` and take `&mut self`. Setting
  attributes can make memory of the running image inaccessible, read-only, or
  non-executable, and clearing them removes protection that other code may rely
  on.
- **Breaking**: `BlockIO2::flush_blocks_ex` and `DiskIo2::flush_disk` are now
  `unsafe`, like the other `*_ex` functions. With a token, the firmware
  completes the flush asynchronously and writes to the token after the
  function returns.
- **Breaking**: `Http::{configure, request, response}` are now `unsafe`. They
  pass raw pointers from their arguments to the firmware, which keeps using
  them for asynchronous requests after the functions return. `HttpHelper` is
  unchanged.
- **Breaking**: `runtime::{update_capsule, query_capsule_capabilities}` are
  now `unsafe`. The firmware reads each capsule according to the sizes in its
  header, which these functions cannot validate. `update_capsule` now passes
  a null scatter-gather list instead of a dangling pointer if
  `capsule_block_descriptors` is empty.
- The panic handler of the `panic_handler` feature now reports the panic via
  `log::error!` if a logger is set up and only falls back to `stdout`
  otherwise. This way, panics are visible on serial or debugcon loggers,
  also after exiting boot services or when the screen is used for graphics.
- **Breaking**: `proto::network::snp::SimpleNetwork::transmit` is now `unsafe`.
  The network interface may still read the buffer after the function returns,
  so the caller must keep it valid until it is recycled.
- **Breaking**: `proto::network::snp::SimpleNetwork::receive` now returns
  `Result<usize, Option<usize>>`. On `BUFFER_TOO_SMALL`, the error data contains
  the required buffer size.
- The documentation of `proto::console::gop::FrameBuffer` now describes how to
  use the framebuffer after exiting boot services.

## Fixed

- The conversions between `runtime::Time` and the `jiff` and `time` types
  inverted the time zone. The spec defines `Localtime = UTC - TimeZone`, so a
  UEFI time zone of `480` is the offset UTC-08:00.
- `runtime::TimeConversionError` is now also exported if only the `jiff02`
  feature is enabled. Before, it required the `time03` feature.
- `boot::exit_boot_services` now reserves space for 32 instead of 8 additional
  memory map entries, matching the Linux kernel. Before, a firmware whose
  memory map grew by more than 8 entries between the two attempts could cause
  a reset.
- `BuildNode::write_data` for `&DevicePathNode` read past the node if `out`
  was longer than the node. It now panics, like the generated implementations.
- `fs::Path` is now `#[repr(transparent)]`. Before, `Path::new` relied on
  `Path` and `CStr16` sharing a layout, which Rust did not guarantee.
- The default `MemoryMap::get` and `MemoryMapMut::get_mut` read outside of
  `buffer()` if an implementation returned inconsistent values from `len()`,
  `meta()`, and `buffer()`. They now return `None` instead.
- On aarch64, the panic handler idled with `hlt`, which raises an exception
  unless an external debugger is attached. It now uses `wfi`.
- If `print!` or `println!` failed to write, they panicked while still
  holding stdout, and the panic handler then accessed stdout again.

## Removed


# uefi - v0.41.0 (2026-09-21)

This release is dominated by a  LLM-assisted soundness audit of the safe
wrappers. Most entries below fix a place where a wrapper trusted the firmware: a
pointer that can be null, a length that can exceed the buffer it describes,
memory that the firmware may leave uninitialized, or a `BOOLEAN` that is neither
`0` nor `1`. Nearly all of those fixes are invisible to callers. The ones that
are not are listed under `## Changed`: they are breaking because a shared
reference is not sound where the firmware writes, or because a conversion that
used to panic now reports an error.

We use LLMs to find problems, not to write code we do not understand. Nothing
unreviewed lands in this crate.

## Added
- `proto::console::pointer::AbsolutePointer` and
  `proto::console::gop::EdidDiscovered`. `proto::console::pointer` re-exports
  `AbsolutePointerMode`, `AbsolutePointerModeAttributes` and
  `AbsolutePointerState`.
- `CString16::clear`, `CString16::extend` and `PathBuf::clear`.
- Exported `data_types::FromSliceUntilNulError`.

## Changed
- **Breaking**: `SimpleNetwork::{start, stop, initialize, reset, shutdown,
  receive_filters, station_address, get_interrupt_status,
  get_recycled_transmit_buffer_status}`, `BlockIO::read_blocks` and
  `BlockIO2::read_blocks_ex` take `&mut self`. The firmware updates the mode
  and media structures during these calls, which conflicted with the shared
  reference returned by `mode` and `media`.
- **Breaking**: `SimpleNetwork::transmit` takes the packet as `&mut [u8]`,
  because the firmware writes the media header into the buffer when
  `header_size` is nonzero.
- **Breaking**: `Shell::{set_current_dir, set_var}` take `&mut self`. The shell
  frees the strings returned by `current_dir` and `var` when the value changes,
  so holding one across a setter was a use after free.
- **Breaking**: `PointerMode` and `PointerState` are re-exports of
  `SimplePointerMode` and `SimplePointerState` from `uefi-raw`, instead of
  duplicates that declared the firmware's `BOOLEAN` fields as Rust `bool`,
  which is undefined behavior for any value other than `0` and `1`. The fields
  are now named as in the specification; convert a button with `bool::from`.
- **Breaking**: `Key` and `KeyData` implement `TryFrom` instead of `From` for
  the raw key types, and `Input::read_key` and `InputEx::read_key` return
  `DEVICE_ERROR` when the firmware reports a character that is not valid UCS-2.
  This previously panicked.
- **Breaking**: `FromUefi::from_uefi` is a safe function that takes the buffer
  and the number of bytes written by the firmware and returns a `Result`. It
  previously built a reference that could exceed the buffer and trusted the
  firmware to NUL-terminate the name. The required size reported by
  `File::get_info` now includes the trailing padding of the requested type.
- **Breaking**: `fs::path::Components::Item` is `&[Char16]` instead of
  `CString16`, which avoids a heap allocation during iteration. Use the new
  `CString16::extend` to collect one.
- **Breaking**: `Server::server_type` and the `server_type` parameter of
  `Server::new` take `BootstrapType` instead of `u16`.
- **Breaking**: `boot::create_event_ex` takes the event group as
  `Option<&Guid>` instead of `Option<NonNull<Guid>>`.
- Relaxed `boot::wait_for_event` to `&[Event]` and
  `runtime::set_virtual_address_map` to `&[MemoryDescriptor]`. The firmware
  only reads those inputs.

## Fixed

### Null pointers returned by the firmware
- `boot::{locate_handle, locate_handle_buffer, protocols_per_handle,
  locate_device_path}` turned them into handles or references.
- `Shell::vars`, `ShellParameters::args`, `ComponentName::{driver_name,
  controller_name, supported_languages}`, `HiiConfigRouting::export`,
  `UsbIo::supported_languages`, `PciRootBridgeIo::configuration` and
  `system::firmware_vendor` dereferenced them.

### Sizes and lengths reported by the firmware
- `boot::memory_map` trusted the reported map size, so sorting a map larger
  than its buffer read out of bounds.
- The ATA, NVMe and SCSI pass-thru response accessors trusted the transfer
  length and could return a slice pointing past the buffer.
- `GraphicsOutput::query_mode` read out of bounds when the firmware reports a
  mode info buffer smaller than `ModeInfo`.
- `DevicePathNode::from_ffi_ptr` and the functions built on it underflowed the
  node length for nodes shorter than the node header. They now panic instead.
- Parsing a TCG event log walked past the log, accepted a digest count larger
  than the header allows, accepted an event extending past the last entry, and
  overflowed the header offset arithmetic on 32-bit targets.
- The internal `make_boxed` helper deallocated with a layout that did not match
  the allocation when the firmware reported a larger size than it wrote. This
  affects `get_boxed_info`, `read_entry_boxed`, `get_variable_boxed`,
  `load_file` and `HiiDatabase::export_all_raw`.

### Uninitialized memory
- `LoadFile::load_file`, `LoadFile2::load_file` and
  `HiiDatabase::export_all_raw` returned a buffer with an uninitialized tail
  when the firmware wrote less than it reported.
- `AlignedBuffer` exposed uninitialized memory through its safe accessors and
  allocated with a zero-size layout for an empty buffer.
- The `DmaBuffer` of `Iommu::allocate_buffer` exposed uninitialized memory as
  `[u8]`, and `DiscoverInfo::new_in_buffer` left padding uninitialized.

### Firmware writing through a pointer derived from a shared reference
- `PciRootBridgeIo::{pci, memory, io}` returned a `PciIoAccess` that held a
  mutable reference into the protocol instance while a pointer to the whole
  instance was passed to the firmware.
- `UsbIo::{control_transfer, sync_bulk_receive, sync_interrupt_receive}`,
  `BaseCode::udp_read`, `HttpHelper::{request, response_first, response_more}`
  and `Output::{current_mode, modes}` handed such a pointer to firmware that
  writes through it. `HttpHelper` additionally left a token pointing into a
  dead stack frame when polling failed.

### Layout and alignment
- `system::with_config_table` built a slice from a misaligned configuration
  table.
- The `Http`, `HttpBinding` and `Ip4Config2` protocol wrappers were missing
  `repr(transparent)`, although they are created by casting a raw pointer
  provided by the firmware.
- Documented the alignment requirement of `FrameBuffer::{read_value,
  write_value}`.

### Type invariants
- `UnicodeCollation::{str_lwr, str_upr, fat_to_str}` returned a `CStr16`
  covering the whole output buffer, which violates the invariants of that type
  when the buffer is larger than the string.

### Leaks
- `boot::start_image` frees the exit data buffer that the started image may
  hand back, `HttpHelper::response_first` frees the response headers allocated
  by the driver, and `HiiConfigRouting::export` frees the result string. All
  three were leaked before.

### Panics
- `ScopedProtocol`, `TplGuard`, `HandleBuffer`, `ProtocolsPerHandle` and the
  types backed by pool memory such as `PoolString` no longer panic in release
  builds when dropped after boot services have exited. The cleanup is skipped,
  as the resources are gone together with the boot services. Debug builds still
  assert that boot services are active.
- `FileHandle` logs a failed close in `drop` instead of panicking, the
  `Display` impls of `DevicePath` and `DevicePathNode` print the size when the
  conversion to text fails, for example because the device path to text
  protocol is not installed, and `HttpHelper::response_first` replaces invalid
  UTF-8 in a response header with U+FFFD.

# uefi - v0.40.0 (2026-08-25)

## Added
- Added `proto::pi::mp::{CpuPhysicalLocation2, CPU_V2_EXTENDED_TOPOLOGY}` for
  the extended processor topology.

## Changed
- Added `char16!` const-compatible macro as convenient replacement for `Char16::try_from().unwrap()`
- `proto::debug::SystemContextARM` now contains the trailing `IFAR` field
  mandated by the spec.
- **Breaking:** The `GptPartitionAttributes::TYPE_SPECIFIC_BIT_*` constants
  now cover bits 48 to 63 as mandated by the spec, instead of bits 47 to 62.
- `boot::set_watchdog_timer` now passes the watchdog data size in bytes, as
  mandated by the spec. Previously, firmware only saw half of the data.
- `proto::usb::io::UsbIo::supported_languages` no longer returns a slice with
  twice the actual number of language IDs, whose second half was an
  out-of-bounds read.
- `proto::network::pxe::DiscoverInfo::new_in_buffer` now accounts for the
  alignment padding before the server list in its buffer size check.
  Previously, an exactly-sized buffer was written 2 bytes out of bounds.
- **Breaking:** `proto::pi::mp::ProcessorInformation` now contains the
  `extended_information` field mandated by the PI specification. Previously,
  the struct was 24 bytes too small, which firmware could write past.
- **Breaking:** The revision-gated media fields `lowest_aligned_lba`,
  `logical_blocks_per_physical_block`, and
  `optimal_transfer_length_granularity` moved from `BlockIOMedia` to
  `BlockIO` and return `None` if the protocol revision does not include
  them. Previously, they read past the media structure on old revisions.
- `DevicePath::to_pool`, `append_path`, and `append_node` now locate the
  `DevicePathUtilities` protocol by its own GUID instead of the
  `DevicePathToText` GUID.
- `UnicodeCollation::str_to_fat` now zeroes the output buffer before the
  conversion. Previously, the result could contain garbage from the
  uninitialized buffer, or reference one byte past its end.
- **Breaking:** The response accessors of `proto::ata::AtaResponse`,
  `proto::nvme::NvmeResponse` and `proto::scsi::ScsiResponse` now borrow from
  `self` instead of returning the lifetime of the underlying buffer.
- `proto::media::file::FileSystemInfo` stores `read_only` as `Boolean`
  instead of `bool`. Previously, a firmware value other than 0 or 1 produced
  an invalid `bool`.
- `mem::memory_map::MemoryMapOwned::from_initialized_mem` now rejects a
  `desc_size` that is not a multiple of the descriptor alignment, like the
  other constructors. Previously, all entries but the first were accessed
  through a misaligned reference.
- `proto::media::file::RegularFile::read` clamps the length reported by the
  firmware to the requested size. Previously, a larger value wrote past the
  end of the caller's buffer.
- `proto::network::ip4config2::Ip4Config2::get_interface_info` no longer
  forms a misaligned reference into its byte-aligned buffer.
- PCI enumeration maps the dwords of the configuration space onto its
  internal register views with `repr(C)`. Previously, the mapping relied on
  the compiler happening to keep the declaration order of those fields.

## Removed


# uefi - v0.39.0 (2026-07-11)

## Added
- Added `driver::{Driver, install}` to streamline driver development.
- Added `proto::dma::iommu::Iommu` for IOMMU-based DMA buffer management.


# uefi - v0.38.0 (2026-06-21)

## Added
- Added `proto::console::text::InputEx`.
- Added `proto::pci::PciRootBridgeIo::{supported_attributes(), attributes(),
  set_attributes(), set_attributes_with_range()}`
- Added `memory()` and `io()` address space access to `PciRootBridgeIo`
  protocol.

## Changed
- MSRV increased from 1.88 to 1.91.
- **Breaking:** The variants of `TimerTrigger` now hold a `Duration`
- **Breaking:** The `driver_image` parameter of `boot::connect_controller` is
  now a `None`-terminated slice. Callers that previously passed `None` for this
  argument should pass in `&[]` instead.
- **Breaking:** Corrected function signature of `boot::exit` to enable handling
  errors during exit.
- **Breaking:** Renamed `PciIoAccessPci` to `PciIoAccess` and added a generic
  parameter to handle the PCI configuration, IO port, and MMIO address spaces.
- **Breaking:** Replace `ArpEntry`, `DhcpV4Flags`, `DhcpV4Packet`,
  `DhcpV6Packet`, `IcmpError`, `IcmpErrorEcho`, `IcmpErrorUnion`, `IpFilter`,
  `MtftpInfo`, `Packet`, `RouteEntry`, `Server`, and `TftpError` with re-exports
  from `uefi-raw`.
- **Breaking:** Changed `ArpEntry` and `RouteEntry` to fix incorrect slicing in
  `proto::network::pxe::Mode::{arp_cache(), route_table()}`.
- **Breaking:** Changed `Server::ty` to `Server::server_type`.
- **Breaking:** Changed `TftpError::error_string` from `[u8; 127]` to `[Char8; 127]`.

## Removed
- **Breaking:** Removed the deprecated `table::cfg::*_GUID` constants. Use
  the matching `ConfigTableEntry::*_GUID` constants instead.
- **Breaking:** Removed the deprecated `VariableKey::name()` method. Use the
  public `VariableKey::name` field instead.

# uefi - v0.37.0 (2026-03-22)

## Added
- Added `proto::ata::AtaRequestBuilder::read_pio()`.
- Added `proto::shell::Shell::{var(), set_var(), vars()}`
- Added `proto::pci::root_bridge::PciRootBridgeIo::configuration()`.
- Added `proto::pci::root_bridge::PciRootBridgeIo::enumerate()`.
- Added `proto::nvme::pass_thru::NvmePassThru::broadcast()`.
- Added `proto::media::block::BlockIO2`.
- Added `proto::device_path::DevicePath::to_pool()`.
- Added `proto::device_path::DevicePathUtilities::duplicate_path()`.
- Added `proto::pci::enumeration::PciTree::device_path()`.
- Added `revision()` and `device_type_guid()` to `Serial` protocol
- Implemented `Display` for `DevicePath`, `DevicePathNode` and `ScopedProtocol`,
  enabling an easy and convenient way to visualize a device path. For example,
  this may print `PciRoot(0x0)/Pci(0x6,0x0)/MAC(525400000001,0x1)`.
  `ScopedProtocol` only implements `Display` if the underlying protocol also
  implements `Display`.
- Added `Handle::component_name()` and `Handle::device_path()` to simplify the
  common use-case of querying more information about a handle.
- Added `fs::path::Path::join()`.
- Added `Serial::read_exact()` and `Serial::write_exact()`
- `CStr16::from_bytes_with_nul()`: This is especially useful to transform the
  retrieved value from a UEFI variable into a UCS2 (CStr16) string.
- Integration of `Time` with `time` crate
  - `TryFrom`: `time::PrimitiveDateTime <--> Time` (without timezone)
  - `TryFrom`: `time::OffsetDateTime <--> Time` (with timezone)
- Integration of `Time` with `jiff` crate
  - `TryFrom`: `jiff::DateTime <--> Time` (without timezone)
  - `TryFrom`: `jiff::Zoned <--> Time` (with timezone)

## Changed
- export all `text::{input, output}::*` types
- Changed ordering of `proto::pci::PciIoAddress` to (bus -> dev -> fun -> reg -> ext_reg).
- Return request with status as error data object for `proto::ata::pass_thru::AtaDevice`.
- **Breaking:** `SimpleNetwork::wait_for_packet`
  - has been renamed to `wait_for_packet_event`
  - now returns `Result<Event>` instead of `&Event`
- **Breaking:** `Http::get_mode_data` doesn't consume a parameter anymore and instead return
  an owned value of type `HttpConfigData`
- `Input::wait_for_key_event()` now returns `Result<Event>` rather than an
  Option.
- `Pointer::wait_for_input_event()` now returns `Result<Event>` rather than an
  Option.
- **Breaking:** `boot::check_event` now consumes `&Event` rather than `Event`, removing the
  need for unnecessary `Event::unsafe_clone()`s.
- MSRV increased to 1.88.
- **Breaking:** Renamed `DevicePath::to_string()` to `DevicePath::to_string16()`
  to better differentiate with the new `to_string()` coming from the new
  `Display`.
- **Breaking:** Renamed `DevicePathNode::to_string()` to `DevicePathNode::to_string16()`
  to better differentiate with the new `to_string()` coming from the new
  `Display`.
- Fixed potential partial writes in `fmt::Write` impl for `Serial` protocol

# uefi - v0.36.1 (2025-11-05)

- Fixing build on <https://docs.rs/uefi>


# uefi - v0.36 (2025-10-21)

## Added
- Added `ConfigTableEntry::MEMORY_ATTRIBUTES_GUID` and `ConfigTableEntry::IMAGE_SECURITY_DATABASE_GUID`.
- Added `proto::usb::io::UsbIo`.
- Added `proto::pci::PciRootBridgeIo`.
- Added `proto::hii::config::ConfigKeywordHandler`.
- Added `proto::hii::config::HiiConfigAccess`.
- Added `proto::hii::config_str::ConfigurationString`.
- Added `proto::acpi::AcpiTable`.
- Added `proto::hii::database::HiiDatabase`.
- Added `proto::hii::config_str::MultiConfigurationStringIter`.
- Added `proto::hii::config_routing::HiiConfigRouting`.

## Changed
- **Breaking:** `boot::stall` now take `core::time::Duration` instead of `usize`.
- `table::cfg::*_GUID` constants now deprecated. Use `ConfigTableEntry::*_GUID` instead.
- `system::with_config_table`, `system::with_stdin`, `system::with_stdout` and `system::with_stderr`
  now take mutably closure.
- **Breaking:** The MSRV is now 1.85.1 and the crate uses the Rust 2024 edition.
- **Breaking:** All public APIs related to networking now use
  `core::net::{IpAddr, Ipv4Addr, Ipv6Addr}`, i.e., the types from the standard
  library.
  - This especially affects the SNP and PXE protocols
  - The new design makes writing network code much simpler.
- **Breaking:** Removed type `IpAddress`. In case you still need a low-level
  EFI compatible type please use `IpAddress` from `uefi-raw`.
- The documentation in `lib.rs` now provides guidance on how to select features
  tailored to your use case.
- Feature `log-debugcon` is no longer a default feature. You only need to add
  it in case you are also using the `logger` feature and if you run your UEFI
  image in QEMU or Cloud Hypervisor, when the debugcon/debug-console device is
  available.
- The documentation for UEFI protocols has been streamlined and improved.
- Fixed memory safety bug in `SimpleNetwork::read_nv_data`. The `buffer`
  parameter is now mutable.
- Removed all internal usages including public APIs using the unstable
  `allocator_api` feature. It may be reintroduced if it will have a chance of
  getting stabilized in stable Rust.
  - Removed `File::get_boxed_info_in`
  - Removed `Directory::read_entry_boxed_in`


# uefi - 0.35.0 (2025-05-04)

## Added
- Added `boot::signal_event`.
- Added conversions between `proto::network::IpAddress` and `core::net` types.
- Added conversions between `proto::network::MacAddress` and the `[u8; 6]` type that's more commonly used to represent MAC addresses.
- Added `proto::media::disk_info::DiskInfo`.
- Added `mem::AlignedBuffer`.
- Added `proto::device_path::DevicePath::append_path()`.
- Added `proto::device_path::DevicePath::append_node()`.
- Added `proto::scsi::pass_thru::ExtScsiPassThru`.
- Added `proto::nvme::pass_thru::NvmePassThru`.
- Added `proto::ata::pass_thru::AtaPassThru`.
- Added `boot::ScopedProtocol::open_params()`.
- Added `boot::TplGuard::old_tpl()`.
- Added `boot::calculate_crc32()`.

## Changed
- **Breaking:** Removed `BootPolicyError` as `BootPolicy` construction is no
  longer fallible. `BootPolicy` now tightly integrates the new `Boolean` type
  of `uefi-raw`.
- **Breaking:** The `pxe::BaseCode::tftp_read_dir` and
  `pxe::BaseCode::mtftp_read_dir` methods now take `&mut self` instead of
  `&self`.
- **Breaking:** The `pxe::Mode` struct is now opaque. Use method calls to access
  mode data instead of direct field access.
- **Breaking:** `PoolDevicePathNode` and `PoolDevicePath` moved from module
  `proto::device_path::text` to `proto::device_path`.
- **Breaking:** `exit_boot_services` now consumes a `Option<MemoryType>` which
  defaults to the recommended value of `MemoryType::LOADER_DATA`.
- **Breaking:** Removed duplication in `DevicePathHeader`. Instead of public fields,
  there is now a public constructor combined with public getters.
- `boot::memory_map()` will never return `Status::BUFFER_TOO_SMALL` from now on,
  as this is considered a hard internal error where users can't do anything
  about it anyway. It will panic instead.
- `SimpleNetwork::transmit` now passes the correct buffer size argument.
  Previously it incorrectly added the header size to the buffer length, which
  could cause the firmware to read past the end of the buffer.
- `boot::allocate_pages` no longer panics if the allocation is at address
  zero. The allocation is retried instead, and in all failure cases an error is
  returned rather than panicking.
- The `Display` impl for `CStr8` now excludes the trailing null character.
- `VariableKeys` initializes with a larger name buffer to work around firmware
  bugs on some devices.
- The UEFI `allocator::Allocator` has been optimized for page-aligned
  allocations.


# uefi - 0.34.1 (2025-02-07)

Trivial release to fix crate license documentation.


# uefi - 0.34.0 (2025-02-07)

As of this release, the project has been relicensed from MPL-2.0 to
Apache-2.0/MIT, to better align with the Rust crate ecosystem. (This does not
alter the license of previous releases.)
Details at <https://github.com/rust-osdev/uefi-rs/issues/1470>.

## Added
- Added `proto::device_path::PoolDevicePath` and
  `proto::device_path::PoolDevicePathNode`.

## Changed
- MSRV increased to 1.81.
- `core::error::Error` impls are no longer gated by the `unstable` feature.
- Fixed missing checks in the `TryFrom` conversion from `&DevicePathNode` to
  specific node types. The node type and subtype are now checked, and
  `NodeConversionError::DifferentType` is returned if they do not match.
- **Breaking:** Fixed memory leaks in `DevicePathFromText` protocol. The methods
  now return wrapper objects that free the device path / device path node on
  drop.


# uefi - 0.33.0 (2024-10-23)

See [Deprecating SystemTable/BootServices/RuntimeServices][funcmigrate] for
details of the deprecated items that were removed in this release.

## Added
- Impl `PartialEq` and `Eq` for `GptPartitionEntry`.
- Added `CStr16::from_u16_until_nul` and `CStr16::from_char16_until_nul`.

## Changed
- **Breaking:** Deleted the deprecated `BootServices`, `RuntimeServices`, and
  `SystemTable` structs.
- **Breaking:** Deleted deprecated functions `allocator::init`,
  `allocator::exit_boot_services`, `helpers::system_table`,
  `table::system_table_boot`, and `table::system_table_runtime`.
- **Breaking:** `FileSystem` no longer has a lifetime parameter, and the
  deprecated conversion from `uefi::table::boot::ScopedProtocol` has been
  removed.
- Fixed `boot::open_protocol` to properly handle a null interface pointer.
- `VariableKey` now has a public `name` field. This `name` field always contains
  a valid string, so the `VariableKey::name()` method has been deprecated. Since
  all fields of `VariableKey` are now public, the type can be constructed by
  users.
- The `VariableKeys` iterator will now yield an error item if a variable name is
  not UCS-2.

# uefi - 0.32.0 (2024-09-09)

See [Deprecating SystemTable/BootServices/RuntimeServices][funcmigrate] for
details of the deprecations in this release.

We added documentation to `lib.rs` and the [uefi-rs book] about how
`uefi` compares to "standard Rust binaries" for UEFI (those using `std`), and
how to integrate the `uefi` crate into them.

## Added
- Added `Handle::new`.
- Added the `uefi::boot`, `uefi::runtime`, and `uefi::system` modules to the
  prelude.
- Added `runtime::variable_exists`.

## Changed
- The `BootServices`, `RuntimeServices`, and `SystemTable` structs have been
  deprecated (as well as related types `Boot`, `Runtime`, and
  `SystemTableView`). Use the `uefi::boot` and `uefi::runtime`, and
  `uefi::system` modules instead.
- In `uefi::table::boot`, `ScopedProtocol`, `TplGuard`, `ProtocolsPerHandle`,
  and `HandleBuffer` have been deprecated. Use the structs of the same name in
  `uefi::boot` instead.
- `uefi::table::system_table_boot` and `uefi::table::system_table_runtime` have
  been deprecated. Use the `uefi::runtime` and `uefi::boot` modules instead.
- **Breaking:** The conversion functions between device paths and text no longer
  take a `BootServices` argument. The global system table is used instead.
- **Breaking:** `GraphicsOutput::modes` no longer takes a `BootServices`
  argument. The global system table is used instead.
- **Breaking:** `ComponentName::open` no longer takes a `BootServices`
  argument. The global system table is used instead.
- `allocator::init` and `allocator::exit_boot_services` have been
  deprecated. These functions are now no-ops. The allocator now internally uses
  the global system table.
- `FileSystem::new` now accepts `boot::ScopedProtocol` in addition to
  `table::boot::ScopedProtocol`.


# uefi - 0.31.0 (2024-08-21)

See [Deprecating SystemTable/BootServices/RuntimeServices][funcmigrate] for
details of the new `system`/`boot`/`runtime` modules, and upcoming deprecations.

## Added
- `uefi::system` is a new module that provides freestanding functions for
  accessing fields of the global system table.
- `uefi::boot` is a new module that provides freestanding functions for
  boot services using the global system table.
- `uefi::runtime` is a new module that provides freestanding functions for
  runtime services using the global system table.
- `uefi::table::system_table_raw` is a new function to retrieve a raw pointer to
  the global system table.
- Add standard derives for `ConfigTableEntry`.
- `PcrEvent`/`PcrEventInputs` impl `Align`, `Eq`, and `PartialEq`.
- Added `PcrEvent::new_in_box` and `PcrEventInputs::new_in_box`.
- `VariableKey` impls `Clone`, `Eq`, `PartialEq`, `Ord`, `PartialOrd`, and `Hash`.
- The traits `MemoryMap` and `MemoryMapMut` have been introduced together with
  the implementations `MemoryMapRef`, `MemoryMapRefMut`, and `MemoryMapOwned`.
  This comes with some changes. Read below. We recommend to directly use the
  implementations instead of the traits.
- Added `LoadFile` and `LoadFile2` which abstracts over the `LOAD_FILE` and
  `LOAD_FILE2` protocols. The UEFI test runner includes an integration test
  that shows how Linux loaders can use this to implement the initrd loading
  mechanism used in Linux.

## Changed
- **Breaking:** `uefi::helpers::init` no longer takes an argument.
- The lifetime of the `SearchType` returned from
  `BootServices::register_protocol_notify` is now tied to the protocol GUID.
  The old `MemoryMap` was renamed to `MemoryMapOwned`.
  - `pub fn memory_map(&self, mt: MemoryType) -> Result<MemoryMap>` now returns
     a `MemoryMapOwned`.
- **Breaking:** `PcrEvent::new_in_buffer` and `PcrEventInputs::new_in_buffer`
  now take an initialized buffer (`[u8`] instead of `[MaybeUninit<u8>]`), and if
  the buffer is too small the required size is returned in the error data.
- **Breaking:** The type `MemoryMap` was renamed to `MemoryMapOwned`. `MemoryMap`
  is now a trait. Read the [documentation](https://docs.rs/uefi/latest/uefi/) of the
  `uefi > mem > memory_map` module to learn more.
- **Breaking:** Exports of Memory Map-related types from `uefi::table::boot` are
  now removed. Use `uefi::mem::memory_map` instead. The patch you have to apply
  to the `use` statements of your code might look as follows:
  ```diff
  < use uefi::table::boot::{BootServices, MemoryMap, MemoryMapMut, MemoryType};
  ---
  > use uefi::mem::memory_map::{MemoryMap, MemoryMapMut, MemoryType};
  > use uefi::table::boot::BootServices;
  ```
- **Breaking:** Added a new `BootPolicy` type which breaks existing usages
  of `LoadImageSource`.

[funcmigrate]: ../docs/funcs_migration.md

# uefi - 0.30.0 (2024-08-02)

## Changed
- **Breaking:**: Fixed a bug in the impls of `TryFrom<&[u8]>` for
  `&DevicePathHeader`, `&DevicePathNode` and `&DevicePath` that could lead to
  memory unsafety. See <https://github.com/rust-osdev/uefi-rs/issues/1281>.


# uefi - 0.29.0 (2024-07-02)

## Added
- Added `RuntimeServices::update_capsule`.
- Added `RuntimeServices::query_capsule_capabilities`.
- The logger from `uefi::helpers` now also logs to the [debugcon](https://phip1611.de/blog/how-to-use-qemus-debugcon-feature/)
  device (QEMU) respectively the debug-console (cloud-hypervisor). This only
  works on x86. It is activated by default (only on x86) and can be deactivated
  by removing the `log-debugcon` cargo feature. The major benefit is that one
  can get log messages even after one exited the boot services.
- Added `table::{set_system_table, system_table_boot, system_table_runtime}`.
  This provides an initial API for global tables that do not require passing
  around a reference.
- Added `ResetNotification` protocol.
- Added `TryFrom<&[u8]>` for `DevicePathHeader`, `DevicePathNode` and `DevicePath`.
- Added `ByteConversionError`.
- Re-exported `CapsuleFlags`.
- One can now specify in `TimeError` what fields of `Time` are outside its valid
  range. `Time::is_valid` has been updated accordingly.
- `MemoryMap::as_raw` which provides raw access to the memory map. This is for
  example useful if you create your own Multiboot2 bootloader that embeds the
  EFI mmap in a Multiboot2 boot information structure.
- `Mode` is now `Copy` and `Clone`.
- Added `TryFrom<&[u8]>` for `Time`.

## Changed
- `SystemTable::exit_boot_services` is now `unsafe`. See that method's
  documentation for details of obligations for callers.
- `BootServices::allocate_pool` now returns `NonZero<u8>` instead of
  `*mut u8`.
- `helpers::system_table` is deprecated, use `table::system_table_boot` instead.
- `BootServices::memory_map` changed its signature from \
  `pub fn memory_map<'buf>(&self, buffer: &'buf mut [u8]) -> Result<MemoryMap<'buf>> {` \
  to \
  `pub fn memory_map(&self, mt: MemoryType) -> Result<MemoryMap>`
  - Allocations now happen automatically internally on the UEFI heap. Also, the
    returned type is automatically freed on the UEFI heap, as long as boot
    services are not excited. By removing the need for that explicit buffer and
    the lifetime, the API is simpler.
- `GraphicsOutput::query_mode` is now private. Use `GraphicsOutput::modes`
  instead.

## Removed
- Removed the `panic-on-logger-errors` feature of the `uefi` crate. Logger
  errors are now silently ignored.


# uefi - 0.28.0 (2024-04-19)

## Added
- Added `Timestamp` protocol.
- Added `UnalignedSlice::as_ptr`.
- Added common derives for `Event` and `Handle`.
- `uefi::helpers::init` with the functionality that used to be in
`uefi::services`. With that, new features were added:
- `global_allocator`
- `panic_handler`
- `qemu`


# uefi - 0.27.0 (2024-03-17)

## Added
- Implemented `PartialEq<char>` for `Char8` and `Char16`.
- Added `CStr16::from_char16_with_nul` and `Char16::from_char16_with_nul_unchecked`.
- Added terminal GUID constants to `device_path::messaging::Vendor`.
- Added `MemoryMap::from_raw`.
- Implemented `Hash` for all char and string types.

## Changed
- `DevicePath::to_string` and `DevicePathNode::to_string` now return
  out-of-memory errors as part of the error type rather than with an `Option`.


# uefi - 0.26.0 (2023-11-12)

## Added
- Implemented `Index`, `IndexMut`, `get`, and `get_mut` on `MemoryMap`.
- Added `SystemTable::as_ptr`.

## Changed
- We fixed a memory leak in `GraphicsOutput::query_mode`. As a consequence, we
  had to add `&BootServices` as additional parameter.
- `BootServices::free_pages` and `BootServices::free_pool` are now `unsafe` to
  call, since it is possible to trigger UB by freeing memory that is still in use.
- `Logger` no longer requires exterior mutability. `Logger::new` is now `const`,
  takes no arguments, and creates the logger in a disabled state. Call
  `Logger::set_output` to enable it.
- `uefi::allocator::init` now takes a `&mut SystemTable<Boot>` instead of
  `&BootServices`.
- `BootServices::{install,reinstall,uninstall}_protocol_interface` now take
  `const` interface pointers.


# uefi - 0.25.0 (2023-10-10)

## Changed
- MSRV bumped to 1.70.
- `Input::wait_for_key_event` now returns an `Option<Event>`, and is no longer `const`.
- `Protocol::wait_for_input_event` now returns an `Option<Event>`, and is no longer `const`.
- `LoadedImage::device` now returns an `Option<Handle>` and is no longer `const`.
- `BootServices::get_image_file_system` now returns
  `ScopedProtocol<SimpleFileSystem>` instead of `fs::FileSystem`.
- `uefi::proto::shim` is now available on 32-bit x86 targets.
- `Parity` and `StopBits` are now a newtype-enums instead of Rust enums. Their
  members now have upper-case names.
- `FileSystem::try_exists` now returns `FileSystemResult<bool>`.
- `FileSystem::copy` is now more efficient for large files.
- `MpService::startup_all_aps` and `MpService::startup_this_ap` now accept an
    optional `event` parameter to allow non-blocking operation.
- Added `core::error::Error` implementations to all error types.
- `SystemTable::exit_boot_services` now takes one param `memory_type` to ensure
  the memory type of memory map.
- Added the `ShellParams` protocol

## Removed
- `BootServices::memmove` and `BootServices::set_mem` have been removed, use
  standard functions like `core::ptr::copy` and `core::ptr::write_bytes` instead.


# uefi - 0.24.0 (2023-06-20)

## Added
- `DevicePath::to_boxed`, `DevicePath::to_owned`, and `DevicePath::as_bytes`
- `DevicePathInstance::to_boxed`, `DevicePathInstance::to_owned`, and `DevicePathInstance::as_bytes`
- `DevicePathNode::data`
- Added `Event::from_ptr`, `Event::as_ptr`, and `Handle::as_ptr`.
- Added `ScopedProtocol::get` and `ScopedProtocol::get_mut` to access
  potentially-null interfaces without panicking.
- `DevicePath::to_string` and `DevicePathNode::to_string`

## Changed
- Renamed `LoadImageSource::FromFilePath` to `LoadImageSource::FromDevicePath`
- The `Deref` and `DerefMut` impls for `ScopedProtocol` will now panic if the
  interface pointer is null.


# uefi - 0.23.0 (2023-06-04)

## Changed
- Fixed function signature bug in `BootServices::install_configuration_table`.


# uefi - 0.22.0 (2023-06-01)

## Added
- Added `BootServices::install_configuration_table`.

## Changed
- Renamed `FileSystemIOErrorContext` to `IoErrorContext`.
- `ResetType` is now a newtype-enum instead of a Rust enum. Its members now have
  upper-case names.
- `PointerMode` and `PointerState` now contain arrays rather than tuples, as
  tuples are not FFI safe.
- `RegularFile::read` no longer returns `Option<usize>` in error data. A
  `BUFFER_TOO_SMALL` error can only occur when reading a directory, not a file.
- `RegularFile::read` now reads in 1 MiB chunks to avoid a bug in some
  firmware. This fix also applies to `fs::FileSystem::read`.


# uefi - 0.21.0 (2023-05-15)

## Added
- There is a new `fs` module that provides a high-level API for file-system
  access. The API is close to the `std::fs` module. The module also provides a
  `Path` and a `PathBuf` abstraction that is similar to the ones from
  `std::path`. However, they are adapted for UEFI.
- Multiple convenience methods for `CString16` and `CStr16`, including:
  - `CStr16::as_slice()`
  - `CStr16::num_chars()`
  - `CStr16::is_empty()`
  - `CString16::new()`
  - `CString16::is_empty()`
  - `CString16::num_chars()`
  - `CString16::replace_char()`
  - `CString16::push()`
  - `CString16::push_str()`
  - `From<&CStr16>` for `CString16`
  - `From<&CStr16>` for `String`
  - `From<&CString16>` for `String`
- Added `RuntimeServices::get_variable_boxed` (requires the `alloc` feature).
- Added `CStr16::as_bytes`
- Added `AsRef<[u8]>` and `Borrow<[u8]>` for `Cstr8` and `CStr16`.
- Added `LoadedImageDevicePath` protocol.
- Added `FileAttribute::is_directory(&self)` and
  `FileAttribute::is_regular_file(&self)`
- Added `LoadedImage::code_type()` and `LoadedImage::data_type()`
- `Allocator` will now use the memory type of the running UEFI binary:
  - `MemoryType::LOADER_DATA` for UEFI applications
  - `MemoryType::BOOT_SERVICES_DATA` for UEFI boot drivers
  - `MemoryType::RUNTIME_SERVICES_DATA` for UEFI runtime drivers

## Changed
- The `global_allocator` module has been renamed to `allocator`, and is now
  available regardless of whether the `global_allocator` feature is enabled. The
  `global_allocator` feature now only controls whether `allocator::Allocator` is
  set as Rust's global allocator.
- `Error::new` and `Error::from` now panic if the status is `SUCCESS`.
- `Image::get_image_file_system` now returns a `fs::FileSystem` instead of the
  protocol.
- `CString16::default` now always contains a null character.
- Conversion from `Status` to `Result` has been reworked. The `into_with`,
  `into_with_val`, and `into_with_err` methods have been removed from
  `Status`. `impl From<Status> for Result` has also been removed. A new
  `StatusExt` trait has been added that provides conversion methods to replace
  the ones that have been removed. `StatusExt` has been added to the prelude.
- The `Guid` struct and `guid!` macro implementations have been replaced with
  re-exports from the [`uguid`](https://docs.rs/uguid) crate. The `from_values`
  method has been removed; usually the `guid!` macro is a more convenient
  choice, but `new` or `from_bytes` can also be used if needed. There are also a
  number of new `Guid` methods.
- The `MEMORY_DESCRIPTOR_VERSION` constant has been moved to
  `MemoryDescriptor::VERSION`.
- The `Revision` struct's one field is now public.
- Renamed `CStr8::to_bytes` to `CStr8::as_bytes` and changed the semantics:
  The trailing null character is now always included in the returned slice.
- `DevicePathBuilder::with_vec` now clears the `Vec` before use.
- `bitflags` bumped from `1.3` to `2.1`
  - `GptPartitionAttributes` now has 16 additional `TYPE_SPECIFIC_BIT_<N>`
    constants.


# uefi - 0.20.0 (2023-03-19)

As of this release, the UEFI crates work on the stable channel. This requires
Rust 1.68 or higher.

## Added
- Added the `ComponentName1` and `ComponentName2` protocols. The `ComponentName`
  wrapper will automatically select `ComponentName2` if available, and fall back
  to `ComponentName1` otherwise.
- `FileType`, `FileHandle`, `RegularFile`, and `Directory` now implement `Debug`.
- Added `RuntimeServices::delete_variable()` helper method.
- Implement `Borrow` for `CString16` and `ToOwned` for `CStr16`.
- Every public struct now implements `Debug`. Exceptions are cases when there
  is no sensible way of presenting a useful Debug representation, such as for
  Unions.

## Changed
- `SystemTable::exit_boot_services` now takes no parameters and handles
  the memory map allocation itself. Errors are now treated as
  unrecoverable and will cause the system to reset.
- Re-export the `cstr8`, `cstr16`, and `entry` macros from the root of the
  `uefi` crate.
- `HandleBuffer` and `ProtocolsPerHandle` now implement `Deref`. The
  `HandleBuffer::handles` and `ProtocolsPerHandle::protocols` methods have been
  deprecated.
- Removed `'boot` lifetime from the `GraphicsOutput`, `Output`, `Pointer`, and
  `Serial` protocols.
- The generic type `Data` of `uefi::Error<Data: Debug>` doesn't need to be
  `Display` to be compatible with `core::error::Error`. Note that the error
  Trait requires the `unstable` feature.
- deprecation removals:
  - interfaces `BootServices::locate_protocol` and
    `BootServices::handle_protocol` were removed. `BootServices::open_protocol`
    and `BootServices::open_protocol_exclusive` are better variants and
    available since EFI 1.10 (2002).
  - `ScopedProtocol::interface` is not public anymore. Use the `Deref` trait.


# uefi - 0.19.1 (2023-02-04)

## Added
- Added `table::boot::PAGE_SIZE` constant.

## Changed
- Fixed several protocol functions so that they work with unsized protocols
  (like `DevicePath`): `BootServices::locate_device_path`,
  `BootServices::get_handle_for_protocol`, `BootServices::test_protocol`,
  `BootServices::find_handles`, and `SearchType::from_proto`.
- Fixed a warning printed when using `uefi` as a dependency: "the following
  packages contain code that will be rejected by a future version".


# uefi - 0.19.0 (2023-01-16)

## Added
- Implementations for the trait `EqStrUntilNul` now allow `?Sized` inputs. This means that
  you can write `some_cstr16.eq_str_until_nul("test")` instead of
  `some_cstr16.eq_str_until_nul(&"test")` now.
- Added `TryFrom<core::ffi::CStr>` implementation for `CStr8`.
- Added `Directory::read_entry_boxed` which works similar to `File::get_boxed_info`. This allows
  easier iteration over the entries in a directory. (requires the **alloc** feature)
- Added `Directory::read_entry_boxed_in` and `File::get_boxed_info_in` that use the `allocator_api`
  feature. (requires the **unstable** and **alloc** features)
- Added an `core::error::Error` implementation for `Error` to ease
  integration with error-handling crates. (requires the **unstable** feature)
- Added partial support for the TCG protocols for TPM devices under `uefi::proto::tcg`.

## Changed
- `UnalignedSlice` now implements `Clone`, and the `Debug` impl now
  prints the elements instead of the internal fields.
- The unstable `negative_impls` feature is no longer required to use this library.
- `BootServices::memory_map()` now returns `MemoryMapIter` instead of
  `impl Iterator` which simplifies usage.
- `BootServices::exit_boot_services()` now returns `MemoryMapIter` instead of
  `impl Iterator` which simplifies usage.
- `GraphicsOutput::modes()` now returns `ModesIter` instead of `impl Iterator`
   which simplifies usage.
- Use of the unstable `ptr_metadata` feature has been replaced with a dependency
  on the [`ptr_meta`](https://docs.rs/ptr_meta) crate.
- `pxe::DiscoverInfo` is now a DST. Create with `new_in_buffer` by supplying a
  `MaybeUninit<u8>` slice of appropriate length.
- Redundant private field used for padding in `MemoryDescriptor` structure was removed. Now all
  fields of this struct are public.


# uefi - 0.18.0 (2022-11-15)

## Added
- Added `PhysicalAddress` and `VirtualAddress` type aliases.
- Added `Guid::from_bytes` and `Guid::to_bytes`.
- Added `UnalignedSlice` for representing a reference to an unaligned
  slice.
- Added `DeviceSubType::MESSAGING_REST_SERVICE` and
  `DeviceSubType::MESSAGING_NVME_OF_NAMESPACE`.
- Added `MemoryAttribute::SPECIAL_PURPOSE`, `MemoryAttribute::CPU_CRYPTO`,
  `MemoryAttribute::ISA_VALID`, and `MemoryAttribute::ISA_MASK`.
- Added the `UnicodeCollation` protocol
- Added structs to represent each type of device path node. All node
  types specified in the UEFI 2.10 Specification are now supported.
- Added `DevicePathBuilder` for building new device paths.
- Added `BootServices::install_protocol_interface`,
  `BootServices::uninstall_protocol_interface`, and
  `BootServices::reinstall_protocol_interface`.
- Added `BootServices::register_protocol_notify`.
- Added `SearchType::ByRegisterNotify`and `ProtocolSearchKey`.

## Changed
- Renamed crate feature `alloc` to `global_allocator`.
- Renamed crate feature `exts` to `alloc`.
- Fixed the definition of `AllocateType` so that `MaxAddress` and
  `Address` always take a 64-bit value, regardless of target platform.
- The conversion methods on `DevicePathToText` and `DevicePathFromText`
  now return a `uefi::Result` instead of an `Option`.
- `Event` is now a newtype around `NonNull<c_void>` instead of `*mut c_void`.
- Changed `SystemTable::firmware_revision` to return a `u32` instead of
  a `Revision`. The firmware revision's format is vendor specific and
  may not have the same semantics as the UEFI revision.
- Changed `Revision` to `repr(transparent)`.
- Add `Revision::EFI_2_100` constant.
- The `Revision` type now implements `Display` with correct formatting
  for all UEFI versions. The custom `Debug` impl has been removed and
  replaced with a derived `Debug` impl.
- `CStr16::from_u16_with_nul_unchecked` and `cstr16!` are now allowed in
  `const` contexts.

## Removed
- Removed `UnalignedCStr16`; use `UnalignedSlice` instead. An
  `UnalignedSlice<u16>` can be converted to a string with `to_cstr16` or
  `to_cstring16`.
- Removed `as_file_path_media_device_path` and
  `as_hard_drive_media_device_path` from `DevicePathNode`. Use
  `DevicePathNode::as_enum` instead. Alternatively, convert with `TryInto`,
  e.g. `let node: &proto::device_path::media::HardDrive = node.try_into()?`.
- Removed `AcpiDevicePath` and `HardDriveMediaDevicePath`. Use
  `proto::device_path::acpi::Acpi` and
  `proto::device_path::media::HardDrive` instead.  `


# uefi - 0.17.0 (2022-09-09)

## Added
- Added `Deref` and `DerefMut` trait implementations to `ScopedProtocol`.
  This eliminates the need to explicitly access the `interface` field,
  which is now marked as deprecated.
- Implemented `core::fmt::Write` for the `Serial` protocol.
- Added the `MemoryProtection` protocol.
- Added `BootServices::get_handle_for_protocol`.
- Added trait `EqStrUntilNul` and implemented it for `CStr8`, `CStr16`, and `CString16`
  (CString8 doesn't exist yet). Now you can compare everything that is `AsRef<str>`
  (such as `String` and `str` from the standard library) to UEFI strings. Please head to the
  documentation of `EqStrUntilNul` to find out limitations and further information.
- Added `BootServices::image_handle` to get the handle of the executing
  image. The image is set automatically by the `#[entry]` macro; if a
  program does not use that macro then it should call
  `BootServices::set_image_handle`.
- Added `BootServices::open_protocol_exclusive`. This provides a safe
  and convenient subset of `open_protocol` that can be used whenever a
  resource doesn't need to be shared. In same cases sharing is useful
  (e.g. you might want to draw to the screen using the graphics
  protocol, but still allow stdout output to go to the screen as
  well), and in those cases `open_protocol` can still be used.
- Added `DiskIo` and `DiskIo2` protocols.
- Added `HardDriveMediaDevicePath` and related types.
- Added `PartialOrd` and `Ord` to the traits derived by `Guid`.
- The `File` trait now knows the methods `is_regular_file` and `is_directory`.
  Developers profit from this on the struct `FileHandle`, for example.

## Changed
- Marked `BootServices::handle_protocol` as `unsafe`. (This method is
  also deprecated -- use `open_protocol_exclusive` or `open_protocol` instead.)
- Deprecated `BootServices::locate_protocol` and marked it `unsafe`. Use
  `BootServices::get_handle_for_protocol` and
  `BootServices::open_protocol_exclusive` (or
  `BootServices::open_protocol`) instead.
- Renamed feature `ignore-logger-errors` to `panic-on-logger-errors` so that it is
  additive. It is now a default feature.
- Corrected the name of `BlockIOMedia::is_media_preset` to `is_media_present`.

## Removed
- Removed the `exts::allocate_buffer` function. This function could
  cause undefined behavior when called with a `Layout` with an alignment
  other than 1. A safe alternative is to use
  [`Vec::into_boxed_slice`](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.into_boxed_slice).
- Removed `From` conversions from `ucs2::Error` to `Status` and `Error`.
- Removed use of the unstable `try_trait_v2` feature, which allowed `?`
  to be used with `Status` in a function returning `uefi::Result`. This
  can be replaced by calling `status.into()`, or `Result::from(status)`
  in cases where the compiler needs a type hint.


# uefi - 0.16.1

## Added
- Added EFI revision constants to `Revision`.

## Fixed
- The table `Header` struct's `Debug` impl now prints the correct signature.
- The `BootServices::create_event_ex` and
  `RuntimeServices::query_variable_info` methods now check the table
  version to make sure it's 2.0 or higher before calling the associated
  function pointers. This prevents potential invalid pointer access.
- Fixed an incorrect pointer cast in the `Rng` protocol that could cause
  undefined behavior.

## Changed
- Relaxed the version requirements for the `bitflags` and `log`
  dependencies to allow earlier patch versions.
- Enabled `doc_auto_cfg` on docs.rs to show badges on items that are
  gated behind a feature.


# uefi - 0.16.0 (2022-05-16)

## Added
- Added `FileHandle::into_directory` and `FileHandle::into_regular_file`.
- Added `TimeParams`, `Time::invalid`, and `Time::is_invalid`.
- Added `RuntimeServices::query_variable_info` and `VariableStorageInfo`.
- Added `DevicePathToText` and `DevicePathFromText`.
- Added `LoadedImage::file_path`
- Implemented `TryFrom<Vec<u16>> for CString16`.
- Added `UnalignedCStr16`.
- Added `FilePathMediaDevicePath`.
- Added `DevicePath::as_acpi_device_path` and
  `DevicePath::as_file_path_media_device_path`.
- Included `cstr8` and `cstr16` macros from `uefi-macros` in the prelude.
- Added `DevicePathInstance`, `DevicePathNode`, and `FfiDevicePath`.

## Changed
- `Time::new` now takes a single `TimeParams` argument so that date and
  time fields can be explicitly named at the call site.
- The file info types now derive `PartialEq` and `Eq`.
- The `FileAttributes` type is now `repr(transparent)`.
- `DevicePath` is now a DST that represents an entire device path. The
  `DevicePathInstance` and `DevicePathNode` provide views of path
  instances and nodes, respectively.
- The methods of `Revision` are now `const`.

## Fixed

- Fixed undefined behavior in `proto::media::file::File::get_boxed_info`.


# uefi - 0.15.2 (2022-03-15)

## Added
- Added `PartialEq` impls for `CStr16 == CStr16`, `&CStr16 == CString`,
  and `CString == &CStr16`.
- Added `Display` impl for `CString16`.
- Added `Handle::from_ptr` and `SystemTable<View>::from_ptr`, which are
  `unsafe` methods for initializing from a raw pointer.
- Added `CStr16::as_slice_with_nul` to provide immutable access to the
  underlying slice.
- Added `LoadedImage::load_options_as_bytes` and
  `LoadedImage::load_options_as_cstr16`.
- Added `Align::offset_up_to_alignment`, `Align::round_up_to_alignment`,
  and `Align::align_buf`.
- Added `BootServices::connect_controller` and
  `BootServices::disconnect_controller`.
- Added `BootServices::load_image` and `LoadImageSource`. Together these
  replace `BootServices::load_image_from_buffer` and also allow an image
  to be loaded via the `SimpleFileSystem` protocol.
- Added `Rng` protocol.
- Added `GptPartitionAttributes` struct and associated constants.
- Added `Output::output_string_lossy`.
- Added `ResultExt::handle_warning`.

## Changed
- Updated to the 2021 edition.
- `File::open` now takes the filename as `&CStr16` instead of `&str`,
  avoiding an implicit string conversion.
- `FileInfo::new`, `FileSystemInfo::new`, and
  `FileSystemVolumeLabel::new` now take their `name` parameter as
  `&CStr16` instead of `&str`, avoiding an implicit string
  conversion. Additionally, an unaligned storage buffer is now allowed
  as long as it is big enough to provide an aligned subslice.
- `LoadImage::set_load_options` now takes a `u8` pointer instead of
  `Char16`.
- The `Error` type is now public.
- The type of `GptPartitionEntry.attributes` is now
  `GptPartitionAttributes`.
- The `uefi::Result` type now treats UEFI warnings as errors by
  default. The `uefi::Result::Ok` variant no longer contains a
  `Completion`, so the type behaves more like a regular Rust `Result`
  type.

## Removed
- Removed `CStr16::as_string` method. Use
  [`ToString`](https://doc.rust-lang.org/alloc/string/trait.ToString.html)
  instead.
- Removed `FileInfoCreationError::InvalidChar`. This error type is no
  longer needed due to the removal of implicit string conversions in
  file info types.
- Removed `LoadedImage::load_options`, use
  `LoadedImage::load_options_as_bytes` or
  `LoadedImage::load_options_as_cstr16` instead.
- Removed `NamedFileProtocolInfo`, `FileInfoHeader`,
  `FileSystemInfoHeader`, and `FileSystemVolumeLabelHeader`. Use
  `FileInfo`, `FileSystemInfo`, and `FileSystemVolumeLabel` instead.
- Removed `BootServices::load_image_from_buffer`. Use
  `BootServices::load_image` instead.
- Removed `Completion` type. Warnings are now treated as errors.
- Removed many `ResultExt` methods, for most of them the standard
  `Result` methods can be used instead. Use `unwrap` instead of
  `unwrap_success`, `expect` instead of `expect_success`, `expect_err`
  instead of `expect_error`, and `map` instead of `map_inner`. The
  `log_warning` method has also been removed, use the new
  `ResultExt::handle_warning` method instead.

## Fixed
- Fixed compilation with Rust 1.60 by no longer enabling the
  `vec_spare_capacity` feature, which has been stabilized.
- Fixed the header size calculated by `FileInfo::new` and
  `FileSystemInfo::new`.
- Fixed incorrect alignment of the volume label field in
  `FileSystemInfo`. This caused the beginning of the string to be
  truncated and could result in out-of-bounds reads.
- Fixed size check for file info types so that alignment padding is
  taken into account. This fixes potential out-of-bounds writes.


[uefi-rs book]: https://rust-osdev.github.io/uefi-rs/HEAD
