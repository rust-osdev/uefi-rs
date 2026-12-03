// SPDX-License-Identifier: MIT OR Apache-2.0

//! EFI Shell Dynamic Command Protocol (UEFI Shell Specification 2.2,
//! section 2.4).

use super::shell::{ShellProtocol, ShellStatus};
use super::shell_params::ShellParametersProtocol;
use crate::table::system::SystemTable;
use crate::{Char8, Char16, Guid, guid};

/// Runs the command when the shell invokes it (`SHELL_COMMAND_HANDLER`).
pub type ShellCommandHandlerFn = unsafe extern "efiapi" fn(
    this: *const ShellDynamicCommandProtocol,
    system_table: *const SystemTable,
    shell_parameters: *const ShellParametersProtocol,
    shell: *const ShellProtocol,
) -> ShellStatus;

/// Returns the help text of the command (`SHELL_COMMAND_GETHELP`).
///
/// The returned string is allocated from pool memory, and the caller must
/// free it.
pub type ShellCommandGetHelpFn = unsafe extern "efiapi" fn(
    this: *const ShellDynamicCommandProtocol,
    language: *const Char8,
) -> *mut Char16;

/// Adds a command to the shell at runtime. Each protocol instance provides
/// one command.
#[derive(Debug)]
#[repr(C)]
pub struct ShellDynamicCommandProtocol {
    /// Name of the command, as typed on the shell command line.
    pub command_name: *const Char16,
    pub handler: ShellCommandHandlerFn,
    pub get_help: ShellCommandGetHelpFn,
}

impl ShellDynamicCommandProtocol {
    pub const GUID: Guid = guid!("3c7200e9-005f-4ea4-87de-a3dfac8a27c3");
}
