// SPDX-License-Identifier: MIT OR Apache-2.0

//! EFI Shell Protocol v2.2

use crate::data_types::PoolString;
use crate::mem::PoolAllocation;
use crate::proto::device_path::{DevicePath, PoolDevicePath};
use crate::proto::unsafe_protocol;
use crate::runtime::VariableAttributes;
use crate::{CStr8, CStr16, Char8, Char16, Error, Event, Guid, Handle, Result, Status, StatusExt};

use core::marker::PhantomData;
use core::ptr::{self, NonNull};
use uefi_raw::Boolean;
use uefi_raw::protocol::shell::ShellProtocol;

pub use uefi_raw::protocol::shell::ShellDeviceNameFlags;

/// Shell Protocol
#[derive(Debug)]
#[repr(transparent)]
#[unsafe_protocol(ShellProtocol::GUID)]
pub struct Shell(ShellProtocol);

/// Trait for implementing the var function
pub trait ShellVarProvider {
    /// Gets the value of the specified environment variable
    fn var(&self, name: &CStr16) -> Option<&CStr16>;
}

/// Iterator over the names of environmental variables obtained from the Shell protocol.
#[derive(Debug)]
pub struct Vars<'a, T: ShellVarProvider> {
    /// Char16 containing names of environment variables
    names: *const Char16,
    /// Reference to Shell Protocol
    protocol: *const T,
    /// Marker to attach a lifetime to `Vars`
    _marker: PhantomData<&'a CStr16>,
}

impl<'a, T: ShellVarProvider + 'a> Iterator for Vars<'a, T> {
    type Item = (&'a CStr16, Option<&'a CStr16>);
    // We iterate a list of NUL terminated CStr16s.
    // The list is terminated with a double NUL.
    fn next(&mut self) -> Option<Self::Item> {
        // SAFETY: The memory is valid.
        let s = unsafe { CStr16::from_ptr(self.names) };
        if s.is_empty() {
            None
        } else {
            // SAFETY: The memory is valid.
            self.names = unsafe { self.names.add(s.num_chars() + 1) };
            // SAFETY: The handle is known to point to live storage here.
            Some((s, unsafe { self.protocol.as_ref().unwrap().var(s) }))
        }
    }
}

impl ShellVarProvider for Shell {
    /// Gets the value of the specified environment variable
    fn var(&self, name: &CStr16) -> Option<&CStr16> {
        self.var(name)
    }
}

impl Shell {
    /// Returns the current directory on the specified device.
    ///
    /// # Arguments
    ///
    /// * `file_system_mapping` - The file system mapping for which to get
    ///   the current directory
    ///
    /// The returned string is owned by the shell and is valid until the
    /// current directory changes, see [`Self::set_current_dir`].
    ///
    /// # Errors
    ///
    /// * [`Status::NOT_FOUND`] - Could not retrieve current directory
    pub fn current_dir(&self, file_system_mapping: Option<&CStr16>) -> Result<&CStr16> {
        let mapping_ptr: *const Char16 = file_system_mapping.map_or(ptr::null(), CStr16::as_ptr);
        // SAFETY: The memory is valid.
        let cur_dir = unsafe { (self.0.get_cur_dir)(mapping_ptr.cast()) };
        if cur_dir.is_null() {
            Err(Error::new(Status::NOT_FOUND, ()))
        } else {
            // SAFETY: The memory is valid.
            unsafe { Ok(CStr16::from_ptr(cur_dir.cast())) }
        }
    }

    /// Changes the current directory on the specified device
    ///
    /// # Arguments
    ///
    /// * `file_system` - File system's mapped name.
    /// * `directory` - Directory on the device specified by
    ///   `file_system`.
    ///
    /// # Errors
    ///
    /// * [`Status::NOT_FOUND`] - The directory does not exist
    pub fn set_current_dir(
        &mut self,
        file_system: Option<&CStr16>,
        directory: Option<&CStr16>,
    ) -> Result {
        let fs_ptr: *const Char16 = file_system.map_or(ptr::null(), |x| x.as_ptr());
        let dir_ptr: *const Char16 = directory.map_or(ptr::null(), |x| x.as_ptr());
        // SAFETY: The memory is valid.
        unsafe { (self.0.set_cur_dir)(fs_ptr.cast(), dir_ptr.cast()) }.to_result()
    }

    /// Gets the value of the specified environment variable
    ///
    /// # Arguments
    ///
    /// * `name` - The environment variable name of which to retrieve the
    ///   value.
    ///
    /// # Returns
    ///
    /// * `Some(<env_value>)` - &CStr16 containing the value of the
    ///   environment variable
    /// * `None` - If environment variable does not exist
    ///
    /// The returned string is owned by the shell and is valid until the
    /// variable changes, see [`Self::set_var`].
    #[must_use]
    pub fn var(&self, name: &CStr16) -> Option<&CStr16> {
        let name_ptr: *const Char16 = name.as_ptr();
        // SAFETY: The memory is valid.
        let var_val = unsafe { (self.0.get_env)(name_ptr.cast()) };
        if var_val.is_null() {
            None
        } else {
            // SAFETY: The memory is valid.
            unsafe { Some(CStr16::from_ptr(var_val.cast())) }
        }
    }

    /// Gets an iterator over the names of all environment variables
    ///
    /// # Returns
    ///
    /// * `Vars` - Iterator over the names of the environment variables
    #[must_use]
    pub fn vars(&self) -> Vars<'_, Self> {
        // The shell returns NULL instead of a list if there are no
        // variables or if it fails to allocate the list.
        static EMPTY_LIST: [u16; 1] = [0];

        // SAFETY: The memory is valid.
        let env_ptr = unsafe { (self.0.get_env)(ptr::null()) };
        let names = if env_ptr.is_null() {
            EMPTY_LIST.as_ptr().cast::<Char16>()
        } else {
            env_ptr.cast::<Char16>()
        };
        Vars {
            names,
            protocol: self,
            _marker: PhantomData,
        }
    }

    /// Sets the environment variable
    ///
    /// # Arguments
    ///
    /// * `name` - The environment variable for which to set the value
    /// * `value` - The new value of the environment variable
    /// * `volatile` - Indicates whether the variable is volatile or
    ///   not
    ///
    /// # Returns
    ///
    /// * `Status::SUCCESS` - The variable was successfully set
    pub fn set_var(&mut self, name: &CStr16, value: &CStr16, volatile: bool) -> Result {
        let name_ptr: *const Char16 = name.as_ptr();
        let value_ptr: *const Char16 = value.as_ptr();
        // SAFETY: The memory is valid.
        unsafe { (self.0.set_env)(name_ptr.cast(), value_ptr.cast(), volatile.into()) }.to_result()
    }

    /// Gets the value and UEFI variable attributes of the specified environment
    /// variable.
    ///
    /// Returns `None` if the environment variable does not exist.
    ///
    /// The returned string is owned by the shell and is valid until the
    /// variable changes, see [`Self::set_var`].
    #[must_use]
    pub fn var_ex(&self, name: &CStr16) -> Option<(&CStr16, VariableAttributes)> {
        let mut attributes = 0u32;
        // SAFETY: `name` is a valid NUL-terminated UCS-2 string and `attributes`
        // is valid for writes.
        let val = unsafe { (self.0.get_env_ex)(name.as_ptr().cast(), &mut attributes) };
        if val.is_null() {
            None
        } else {
            // SAFETY: The shell guarantees `val` is a valid NUL-terminated UCS-2 string.
            Some((
                unsafe { CStr16::from_ptr(val.cast()) },
                VariableAttributes::from_bits_retain(attributes),
            ))
        }
    }

    /// Gets the command string and volatility for the specified alias.
    ///
    /// Returns `None` if the alias does not exist.
    ///
    /// The returned string is owned by the shell and is valid until the alias
    /// is modified or deleted via [`Self::set_alias`].
    #[must_use]
    pub fn alias(&self, alias: &CStr16) -> Option<(&CStr16, bool)> {
        let mut volatile = Boolean::FALSE;
        // SAFETY: `alias` is a valid NUL-terminated UCS-2 string and `volatile`
        // is valid for writes.
        let cmd = unsafe { (self.0.get_alias)(alias.as_ptr().cast(), &mut volatile) };
        if cmd.is_null() {
            None
        } else {
            // SAFETY: The shell guarantees `cmd` is a valid NUL-terminated UCS-2 string.
            Some((unsafe { CStr16::from_ptr(cmd.cast()) }, volatile.into()))
        }
    }

    /// Sets or deletes a shell alias.
    ///
    /// # Arguments
    ///
    /// * `command` - The command string to map to `alias`, or `None` to delete
    ///   the alias.
    /// * `alias` - The alias name.
    /// * `replace` - If `true`, an existing alias with the same name is replaced.
    ///   If `false`, [`Status::ACCESS_DENIED`] is returned if `alias` already exists.
    /// * `volatile` - Whether the alias is volatile.
    ///
    /// # Errors
    ///
    /// * [`Status::ACCESS_DENIED`] - `alias` already exists and `replace` is `false`.
    pub fn set_alias(
        &mut self,
        command: Option<&CStr16>,
        alias: &CStr16,
        replace: bool,
        volatile: bool,
    ) -> Result {
        let cmd_ptr: *const Char16 = command.map_or(ptr::null(), CStr16::as_ptr);
        // SAFETY: `cmd_ptr` is either null or a valid NUL-terminated UCS-2 string,
        // and `alias` is a valid NUL-terminated UCS-2 string.
        unsafe {
            (self.0.set_alias)(
                cmd_ptr.cast(),
                alias.as_ptr().cast(),
                replace.into(),
                volatile.into(),
            )
        }
        .to_result()
    }

    /// Returns the help text for the specified shell command.
    ///
    /// # Arguments
    ///
    /// * `command` - The command name.
    /// * `sections` - Optional comma-separated list of help sections to return
    ///   (for example, `"NAME,SYNOPSIS"`), or `None` for all sections.
    ///
    /// # Errors
    ///
    /// * [`Status::NOT_FOUND`] - The command was not found.
    /// * [`Status::OUT_OF_RESOURCES`] - Insufficient memory to allocate the help text.
    /// * [`Status::INVALID_PARAMETER`] - Invalid parameter.
    pub fn help_text(&self, command: &CStr16, sections: Option<&CStr16>) -> Result<PoolString> {
        let sections_ptr: *const Char16 = sections.map_or(ptr::null(), CStr16::as_ptr);
        let mut help_text = ptr::null_mut();
        // SAFETY: `command` and `sections_ptr` are valid, and `help_text` is a
        // valid out-pointer.
        unsafe {
            (self.0.get_help_text)(command.as_ptr().cast(), sections_ptr.cast(), &mut help_text)
        }
        .to_result()?;
        // SAFETY: On success, the shell allocates `help_text` from UEFI pool memory.
        unsafe { PoolString::new(help_text.cast()) }
    }

    /// Returns the device path associated with a file system mapping.
    ///
    /// Returns `None` if `mapping` is not a valid mapping.
    ///
    /// The returned device path is owned by the shell and must not be freed by
    /// the caller.
    #[must_use]
    pub fn device_path_from_map(&self, mapping: &CStr16) -> Option<&DevicePath> {
        // SAFETY: `mapping` is a valid NUL-terminated UCS-2 string.
        let dp = unsafe { (self.0.get_device_path_from_map)(mapping.as_ptr().cast()) };
        if dp.is_null() {
            None
        } else {
            // SAFETY: The shell guarantees `dp` points to a valid `DevicePathProtocol`.
            Some(unsafe { DevicePath::from_ffi_ptr(dp.cast()) })
        }
    }

    /// Returns the file system mapping name associated with a device path.
    ///
    /// Returns `None` if no mapping corresponds to `device_path`.
    #[must_use]
    pub fn map_from_device_path(&self, device_path: &DevicePath) -> Option<&CStr16> {
        let mut dp_ptr = device_path.as_ffi_ptr().cast_mut().cast();
        // SAFETY: `dp_ptr` points to a valid `DevicePathProtocol`.
        let map = unsafe { (self.0.get_map_from_device_path)(&mut dp_ptr) };
        if map.is_null() {
            None
        } else {
            // SAFETY: The shell guarantees `map` is a valid NUL-terminated UCS-2 string.
            Some(unsafe { CStr16::from_ptr(map.cast()) })
        }
    }

    /// Sets or removes a file system mapping for a device path.
    ///
    /// If `device_path` is `None`, any mapping with the name `mapping` is removed.
    ///
    /// # Errors
    ///
    /// * [`Status::INVALID_PARAMETER`] - Invalid parameter.
    /// * [`Status::NOT_FOUND`] - `device_path` is `None` and `mapping` does not exist.
    pub fn set_map(&mut self, device_path: Option<&DevicePath>, mapping: &CStr16) -> Result {
        let dp_ptr = device_path.map_or(ptr::null(), |dp| dp.as_ffi_ptr().cast());
        // SAFETY: `dp_ptr` is either null or a valid `DevicePathProtocol`,
        // and `mapping` is a valid NUL-terminated UCS-2 string.
        unsafe { (self.0.set_map)(dp_ptr, mapping.as_ptr().cast()) }.to_result()
    }

    /// Converts a shell file path to a [`PoolDevicePath`].
    ///
    /// # Errors
    ///
    /// * [`Status::OUT_OF_RESOURCES`] - The path could not be converted or
    ///   allocation failed.
    pub fn device_path_from_file_path(&self, path: &CStr16) -> Result<PoolDevicePath> {
        // SAFETY: `path` is a valid NUL-terminated UCS-2 string.
        let dp = unsafe { (self.0.get_device_path_from_file_path)(path.as_ptr().cast()) };
        NonNull::new(dp)
            .map(|p| PoolDevicePath(PoolAllocation::new(p.cast())))
            .ok_or_else(|| Status::OUT_OF_RESOURCES.into())
    }

    /// Converts a [`DevicePath`] to a shell file path.
    ///
    /// # Errors
    ///
    /// * [`Status::OUT_OF_RESOURCES`] - The device path could not be converted
    ///   or allocation failed.
    pub fn file_path_from_device_path(&self, path: &DevicePath) -> Result<PoolString> {
        // SAFETY: `path` is a valid `DevicePathProtocol`.
        let file_path =
            unsafe { (self.0.get_file_path_from_device_path)(path.as_ffi_ptr().cast()) };
        // SAFETY: When non-null, the shell allocates `file_path` from UEFI pool memory.
        unsafe { PoolString::new(file_path.cast()) }
    }

    /// Returns the best human-readable name for a device handle.
    ///
    /// # Arguments
    ///
    /// * `device_handle` - The handle of the device.
    /// * `flags` - Flags controlling which name sources to query.
    /// * `language` - Optional RFC 4646 language code (e.g. `"en-US"`), or
    ///   `None` to use the platform default.
    ///
    /// # Errors
    ///
    /// * [`Status::NOT_FOUND`] - No name could be found for the device.
    /// * [`Status::INVALID_PARAMETER`] - Invalid parameter.
    pub fn device_name(
        &self,
        device_handle: Handle,
        flags: ShellDeviceNameFlags,
        language: Option<&CStr8>,
    ) -> Result<PoolString> {
        let lang_ptr: *const Char8 = language.map_or(ptr::null(), CStr8::as_ptr);
        let mut best_name = ptr::null_mut();
        // SAFETY: `lang_ptr` is either null or a valid NUL-terminated ASCII/UTF-8
        // string, and `best_name` is a valid out-pointer.
        unsafe {
            (self.0.get_device_name)(
                device_handle.as_ptr(),
                flags,
                lang_ptr.cast(),
                &mut best_name,
            )
        }
        .to_result()?;
        // SAFETY: On success, the shell allocates `best_name` from UEFI pool memory.
        unsafe { PoolString::new(best_name.cast()) }
    }

    /// Returns whether the shell is currently running a batch script.
    #[must_use]
    pub fn batch_is_active(&self) -> bool {
        // SAFETY: The function pointer is valid per the UEFI Shell protocol.
        unsafe { (self.0.batch_is_active)() }.into()
    }

    /// Returns whether the current shell is the root shell.
    #[must_use]
    pub fn is_root_shell(&self) -> bool {
        // SAFETY: The function pointer is valid per the UEFI Shell protocol.
        unsafe { (self.0.is_root_shell)() }.into()
    }

    /// Enables page break mode for console output.
    pub fn enable_page_break(&mut self) {
        // SAFETY: The function pointer is valid per the UEFI Shell protocol.
        unsafe { (self.0.enable_page_break)() }
    }

    /// Disables page break mode for console output.
    pub fn disable_page_break(&mut self) {
        // SAFETY: The function pointer is valid per the UEFI Shell protocol.
        unsafe { (self.0.disable_page_break)() }
    }

    /// Returns whether page break mode is currently enabled.
    #[must_use]
    pub fn page_break(&self) -> bool {
        // SAFETY: The function pointer is valid per the UEFI Shell protocol.
        unsafe { (self.0.get_page_break)() }.into()
    }

    /// Returns the execution break event, if present.
    ///
    /// This event is signaled by the shell when the user requests to break
    /// execution of the current command.
    #[must_use]
    pub fn execution_break(&self) -> Option<Event> {
        // SAFETY: `execution_break` is either null or a valid UEFI event handle.
        unsafe { Event::from_ptr(self.0.execution_break) }
    }

    /// Returns the major version of the EFI Shell specification supported by
    /// this protocol instance.
    #[must_use]
    pub const fn major_version(&self) -> u32 {
        self.0.major_version
    }

    /// Returns the minor version of the EFI Shell specification supported by
    /// this protocol instance.
    #[must_use]
    pub const fn minor_version(&self) -> u32 {
        self.0.minor_version
    }

    /// Registers a human-readable name for a GUID.
    ///
    /// # Errors
    ///
    /// * [`Status::ACCESS_DENIED`] - The GUID is already registered with a
    ///   different name.
    /// * [`Status::OUT_OF_RESOURCES`] - Insufficient memory.
    pub fn register_guid_name(&mut self, guid: &Guid, guid_name: &CStr16) -> Result {
        // SAFETY: `guid` and `guid_name` are valid pointers.
        unsafe { (self.0.register_guid_name)(guid, guid_name.as_ptr().cast()) }.to_result()
    }

    /// Returns the registered name for a GUID.
    ///
    /// # Errors
    ///
    /// * [`Status::NOT_FOUND`] - No name is registered for `guid`.
    pub fn guid_name(&self, guid: &Guid) -> Result<&CStr16> {
        let mut name_ptr = ptr::null();
        // SAFETY: `guid` and `name_ptr` are valid pointers.
        unsafe { (self.0.get_guid_name)(guid, &mut name_ptr) }.to_result()?;
        if name_ptr.is_null() {
            return Err(Error::new(Status::NOT_FOUND, ()));
        }
        // SAFETY: On success, the shell guarantees `name_ptr` is a valid
        // NUL-terminated UCS-2 string.
        Ok(unsafe { CStr16::from_ptr(name_ptr.cast()) })
    }

    /// Returns the GUID registered under the given name.
    ///
    /// # Errors
    ///
    /// * [`Status::NOT_FOUND`] - No GUID is registered with `guid_name`.
    pub fn guid_from_name(&self, guid_name: &CStr16) -> Result<Guid> {
        let mut guid = Guid::default();
        // SAFETY: `guid_name` and `guid` are valid pointers.
        unsafe { (self.0.get_guid_from_name)(guid_name.as_ptr().cast(), &mut guid) }.to_result()?;
        Ok(guid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::collections::BTreeMap;
    use alloc::vec::Vec;
    use core::mem::MaybeUninit;
    use uefi::cstr16;

    /// Mock of `ShellProtocol::get_env` that returns no variable list.
    unsafe extern "efiapi" fn mock_get_env_null(
        _name: *const uefi_raw::Char16,
    ) -> *const uefi_raw::Char16 {
        ptr::null()
    }

    #[test]
    fn test_vars_null_list() {
        // Only `get_env` is called, so leave the other fields uninitialised.
        let mut raw = MaybeUninit::<ShellProtocol>::uninit();
        // SAFETY: Writes one field of the allocated value.
        unsafe { (&raw mut (*raw.as_mut_ptr()).get_env).write(mock_get_env_null) };
        // SAFETY: `Shell` is a transparent wrapper and only reads `get_env`.
        let shell = unsafe { &*raw.as_ptr().cast::<Shell>() };
        assert_eq!(shell.vars().count(), 0);
    }

    struct ShellMock<'a> {
        inner: BTreeMap<&'a CStr16, &'a CStr16>,
    }

    impl<'a> ShellMock<'a> {
        fn new(pairs: impl IntoIterator<Item = (&'a CStr16, &'a CStr16)>) -> ShellMock<'a> {
            let mut inner_map = BTreeMap::new();
            for (name, val) in pairs.into_iter() {
                inner_map.insert(name, val);
            }
            ShellMock { inner: inner_map }
        }
    }
    impl<'a> ShellVarProvider for ShellMock<'a> {
        fn var(&self, name: &CStr16) -> Option<&CStr16> {
            if let Some(val) = self.inner.get(name) {
                Some(*val)
            } else {
                None
            }
        }
    }

    /// Testing Vars struct
    #[test]
    fn test_vars() {
        // Empty Vars
        let mut vars_mock = Vec::<u16>::new();
        vars_mock.extend_from_slice(
            b"\0\0"
                .into_iter()
                .map(|&x| x as u16)
                .collect::<Vec<_>>()
                .as_slice(),
        );
        let mut vars = Vars {
            names: vars_mock.as_ptr().cast(),
            protocol: &ShellMock::new(Vec::new()),
            _marker: PhantomData,
        };

        assert!(vars.next().is_none());

        // One environment variable in Vars
        let mut vars_mock = Vec::<u16>::new();
        vars_mock.extend_from_slice(
            b"foo\0\0"
                .into_iter()
                .map(|&x| x as u16)
                .collect::<Vec<_>>()
                .as_slice(),
        );
        let vars = Vars {
            names: vars_mock.as_ptr().cast(),
            protocol: &ShellMock::new(Vec::from([(cstr16!("foo"), cstr16!("value"))])),
            _marker: PhantomData,
        };
        assert_eq!(
            vars.collect::<Vec<_>>(),
            Vec::from([(cstr16!("foo"), Some(cstr16!("value")))])
        );

        // Multiple environment variables in Vars
        let mut vars_mock = Vec::<u16>::new();
        vars_mock.extend_from_slice(
            b"foo1\0bar\0baz2\0\0"
                .into_iter()
                .map(|&x| x as u16)
                .collect::<Vec<_>>()
                .as_slice(),
        );

        let vars = Vars {
            names: vars_mock.as_ptr().cast(),
            protocol: &ShellMock::new(Vec::from([
                (cstr16!("foo1"), cstr16!("value")),
                (cstr16!("bar"), cstr16!("one")),
                (cstr16!("baz2"), cstr16!("two")),
            ])),
            _marker: PhantomData,
        };
        assert_eq!(
            vars.collect::<Vec<_>>(),
            Vec::from([
                (cstr16!("foo1"), Some(cstr16!("value"))),
                (cstr16!("bar"), Some(cstr16!("one"))),
                (cstr16!("baz2"), Some(cstr16!("two")))
            ])
        );
    }

    #[test]
    fn test_shell_state_and_version() {
        unsafe extern "efiapi" fn mock_true() -> Boolean {
            Boolean::TRUE
        }
        unsafe extern "efiapi" fn mock_false() -> Boolean {
            Boolean::FALSE
        }
        unsafe extern "efiapi" fn mock_noop() {}

        let mut raw = MaybeUninit::<ShellProtocol>::uninit();
        unsafe {
            let p = raw.as_mut_ptr();
            (&raw mut (*p).batch_is_active).write(mock_true);
            (&raw mut (*p).is_root_shell).write(mock_false);
            (&raw mut (*p).enable_page_break).write(mock_noop);
            (&raw mut (*p).disable_page_break).write(mock_noop);
            (&raw mut (*p).get_page_break).write(mock_true);
            (&raw mut (*p).execution_break).write(ptr::null_mut());
            (&raw mut (*p).major_version).write(2);
            (&raw mut (*p).minor_version).write(2);
        }
        let shell = unsafe { &mut *raw.as_mut_ptr().cast::<Shell>() };
        assert!(shell.batch_is_active());
        assert!(!shell.is_root_shell());
        shell.enable_page_break();
        shell.disable_page_break();
        assert!(shell.page_break());
        assert!(shell.execution_break().is_none());
        assert_eq!(shell.major_version(), 2);
        assert_eq!(shell.minor_version(), 2);
    }

    #[test]
    fn test_alias_and_var_ex() {
        unsafe extern "efiapi" fn mock_get_alias(
            alias: *const uefi_raw::Char16,
            volatile: *mut Boolean,
        ) -> *const uefi_raw::Char16 {
            let alias_str = unsafe { CStr16::from_ptr(alias.cast()) };
            if alias_str == cstr16!("ll") {
                unsafe { *volatile = Boolean::TRUE };
                cstr16!("ls -l").as_ptr().cast()
            } else {
                ptr::null()
            }
        }
        unsafe extern "efiapi" fn mock_set_alias(
            _command: *const uefi_raw::Char16,
            _alias: *const uefi_raw::Char16,
            replace: Boolean,
            _volatile: Boolean,
        ) -> Status {
            if bool::from(replace) {
                Status::SUCCESS
            } else {
                Status::ACCESS_DENIED
            }
        }
        unsafe extern "efiapi" fn mock_get_env_ex(
            name: *const uefi_raw::Char16,
            attributes: *mut u32,
        ) -> *const uefi_raw::Char16 {
            let name_str = unsafe { CStr16::from_ptr(name.cast()) };
            if name_str == cstr16!("path") {
                unsafe {
                    *attributes = (VariableAttributes::BOOTSERVICE_ACCESS
                        | VariableAttributes::RUNTIME_ACCESS)
                        .bits()
                };
                cstr16!("fs0:\\").as_ptr().cast()
            } else {
                ptr::null()
            }
        }

        let mut raw = MaybeUninit::<ShellProtocol>::uninit();
        unsafe {
            let p = raw.as_mut_ptr();
            (&raw mut (*p).get_alias).write(mock_get_alias);
            (&raw mut (*p).set_alias).write(mock_set_alias);
            (&raw mut (*p).get_env_ex).write(mock_get_env_ex);
        }
        let shell = unsafe { &mut *raw.as_mut_ptr().cast::<Shell>() };

        assert_eq!(shell.alias(cstr16!("ll")), Some((cstr16!("ls -l"), true)));
        assert_eq!(shell.alias(cstr16!("missing")), None);
        assert_eq!(
            shell.set_alias(Some(cstr16!("ls")), cstr16!("ll"), true, false),
            Ok(())
        );
        assert_eq!(
            shell.set_alias(Some(cstr16!("ls")), cstr16!("ll"), false, false),
            Err(Error::new(Status::ACCESS_DENIED, ()))
        );

        let (val, attrs) = shell.var_ex(cstr16!("path")).unwrap();
        assert_eq!(val, cstr16!("fs0:\\"));
        assert!(attrs.contains(VariableAttributes::BOOTSERVICE_ACCESS));
        assert!(attrs.contains(VariableAttributes::RUNTIME_ACCESS));
        assert!(shell.var_ex(cstr16!("missing")).is_none());
    }

    #[test]
    fn test_guid_names() {
        const TEST_GUID: Guid = uefi::guid!("12345678-1234-5678-9012-123456789abc");

        unsafe extern "efiapi" fn mock_register_guid_name(
            _guid: *const Guid,
            _guid_name: *const uefi_raw::Char16,
        ) -> Status {
            Status::SUCCESS
        }
        unsafe extern "efiapi" fn mock_get_guid_name(
            guid: *const Guid,
            guid_name: *mut *const uefi_raw::Char16,
        ) -> Status {
            if unsafe { *guid } == TEST_GUID {
                let s = cstr16!("TestGuid");
                unsafe { *guid_name = s.as_ptr().cast() };
                Status::SUCCESS
            } else {
                Status::NOT_FOUND
            }
        }
        unsafe extern "efiapi" fn mock_get_guid_from_name(
            guid_name: *const uefi_raw::Char16,
            guid: *mut Guid,
        ) -> Status {
            if unsafe { CStr16::from_ptr(guid_name.cast()) } == cstr16!("TestGuid") {
                unsafe { *guid = TEST_GUID };
                Status::SUCCESS
            } else {
                Status::NOT_FOUND
            }
        }

        let mut raw = MaybeUninit::<ShellProtocol>::uninit();
        unsafe {
            let p = raw.as_mut_ptr();
            (&raw mut (*p).register_guid_name).write(mock_register_guid_name);
            (&raw mut (*p).get_guid_name).write(mock_get_guid_name);
            (&raw mut (*p).get_guid_from_name).write(mock_get_guid_from_name);
        }
        let shell = unsafe { &mut *raw.as_mut_ptr().cast::<Shell>() };

        assert_eq!(
            shell.register_guid_name(&TEST_GUID, cstr16!("TestGuid")),
            Ok(())
        );
        assert_eq!(shell.guid_name(&TEST_GUID), Ok(cstr16!("TestGuid")));
        assert_eq!(shell.guid_from_name(cstr16!("TestGuid")), Ok(TEST_GUID));
        assert_eq!(
            shell.guid_from_name(cstr16!("Unknown")),
            Err(Error::new(Status::NOT_FOUND, ()))
        );
    }
}
