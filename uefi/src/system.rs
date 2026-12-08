// SPDX-License-Identifier: MIT OR Apache-2.0

//! Functions for accessing fields of the system table.
//!
//! Some of these functions use a callback argument rather than returning a
//! reference to the field directly. This pattern is used because some fields
//! are allowed to change, and so a static lifetime cannot be used.
//!
//! Some functions can only be called while boot services are active, and will
//! panic otherwise. See each function's documentation for details.

use crate::proto::console::text::{Input, Output};
use crate::table::cfg::ConfigTableEntry;
use crate::table::{self, Revision};
use crate::{CStr16, Char16};
use core::slice;

/// Get the firmware vendor string.
///
/// Returns an empty string if the firmware does not provide a vendor string.
#[must_use]
pub fn firmware_vendor() -> &'static CStr16 {
    let st = table::system_table_raw_panicking();
    // SAFETY: The system table is valid per the requirements of `set_system_table`.
    let st = unsafe { st.as_ref() };

    let vendor: *const Char16 = st.firmware_vendor.cast();
    // The spec does not allow a null pointer here, but do not let a
    // non-conforming firmware turn a safe call into a null dereference.
    if vendor.is_null() {
        return crate::cstr16!();
    }

    // SAFETY: The pointer is not null, and this assumes that the firmware
    // vendor string is never mutated or freed.
    unsafe { CStr16::from_ptr(vendor) }
}

/// Get the firmware revision.
#[must_use]
pub fn firmware_revision() -> u32 {
    let st = table::system_table_raw_panicking();
    // SAFETY: The system table is valid per the requirements of `set_system_table`.
    let st = unsafe { st.as_ref() };

    st.firmware_revision
}

/// Get the revision of the system table, which is defined to be the revision of
/// the UEFI specification implemented by the firmware.
#[must_use]
pub fn uefi_revision() -> Revision {
    let st = table::system_table_raw_panicking();
    // SAFETY: The system table is valid per the requirements of `set_system_table`.
    let st = unsafe { st.as_ref() };

    st.header.revision
}

/// Call `f` with a slice of [`ConfigTableEntry`]. Each entry provides access to
/// a vendor-specific table.
///
/// # Example
///
/// ```rust,no_run
/// use uefi::system::with_config_table;
/// use uefi::table::cfg::ConfigTableEntry;
///
/// with_config_table(|slice| {
///     for i in slice {
///         match i.guid {
///             ConfigTableEntry::ACPI_GUID => println!("Found ACPI1"),
///             ConfigTableEntry::ACPI2_GUID => println!("Found ACPI2"),
///             guid => println!("Found {}", guid),
///         }
///     }
/// });
/// ```
///
/// # Panics
///
/// This function will panic if the firmware provides a misaligned
/// configuration table pointer.
pub fn with_config_table<F, R>(mut f: F) -> R
where
    F: FnMut(&[ConfigTableEntry]) -> R,
{
    let st = table::system_table_raw_panicking();
    // SAFETY: The system table is valid per the requirements of `set_system_table`.
    let st = unsafe { st.as_ref() };

    let ptr: *const ConfigTableEntry = st.configuration_table.cast();
    let len = st.number_of_configuration_table_entries;
    let slice = if ptr.is_null() {
        &[]
    } else {
        // A slice reference must be aligned. Fail loudly on a firmware bug
        // rather than silently hiding all entries.
        assert!(ptr.is_aligned(), "configuration table is misaligned");
        // SAFETY: The pointer is non-null, aligned, and valid for the
        // requested slice length.
        unsafe { slice::from_raw_parts(ptr, len) }
    };

    f(slice)
}

/// Call `f` with the [`Input`] protocol attached to stdin.
///
/// `f` must not call `with_stdin` again. Each call creates an exclusive
/// reference to the same protocol, and creating a second one while the
/// first is still in use is undefined behavior.
///
/// # Panics
///
/// This function will panic if called after exiting boot services, or if stdin
/// is not available.
pub fn with_stdin<F, R>(mut f: F) -> R
where
    F: FnMut(&mut Input) -> R,
{
    let st = table::system_table_raw_panicking();
    // SAFETY: valid per requirements of `set_system_table`.
    let st = unsafe { st.as_ref() };
    // The I/O protocols cannot be used after exiting boot services.
    assert!(!st.boot_services.is_null(), "boot services are not active");
    assert!(!st.stdin.is_null(), "stdin is not available");

    let stdin: *mut Input = st.stdin.cast();

    // SAFETY: `stdin` is non-null and stays valid while boot services are active,
    // and `Input` is `repr(transparent)` over the raw protocol. Exclusivity relies on
    // `f` not re-entering, as documented above.
    let stdin = unsafe { &mut *stdin };

    f(stdin)
}

/// Call `f` with the [`Output`] protocol attached to stdout.
///
/// `f` must not call `with_stdout` again, directly or through the `print!`
/// and `println!` macros, which use it. The same applies to the `log`
/// macros while the logger from [`helpers`] writes to stdout. Each call
/// creates an exclusive reference to the same protocol, and creating a
/// second one while the first is still in use is undefined behavior.
///
/// # Panics
///
/// This function will panic if called after exiting boot services, or if stdout
/// is not available.
///
/// [`helpers`]: crate::helpers
pub fn with_stdout<F, R>(mut f: F) -> R
where
    F: FnMut(&mut Output) -> R,
{
    let st = table::system_table_raw_panicking();
    // SAFETY: The system table is valid per the requirements of `set_system_table`.
    let st = unsafe { st.as_ref() };
    // The I/O protocols cannot be used after exiting boot services.
    assert!(!st.boot_services.is_null(), "boot services are not active");
    assert!(!st.stdout.is_null(), "stdout is not available");

    let stdout: *mut Output = st.stdout.cast();

    // SAFETY: `stdout` is non-null and stays valid while boot services are active,
    // and `Output` is `repr(transparent)` over the raw protocol. Exclusivity relies on
    // `f` not re-entering, as documented above.
    let stdout = unsafe { &mut *stdout };

    f(stdout)
}

/// Call `f` with the [`Output`] protocol attached to stderr.
///
/// `f` must not call `with_stderr` again. Each call creates an exclusive
/// reference to the same protocol, and creating a second one while the
/// first is still in use is undefined behavior.
///
/// # Panics
///
/// This function will panic if called after exiting boot services, or if stderr
/// is not available.
pub fn with_stderr<F, R>(mut f: F) -> R
where
    F: FnMut(&mut Output) -> R,
{
    let st = table::system_table_raw_panicking();
    // SAFETY: The system table is valid per the requirements of `set_system_table`.
    let st = unsafe { st.as_ref() };
    // The I/O protocols cannot be used after exiting boot services.
    assert!(!st.boot_services.is_null(), "boot services are not active");
    assert!(!st.stderr.is_null(), "stderr is not available");

    let stderr: *mut Output = st.stderr.cast();

    // SAFETY: `stderr` is non-null and stays valid while boot services are active,
    // and `Output` is `repr(transparent)` over the raw protocol. Exclusivity relies on
    // `f` not re-entering, as documented above.
    let stderr = unsafe { &mut *stderr };

    f(stderr)
}

/// Call `f` with the [`Input`] protocol attached to stdin and the [`Output`]
/// protocol attached to stdout.
///
/// This is a convenience wrapper for the common case where both protocols are
/// needed at once, which otherwise requires nesting [`with_stdin`] and
/// [`with_stdout`] calls.
///
/// `f` must not call `with_std`, `with_stdin`, or `with_stdout` again, directly
/// or through the `print!` and `println!` macros, which use stdout. The same
/// applies to the `log` macros while the logger from [`helpers`] writes to
/// stdout. Each call creates exclusive references to the same protocols, and
/// creating a second one while the first is still in use is undefined behavior.
///
/// # Example
///
/// ```rust,no_run
/// use core::fmt::Write;
/// use uefi::system::with_std;
///
/// with_std(|stdin, stdout| {
///     if let Ok(Some(key)) = stdin.read_key() {
///         let _ = writeln!(stdout, "{key:?}");
///     }
/// });
/// ```
///
/// # Panics
///
/// This function will panic if called after exiting boot services, or if stdin
/// or stdout is not available.
///
/// [`helpers`]: crate::helpers
pub fn with_std<F, R>(mut f: F) -> R
where
    F: FnMut(&mut Input, &mut Output) -> R,
{
    let st = table::system_table_raw_panicking();
    // SAFETY: The system table pointer is live here.
    let st = unsafe { st.as_ref() };
    // The I/O protocols cannot be used after exiting boot services.
    assert!(!st.boot_services.is_null(), "boot services are not active");
    assert!(!st.stdin.is_null(), "stdin is not available");
    assert!(!st.stdout.is_null(), "stdout is not available");

    let stdin: *mut Input = st.stdin.cast();
    let stdout: *mut Output = st.stdout.cast();

    // SAFETY: The pointers are not null, aligned, and initialized. stdin and
    // stdout are distinct protocol instances, so the two mutable references
    // do not alias.
    let (stdin, stdout) = unsafe { (&mut *stdin, &mut *stdout) };

    f(stdin, stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[expect(dead_code)]
    #[expect(clippy::assertions_on_constants)]
    fn with_config_table_compile_test() {
        assert!(false, "compile test only");

        let mut acpi2_address = None;

        with_config_table(|slice| {
            for i in slice {
                if i.guid == ConfigTableEntry::ACPI2_GUID {
                    acpi2_address = Some(i.address);
                    break;
                }
            }
        });
    }

    #[expect(dead_code)]
    #[expect(clippy::assertions_on_constants)]
    fn with_std_compile_test() {
        assert!(false, "compile test only");

        with_std(|stdin, stdout| {
            // Both references are usable mutably at the same time.
            let _ = stdin.read_key();
            let _ = stdout.clear();
        });
    }
}
