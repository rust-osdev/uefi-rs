// SPDX-License-Identifier: MIT OR Apache-2.0

use core::fmt::Write;
use core::panic::PanicInfo;
use core::ptr;
use core::time::Duration;

use crate::{boot, system, table};

/// Writes the panic message to stdout without panicking.
///
/// Does nothing if stdout is not usable, e.g., after exiting boot services.
fn print_to_stdout(info: &PanicInfo) {
    let Some(st) = table::system_table_raw() else {
        return;
    };
    // SAFETY: The system table is valid per the requirements of `set_system_table`.
    let st = unsafe { st.as_ref() };
    if st.boot_services.is_null() || st.stdout.is_null() {
        return;
    }
    system::with_stdout(|stdout| {
        // Ignore errors: there is no better place to report them.
        let _ = writeln!(stdout, "[PANIC]: {info}");
    });
}

#[panic_handler]
fn panic_handler(info: &PanicInfo) -> ! {
    // Prefer the logger: unlike stdout, it may write to a serial or debugcon
    // device, which still works after exiting boot services or once the
    // screen is used for graphics. Without a logger, the message would be
    // lost, so fall back to stdout.
    if log::log_enabled!(log::Level::Error) {
        log::error!("[PANIC]: {info}");
    } else {
        print_to_stdout(info);
    }

    // Give the user some time to read the message
    if boot::are_boot_services_active() {
        boot::stall(Duration::from_secs(10));
    } else {
        let mut dummy = 0u64;
        // FIXME: May need different counter values in debug & release builds
        for i in 0..300_000_000 {
            // SAFETY: `&mut dummy` is a valid and exclusive pointer to a local.
            unsafe {
                ptr::write_volatile(&mut dummy, i);
            }
        }
    }

    cfg_select! {
        all(target_arch = "x86_64", feature = "qemu") => {
            // If running in QEMU, use the f4 exit port to signal the error and exit
            use qemu_exit::QEMUExit;
            let custom_exit_success = 3;
            // SAFETY: the I/O port matches the one of the QEMU environment.
            let qemu_exit_handle = unsafe { qemu_exit::X86::new(0xF4, custom_exit_success) };
            qemu_exit_handle.exit_failure();
        }
        _ => {
            // If the system table is available, use UEFI's standard shutdown mechanism
            if let Some(st) = crate::table::system_table_raw() {
                // SAFETY: The system table is valid per the requirements of
                // `set_system_table`.
                if !unsafe { st.as_ref().runtime_services }.is_null() {
                    crate::runtime::reset(crate::runtime::ResetType::SHUTDOWN, crate::Status::ABORTED, None);
                }
            }

            // If no shutdown mechanism is available or the firmware does not
            // support it, the best we can do is loop
            log::error!("Could not shut down, please power off the system manually...");

            cfg_select! {
                target_arch = "x86_64" => {
                    loop {
                        // SAFETY: `hlt` waits for the next interrupt and touches
                        // no memory or stack, as declared by `nomem` and `nostack`.
                        unsafe {
                            // Try to at least keep CPU from running at 100%
                            core::arch::asm!("hlt", options(nomem, nostack));
                        }
                    }
                }
                target_arch = "aarch64" => {
                    loop {
                        // SAFETY: `wfi` waits for the next interrupt and touches
                        // no memory or stack, as declared by `nomem` and `nostack`.
                        unsafe {
                            // Try to at least keep CPU from running at 100%
                            core::arch::asm!("wfi", options(nomem, nostack));
                        }
                    }
                }
                _ => {
                    loop {
                        // just run forever dammit how do you return never anyway
                    }
                }
            }
        }
    }
}
