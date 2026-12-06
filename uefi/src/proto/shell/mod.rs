// SPDX-License-Identifier: MIT OR Apache-2.0

//! EFI Shell Protocol v2.2

use crate::proto::unsafe_protocol;
use crate::{CStr16, Char16, Error, Result, Status, StatusExt};

use core::marker::PhantomData;
use core::ptr;
use uefi_raw::protocol::shell::ShellProtocol;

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

    /// Returns whether the shell is currently executing a batch script
    ///
    /// The shell is in batch mode while it executes a `.nsh` script, such as
    /// `startup.nsh`.
    #[must_use]
    pub fn batch_is_active(&self) -> bool {
        // SAFETY: The shell protocol function pointer is valid.
        unsafe { (self.0.batch_is_active)().is_true() }
    }

    /// Returns whether the shell is the root shell
    ///
    /// The root shell is the shell instance the firmware created when the
    /// console devices were first connected. Shells started from within
    /// another shell are not root shells.
    #[must_use]
    pub fn is_root_shell(&self) -> bool {
        // SAFETY: The shell protocol function pointer is valid.
        unsafe { (self.0.is_root_shell)().is_true() }
    }

    /// Enables page break mode
    ///
    /// While page break mode is enabled, the shell pauses after each full
    /// screen of output, as if the user had pressed a key. See
    /// [`Self::get_page_break`] to query the current state.
    pub fn enable_page_break(&mut self) {
        // SAFETY: The shell protocol function pointer is valid.
        unsafe { (self.0.enable_page_break)() };
    }

    /// Disables page break mode
    ///
    /// This is the counterpart of [`Self::enable_page_break`].
    pub fn disable_page_break(&mut self) {
        // SAFETY: The shell protocol function pointer is valid.
        unsafe { (self.0.disable_page_break)() };
    }

    /// Returns whether page break mode is enabled
    ///
    /// See [`Self::enable_page_break`] and [`Self::disable_page_break`] to
    /// change the state.
    #[must_use]
    pub fn get_page_break(&self) -> bool {
        // SAFETY: The shell protocol function pointer is valid.
        unsafe { (self.0.get_page_break)().is_true() }
    }

    /// Returns the major version of the shell
    #[must_use]
    pub const fn major_version(&self) -> u32 {
        self.0.major_version
    }

    /// Returns the minor version of the shell
    #[must_use]
    pub const fn minor_version(&self) -> u32 {
        self.0.minor_version
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::collections::BTreeMap;
    use alloc::vec::Vec;
    use core::mem::MaybeUninit;
    use core::sync::atomic::{AtomicBool, Ordering};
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

    /// Tracks the page break state used by the page break mocks.
    static MOCK_PAGE_BREAK: AtomicBool = AtomicBool::new(false);

    /// Mock of `ShellProtocol::batch_is_active` that reports batch mode.
    unsafe extern "efiapi" fn mock_batch_is_active() -> uefi_raw::Boolean {
        uefi_raw::Boolean::TRUE
    }

    /// Mock of `ShellProtocol::is_root_shell` that reports a non-root shell.
    unsafe extern "efiapi" fn mock_is_root_shell() -> uefi_raw::Boolean {
        uefi_raw::Boolean::FALSE
    }

    /// Mock of `ShellProtocol::enable_page_break` that enables page breaks.
    unsafe extern "efiapi" fn mock_enable_page_break() {
        MOCK_PAGE_BREAK.store(true, Ordering::SeqCst);
    }

    /// Mock of `ShellProtocol::disable_page_break` that disables page breaks.
    unsafe extern "efiapi" fn mock_disable_page_break() {
        MOCK_PAGE_BREAK.store(false, Ordering::SeqCst);
    }

    /// Mock of `ShellProtocol::get_page_break` that reports the tracked
    /// page break state.
    unsafe extern "efiapi" fn mock_get_page_break() -> uefi_raw::Boolean {
        uefi_raw::Boolean::from(MOCK_PAGE_BREAK.load(Ordering::SeqCst))
    }

    /// Testing the shell-state functions.
    #[test]
    fn test_shell_state() {
        // Only the shell-state fields are used, so leave the other fields
        // uninitialised.
        let mut raw = MaybeUninit::<ShellProtocol>::uninit();
        // SAFETY: Writes individual fields of the allocated value.
        unsafe {
            (&raw mut (*raw.as_mut_ptr()).batch_is_active).write(mock_batch_is_active);
            (&raw mut (*raw.as_mut_ptr()).is_root_shell).write(mock_is_root_shell);
            (&raw mut (*raw.as_mut_ptr()).enable_page_break).write(mock_enable_page_break);
            (&raw mut (*raw.as_mut_ptr()).disable_page_break).write(mock_disable_page_break);
            (&raw mut (*raw.as_mut_ptr()).get_page_break).write(mock_get_page_break);
            (*raw.as_mut_ptr()).major_version = 2;
            (*raw.as_mut_ptr()).minor_version = 2;
        }
        // SAFETY: `Shell` is a transparent wrapper and only reads the
        // shell-state fields initialised above.
        let shell = unsafe { &mut *raw.as_mut_ptr().cast::<Shell>() };

        assert!(shell.batch_is_active());
        assert!(!shell.is_root_shell());
        assert_eq!(shell.major_version(), 2);
        assert_eq!(shell.minor_version(), 2);

        shell.enable_page_break();
        assert!(shell.get_page_break());
        shell.disable_page_break();
        assert!(!shell.get_page_break());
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
}
