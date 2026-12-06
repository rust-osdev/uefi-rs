# Debugging

This page shows how to debug a UEFI application with logging and with GDB
attached to QEMU. The steps use `x86_64-unknown-uefi`. Other UEFI targets
should work the same way, but are untested.

## Logging

The simplest approach is logging. [`uefi::helpers::init`] sets up a logger
that writes to the UEFI console. With the `log-debugcon` crate feature, the
logger also writes to the [debugcon device] (x86 only). This device is
available in VMMs such as QEMU and Cloud Hypervisor. For example, QEMU can
redirect its output to a file:

```sh
qemu-system-x86_64 ... -debugcon file:debugcon.log
```

The debugcon output also works after exiting boot services, when the UEFI
console is no longer available.

## Debug info formats

Rust's UEFI targets produce debug info in the [PDB] format, like Windows
targets. Cargo places the `.pdb` file next to the `.efi` file in the
`target` directory.

GDB cannot read PDB files. LLDB can read them, but on Linux (tested with
LLDB 21), only address-to-source lookups worked: breakpoints by function
name could not be resolved. To use GDB, you need to build the application
with [DWARF] debug info instead, as described below.

## Debugging with GDB and QEMU

### Build with DWARF debug info

The built-in UEFI targets cannot emit DWARF, so you need a custom target. This
requires a nightly toolchain with the `rust-src` component.

Create the custom target from the built-in one:

```sh
rustc +nightly -Z unstable-options --print target-spec-json \
    --target x86_64-unknown-uefi \
    | sed -e 's/"debuginfo-kind": "pdb"/"debuginfo-kind": "dwarf"/' \
          -e 's/"split-debuginfo": "packed"/"split-debuginfo": "off"/' \
    > x86_64-unknown-uefi-debug.json
```

Enable debug info in the release profile in `Cargo.toml`:

```toml
[profile.release]
debug = true
```

Alternatively, set the environment variable `CARGO_PROFILE_RELEASE_DEBUG=true`
for the build command below.

Build the standard library and your application for the custom target:

```sh
cargo +nightly build --release \
    --target ./x86_64-unknown-uefi-debug.json \
    -Z json-target-spec -Z build-std=core,alloc
```

The release profile is used because, at the time of writing, `-Z build-std`
fails to link UEFI applications in the dev profile (undefined symbols `fmal`
and `rintl`, see [rust-lang/rust#164018]).

The output is in `target/x86_64-unknown-uefi-debug/release/`.

### Find the load address

UEFI loads applications at an address that is only known at runtime. GDB needs
this address to map the debug info to the loaded code. A simple way is to log
the image base and wait in a loop until the debugger releases the application:

```rust
use uefi::boot;
use uefi::proto::loaded_image::LoadedImage;

let loaded_image =
    boot::open_protocol_exclusive::<LoadedImage>(boot::image_handle())
        .unwrap();
log::info!("Image base: {:p}", loaded_image.info().0);
drop(loaded_image);

// Wait until the debugger sets `wait` to false.
let mut wait = true;
while unsafe { core::ptr::read_volatile(&wait) } {
    core::hint::spin_loop();
}
```

Instead of patching the application, a GDB script can also find the image base
by walking the [`EFI_DEBUG_IMAGE_INFO_TABLE`][debug-table] in memory.

### Run QEMU

Start QEMU as described in [Running in a VM](../tutorial/vm.md), copy the
`.efi` file from the custom target's output directory, and add the `-s` flag.
This opens a GDB server on TCP port 1234:

```sh
qemu-system-x86_64 \
    -drive if=pflash,format=raw,readonly=on,file=OVMF_CODE.fd \
    -drive if=pflash,format=raw,readonly=on,file=OVMF_VARS.fd \
    -drive format=raw,file=fat:rw:esp \
    -debugcon file:debugcon.log \
    -s
```

Wait until the application logs its image base.

### Attach GDB

The debug info contains addresses relative to the preferred image base from
the PE header, which is `0x140000000` by default (check with `objdump -p`).
Load the symbols with the difference to the actual image base as the offset.
For example, with an image base of `0xd0c5000`:

```text
$ gdb
(gdb) add-symbol-file target/x86_64-unknown-uefi-debug/release/my-app.efi -o 0xd0c5000-0x140000000
(gdb) target remote :1234
(gdb) hbreak my_app::some_function
(gdb) set var wait = false
(gdb) continue
```

From here, you can step through the code, show backtraces, and print
variables as usual. This setup was tested with hardware breakpoints
(`hbreak`).

[`uefi::helpers::init`]: https://docs.rs/uefi/latest/uefi/helpers/fn.init.html
[debugcon device]: https://phip1611.de/blog/how-to-use-qemus-debugcon-feature/
[PDB]: https://llvm.org/docs/PDB/index.html
[DWARF]: https://dwarfstd.org/
[rust-lang/rust#164018]: https://github.com/rust-lang/rust/issues/164018
[debug-table]: https://uefi.org/specs/UEFI/2.10/18_Protocols_Debugger_Support.html#efi-debug-support-table
