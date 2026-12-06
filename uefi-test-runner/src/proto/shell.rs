// SPDX-License-Identifier: MIT OR Apache-2.0

use uefi::boot::ScopedProtocol;
use uefi::proto::shell::Shell;
use uefi::{Error, Status, boot, cstr16};

/// Test `current_dir()` and `set_current_dir()`
pub fn test_current_dir(shell: &mut ScopedProtocol<Shell>) {
    /* Test setting and getting current file system and current directory */
    let fs_var = cstr16!("fs0:");
    let dir_var = cstr16!("/");
    let status = shell.set_current_dir(Some(fs_var), Some(dir_var));
    assert!(status.is_ok());

    let cur_fs_str = shell
        .current_dir(Some(fs_var))
        .expect("Could not get the current file system mapping");
    let expected_fs_str = cstr16!("FS0:\\");
    assert_eq!(cur_fs_str, expected_fs_str);

    // Changing current file system
    let fs_var = cstr16!("fs1:");
    let dir_var = cstr16!("/");
    let status = shell.set_current_dir(Some(fs_var), Some(dir_var));
    assert!(status.is_ok());

    let cur_fs_str = shell
        .current_dir(Some(fs_var))
        .expect("Could not get the current file system mapping");
    assert_ne!(cur_fs_str, expected_fs_str);
    let expected_fs_str = cstr16!("FS1:\\");
    assert_eq!(cur_fs_str, expected_fs_str);

    // Changing current file system and current directory
    let fs_var = cstr16!("fs0:");
    let dir_var = cstr16!("efi/");
    let status = shell.set_current_dir(Some(fs_var), Some(dir_var));
    assert!(status.is_ok());

    let cur_fs_str = shell
        .current_dir(Some(fs_var))
        .expect("Could not get the current file system mapping");
    assert_ne!(cur_fs_str, expected_fs_str);
    let expected_fs_str = cstr16!("FS0:\\efi");
    assert_eq!(cur_fs_str, expected_fs_str);

    /* Test current working directory cases */

    // At this point, the current working file system has not been set
    // So we expect a NULL output
    assert!(shell.current_dir(None).is_err());
    assert_eq!(
        shell.current_dir(None).err().unwrap(),
        Error::new(Status::NOT_FOUND, ())
    );

    // Setting the current working file system and current working directory
    let dir_var = cstr16!("fs0:/");
    let status = shell.set_current_dir(None, Some(dir_var));
    assert!(status.is_ok());
    let cur_fs_str = shell
        .current_dir(Some(fs_var))
        .expect("Could not get the current file system mapping");
    let expected_fs_str = cstr16!("FS0:");
    assert_eq!(cur_fs_str, expected_fs_str);

    let cur_fs_str = shell
        .current_dir(None)
        .expect("Could not get the current file system mapping");
    assert_eq!(cur_fs_str, expected_fs_str);

    // Changing current working directory
    let dir_var = cstr16!("/efi");
    let status = shell.set_current_dir(None, Some(dir_var));
    assert!(status.is_ok());
    let cur_fs_str = shell
        .current_dir(Some(fs_var))
        .expect("Could not get the current file system mapping");
    let expected_fs_str = cstr16!("FS0:\\efi");
    assert_eq!(cur_fs_str, expected_fs_str);
    let cur_fs_str = shell
        .current_dir(None)
        .expect("Could not get the current file system mapping");
    assert_eq!(cur_fs_str, expected_fs_str);

    // Changing current directory in a non-current working file system
    let fs_var = cstr16!("fs0:");
    let dir_var = cstr16!("efi/tools");
    let status = shell.set_current_dir(Some(fs_var), Some(dir_var));
    assert!(status.is_ok());
    let cur_fs_str = shell
        .current_dir(None)
        .expect("Could not get the current file system mapping");
    assert_ne!(cur_fs_str, expected_fs_str);

    let expected_fs_str = cstr16!("FS0:\\efi\\tools");
    let cur_fs_str = shell
        .current_dir(Some(fs_var))
        .expect("Could not get the current file system mapping");
    assert_eq!(cur_fs_str, expected_fs_str);
}

/// Test `var()`, `vars()`, and `set_var()`
pub fn test_var(shell: &mut ScopedProtocol<Shell>) {
    /* Test retrieving list of environment variable names */
    let mut cur_env_vec = shell.vars();
    assert_eq!(cur_env_vec.next().unwrap().0, cstr16!("path"));
    // check pre-defined shell variables; see UEFI Shell spec
    assert_eq!(cur_env_vec.next().unwrap().0, cstr16!("nonesting"));
    let cur_env_vec = shell.vars();
    let default_len = cur_env_vec.count();

    /* Test setting and getting a specific environment variable */
    let test_var = cstr16!("test_var");
    let test_val = cstr16!("test_val");

    let found_var = shell.vars().any(|(env_var, _)| env_var == test_var);
    assert!(!found_var);
    assert!(shell.var(test_var).is_none());

    let status = shell.set_var(test_var, test_val, false);
    assert!(status.is_ok());
    let cur_env_str = shell
        .var(test_var)
        .expect("Could not get environment variable");
    assert_eq!(cur_env_str, test_val);

    let found_var = shell.vars().any(|(env_var, _)| env_var == test_var);
    assert!(found_var);
    let cur_env_vec = shell.vars();
    assert_eq!(cur_env_vec.count(), default_len + 1);

    /* Test deleting environment variable */
    let test_val = cstr16!("");
    let status = shell.set_var(test_var, test_val, false);
    assert!(status.is_ok());
    assert!(shell.var(test_var).is_none());

    let found_var = shell.vars().any(|(env_var, _)| env_var == test_var);
    assert!(!found_var);
    let cur_env_vec = shell.vars();
    assert_eq!(cur_env_vec.count(), default_len);
}

/// Test `batch_is_active()`, `is_root_shell()`, the page break functions,
/// and the version functions
pub fn test_shell_state(shell: &mut ScopedProtocol<Shell>) {
    // Whether batch mode is active and whether this is the root shell
    // depends on how the shell was started, so only log those values.
    let batch_is_active = shell.batch_is_active();
    let is_root_shell = shell.is_root_shell();
    info!("batch_is_active: {batch_is_active}");
    info!("is_root_shell: {is_root_shell}");

    // The OVMF shell is an EFI Shell 2.2 implementation.
    assert_eq!(shell.major_version(), 2);
    assert_eq!(shell.minor_version(), 2);

    // Page break roundtrip. Restore the initial state afterwards so the
    // remaining tests are not affected.
    let initial_page_break = shell.get_page_break();
    shell.enable_page_break();
    assert!(shell.get_page_break());
    shell.disable_page_break();
    assert!(!shell.get_page_break());
    if initial_page_break {
        shell.enable_page_break();
    }
}

pub fn test() {
    info!("Running shell protocol tests");

    let handle = boot::get_handle_for_protocol::<Shell>().expect("No Shell handles");

    let mut shell =
        boot::open_protocol_exclusive::<Shell>(handle).expect("Failed to open Shell protocol");

    test_current_dir(&mut shell);
    test_var(&mut shell);
    test_shell_state(&mut shell);
}
