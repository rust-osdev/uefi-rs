// SPDX-License-Identifier: MIT OR Apache-2.0

use super::FileAttribute;
use crate::data_types::Align;
use crate::runtime::Time;
use crate::{CStr16, Char16, Error, Guid, Identify, Status};
use core::fmt::{self, Display, Formatter};
use core::{error, ptr, result};
use ptr_meta::Pointee;
use uefi_raw::Boolean;
use uefi_raw::protocol::file_system::{
    FileInfo as RawFileInfo, FileSystemInfo as RawFileSystemInfo,
    FileSystemVolumeLabel as RawFileSystemVolumeLabel,
};

/// Common trait for data structures that can be used with
/// `File::set_info()` or `File::get_info()`.
///
/// The long-winded name is needed because "FileInfo" is already taken by UEFI.
pub trait FileProtocolInfo: Align + Identify + FromUefi + Pointee {}

/// Trait for going from a buffer filled by UEFI to a Rust reference
///
/// This is trivial for `Sized` types, but requires some work when operating on
/// dynamic-sized types like `NamedFileProtocolInfo`, as the second member of
/// the fat pointer must be reconstructed using hidden UEFI-provided metadata.
pub trait FromUefi {
    /// Turn a buffer filled by UEFI into a (possibly fat) Rust reference
    ///
    /// `buffer` is the whole buffer that was passed to the firmware and
    /// `written` is the number of bytes the firmware reported to have written
    /// into it. Only those bytes are trusted, so the name's NUL terminator
    /// must be among them.
    ///
    /// # Errors
    ///
    /// * [`Status::BAD_BUFFER_SIZE`]: the written bytes do not contain a
    ///   complete, NUL-terminated structure.
    /// * [`Status::BUFFER_TOO_SMALL`]: `buffer` cannot hold the structure
    ///   including the trailing padding of the Rust type. The required size
    ///   is returned as the error payload.
    ///
    /// # Panics
    ///
    /// Panics if `buffer` is not aligned for `Self`.
    fn from_uefi(buffer: &mut [u8], written: usize) -> crate::Result<&mut Self, Option<usize>>;
}

/// Internal trait for initializing one of the info types.
///
/// This is used with `FileInfo`, `FileSystemInfo`, and
/// `FileSystemVolumeLabel`, all of which are dynamically-sized structs
/// that have zero or more header fields followed by a variable-length
/// [Char16] name.
trait InfoInternal: Align + ptr_meta::Pointee<Metadata = usize> {
    /// Offset in bytes of the start of the name slice at the end of
    /// the struct.
    fn name_offset() -> usize;

    /// Get a mutable pointer to the name slice at the end of the
    /// struct.
    ///
    /// # Safety
    ///
    /// `ptr` must point to the start of a buffer for this info type that spans
    /// at least `name_offset()` bytes.
    unsafe fn name_ptr(ptr: *mut u8) -> *mut Char16 {
        let offset_of_str = Self::name_offset();
        // SAFETY: Callers pass a pointer to an info struct, which spans at least
        // `name_offset()` bytes, so the result stays in bounds.
        unsafe { ptr.add(offset_of_str).cast::<Char16>() }
    }

    /// Create a new info type in user-provided storage.
    ///
    /// The structure will be created in-place within the provided
    /// `storage` buffer. The alignment and size of the buffer is
    /// checked, then the `init` function is called to fill in the
    /// struct header (everything except for the name slice). The name
    /// slice is then initialized, and at that point the struct is fully
    /// initialized so it's safe to create a reference.
    ///
    /// # Safety
    ///
    /// The `init` function must initialize the entire struct except for
    /// the name slice.
    unsafe fn new_impl<'buf, F>(
        storage: &'buf mut [u8],
        name: &CStr16,
        init: F,
    ) -> Result<&'buf mut Self, FileInfoCreationError>
    where
        F: FnOnce(*mut Self, u64),
    {
        // Calculate the final size of the struct.
        let name_length_ucs2 = name.as_slice_with_nul().len();
        let name_size = size_of_val(name.as_slice_with_nul());
        let info_size = Self::name_offset() + name_size;
        let info_size = Self::round_up_to_alignment(info_size);

        // Make sure that the storage is properly aligned
        let storage = Self::align_buf(storage)
            .ok_or(FileInfoCreationError::InsufficientStorage(info_size))?;
        Self::assert_aligned(storage);

        // Make sure that the storage is large enough for our needs
        if storage.len() < info_size {
            return Err(FileInfoCreationError::InsufficientStorage(info_size));
        }

        // Create a raw fat pointer using the `storage` as a base.
        let info_ptr: *mut Self =
            ptr_meta::from_raw_parts_mut(storage.as_mut_ptr().cast::<()>(), name_length_ucs2);

        // Initialize the struct header.
        init(info_ptr, info_size as u64);

        // Create a pointer to the part of info where the name is
        // stored. Note that `info_ptr` is used rather than `storage` to
        // comply with Stacked Borrows.
        // SAFETY: `info_ptr` points to `storage`, which holds at least
        // `info_size >= name_offset()` bytes.
        let info_name_ptr = unsafe { Self::name_ptr(info_ptr.cast::<u8>()) };

        // Initialize the name slice.
        // SAFETY: `name` has `name_length_ucs2` chars including the NUL, and `storage`
        // has room for them at `name_offset()`, which keeps `Char16` alignment.
        unsafe { ptr::copy(name.as_ptr(), info_name_ptr, name_length_ucs2) };

        // SAFETY: `info_ptr` is aligned and spans `info_size` bytes of `storage`.
        // `init` wrote the header per this function's safety contract, and the
        // name was copied above, so the struct is fully initialized.
        let info = unsafe { &mut *info_ptr };
        Ok(info)
    }
}

impl<T> FromUefi for T
where
    T: InfoInternal + ?Sized,
{
    fn from_uefi(buffer: &mut [u8], written: usize) -> crate::Result<&mut Self, Option<usize>> {
        Self::assert_aligned(buffer);

        if written > buffer.len() {
            return Err(Error::new(Status::BAD_BUFFER_SIZE, None));
        }

        // Only the bytes the firmware wrote are meaningful. Anything beyond
        // may be stale data from the caller.
        let written_bytes = &buffer[..written.min(buffer.len())];
        let name = written_bytes
            .get(Self::name_offset()..)
            .ok_or(Error::new(Status::BAD_BUFFER_SIZE, None))?;
        // Length of the UCS-2 name including its NUL terminator.
        let (name, _) = name.as_chunks::<{ size_of::<Char16>() }>();
        let name_len_ucs2 = name
            .iter()
            .position(|c| *c == [0, 0])
            .ok_or(Error::new(Status::BAD_BUFFER_SIZE, None))?
            + 1;

        // The Rust type has trailing padding, so the reference may span more
        // bytes than the firmware wrote. All of them must be in the buffer.
        let name_size = name_len_ucs2 * size_of::<Char16>();
        let info_size = Self::round_up_to_alignment(Self::name_offset() + name_size);
        if buffer.len() < info_size {
            return Err(Error::new(Status::BUFFER_TOO_SMALL, Some(info_size)));
        }

        // SAFETY: The pointer is aligned and the first `info_size` bytes are
        // initialized and in bounds. Every bit pattern is a valid header.
        Ok(unsafe {
            &mut *ptr_meta::from_raw_parts_mut(buffer.as_mut_ptr().cast::<()>(), name_len_ucs2)
        })
    }
}

/// Errors that can occur when creating a `FileProtocolInfo`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FileInfoCreationError {
    /// The provided buffer was too small to hold the `FileInfo`. You need at
    /// least the indicated buffer size (in bytes). Please remember that using
    /// a misaligned buffer will cause a decrease of usable storage capacity.
    InsufficientStorage(usize),
}

impl Display for FileInfoCreationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::InsufficientStorage(bytes) => write!(
                f,
                "provided buffer was too small. need at least {bytes} bytes"
            ),
        }
    }
}

impl error::Error for FileInfoCreationError {}

/// Generic file information
///
/// The following rules apply when using this struct with `set_info()`:
///
/// - On directories, the file size is determined by the contents of the
///   directory and cannot be changed by setting `file_size`. This member is
///   ignored by `set_info()`.
/// - The `physical_size` is determined by the `file_size` and cannot be
///   changed. This member is ignored by `set_info()`.
/// - The `FileAttribute::DIRECTORY` bit cannot be changed. It must match the
///   file’s actual type.
/// - A value of zero in create_time, last_access, or modification_time causes
///   the fields to be ignored (and not updated).
/// - It is forbidden to change the name of a file to the name of another
///   existing file in the same directory.
/// - If a file is read-only, the only allowed change is to remove the read-only
///   attribute. Other changes must be carried out in a separate transaction.
#[derive(Debug, Eq, PartialEq, Pointee)]
#[repr(C)]
pub struct FileInfo {
    size: u64,
    file_size: u64,
    physical_size: u64,
    create_time: Time,
    last_access_time: Time,
    modification_time: Time,
    attribute: FileAttribute,
    file_name: [Char16],
}

impl FileInfo {
    /// Create a `FileInfo` structure
    ///
    /// The structure will be created in-place within the provided storage
    /// buffer. The buffer must be large enough to hold the data structure,
    /// including a null-terminated UCS-2 `name` string.
    ///
    /// The buffer must be correctly aligned. You can query the required
    /// alignment using the `alignment()` method of the `Align` trait that this
    /// struct implements.
    #[expect(clippy::too_many_arguments)]
    pub fn new<'buf>(
        storage: &'buf mut [u8],
        file_size: u64,
        physical_size: u64,
        create_time: Time,
        last_access_time: Time,
        modification_time: Time,
        attribute: FileAttribute,
        file_name: &CStr16,
    ) -> result::Result<&'buf mut Self, FileInfoCreationError> {
        // SAFETY: The closure initializes every header field, as `new_impl` requires.
        unsafe {
            Self::new_impl(storage, file_name, |ptr, size| {
                (&raw mut (*ptr).size).write(size);
                (&raw mut (*ptr).file_size).write(file_size);
                (&raw mut (*ptr).physical_size).write(physical_size);
                (&raw mut (*ptr).create_time).write(create_time);
                (&raw mut (*ptr).last_access_time).write(last_access_time);
                (&raw mut (*ptr).modification_time).write(modification_time);
                (&raw mut (*ptr).attribute).write(attribute);
            })
        }
    }

    /// File size (number of bytes stored in the file)
    #[must_use]
    pub const fn file_size(&self) -> u64 {
        self.file_size
    }

    /// Physical space consumed by the file on the file system volume
    #[must_use]
    pub const fn physical_size(&self) -> u64 {
        self.physical_size
    }

    /// Time when the file was created
    #[must_use]
    pub const fn create_time(&self) -> &Time {
        &self.create_time
    }

    /// Time when the file was last accessed
    #[must_use]
    pub const fn last_access_time(&self) -> &Time {
        &self.last_access_time
    }

    /// Time when the file's contents were last modified
    #[must_use]
    pub const fn modification_time(&self) -> &Time {
        &self.modification_time
    }

    /// Attribute bits for the file
    #[must_use]
    pub const fn attribute(&self) -> FileAttribute {
        self.attribute
    }

    /// Name of the file
    #[must_use]
    pub fn file_name(&self) -> &CStr16 {
        // SAFETY: `file_name` ends with a NUL (ensured by `new_impl` and `from_uefi`),
        // and the result borrows `self`.
        unsafe { CStr16::from_ptr(self.file_name.as_ptr()) }
    }

    /// Returns if the file is a directory.
    #[must_use]
    pub const fn is_directory(&self) -> bool {
        self.attribute.contains(FileAttribute::DIRECTORY)
    }

    /// Returns if the file is a regular file.
    #[must_use]
    pub const fn is_regular_file(&self) -> bool {
        !self.is_directory()
    }
}

impl Align for FileInfo {
    fn alignment() -> usize {
        8
    }
}

// SAFETY: `RawFileInfo::ID` is the GUID of `EFI_FILE_INFO`,
// whose layout this type matches.
unsafe impl Identify for FileInfo {
    const GUID: Guid = RawFileInfo::ID;
}

impl InfoInternal for FileInfo {
    fn name_offset() -> usize {
        80
    }
}

impl FileProtocolInfo for FileInfo {}

/// System volume information
///
/// May only be obtained on the root directory's file handle.
///
/// Please note that only the system volume's volume label may be set using
/// this information structure. Consider using `FileSystemVolumeLabel` instead.
#[derive(Debug, Eq, PartialEq, Pointee)]
#[repr(C)]
pub struct FileSystemInfo {
    size: u64,
    read_only: Boolean,
    volume_size: u64,
    free_space: u64,
    block_size: u32,
    volume_label: [Char16],
}

impl FileSystemInfo {
    /// Create a `FileSystemInfo` structure
    ///
    /// The structure will be created in-place within the provided storage
    /// buffer. The buffer must be large enough to hold the data structure,
    /// including a null-terminated UCS-2 `name` string.
    ///
    /// The buffer must be correctly aligned. You can query the required
    /// alignment using the `alignment()` method of the `Align` trait that this
    /// struct implements.
    pub fn new<'buf>(
        storage: &'buf mut [u8],
        read_only: bool,
        volume_size: u64,
        free_space: u64,
        block_size: u32,
        volume_label: &CStr16,
    ) -> result::Result<&'buf mut Self, FileInfoCreationError> {
        // SAFETY: The closure initializes every header field, as `new_impl` requires.
        unsafe {
            Self::new_impl(storage, volume_label, |ptr, size| {
                (&raw mut (*ptr).size).write(size);
                (&raw mut (*ptr).read_only).write(Boolean::from(read_only));
                (&raw mut (*ptr).volume_size).write(volume_size);
                (&raw mut (*ptr).free_space).write(free_space);
                (&raw mut (*ptr).block_size).write(block_size);
            })
        }
    }

    /// Truth that the volume only supports read access
    #[must_use]
    pub const fn read_only(&self) -> bool {
        self.read_only.is_true()
    }

    /// Number of bytes managed by the file system
    #[must_use]
    pub const fn volume_size(&self) -> u64 {
        self.volume_size
    }

    /// Number of available bytes for use by the file system
    #[must_use]
    pub const fn free_space(&self) -> u64 {
        self.free_space
    }

    /// Nominal block size by which files are typically grown
    #[must_use]
    pub const fn block_size(&self) -> u32 {
        self.block_size
    }

    /// Volume label
    #[must_use]
    pub fn volume_label(&self) -> &CStr16 {
        // SAFETY: `volume_label` ends with a NUL (ensured by `new_impl` and
        // `from_uefi`), and the result borrows `self`.
        unsafe { CStr16::from_ptr(self.volume_label.as_ptr()) }
    }
}

impl Align for FileSystemInfo {
    fn alignment() -> usize {
        8
    }
}

// SAFETY: `RawFileSystemInfo::ID` is the GUID of `EFI_FILE_SYSTEM_INFO`,
// whose layout this type matches.
unsafe impl Identify for FileSystemInfo {
    const GUID: Guid = RawFileSystemInfo::ID;
}

impl InfoInternal for FileSystemInfo {
    fn name_offset() -> usize {
        36
    }
}

impl FileProtocolInfo for FileSystemInfo {}

/// System volume label
///
/// May only be obtained on the root directory's file handle.
#[derive(Debug, Eq, PartialEq, Pointee)]
#[repr(C)]
pub struct FileSystemVolumeLabel {
    volume_label: [Char16],
}

impl FileSystemVolumeLabel {
    /// Create a `FileSystemVolumeLabel` structure
    ///
    /// The structure will be created in-place within the provided storage
    /// buffer. The buffer must be large enough to hold the data structure,
    /// including a null-terminated UCS-2 `name` string.
    ///
    /// The buffer must be correctly aligned. You can query the required
    /// alignment using the `alignment()` method of the `Align` trait that this
    /// struct implements.
    pub fn new<'buf>(
        storage: &'buf mut [u8],
        volume_label: &CStr16,
    ) -> result::Result<&'buf mut Self, FileInfoCreationError> {
        // SAFETY: The struct has no header fields, so there is nothing to initialize.
        unsafe { Self::new_impl(storage, volume_label, |_ptr, _size| {}) }
    }

    /// Volume label
    #[must_use]
    pub fn volume_label(&self) -> &CStr16 {
        // SAFETY: `volume_label` ends with a NUL (ensured by `new_impl` and
        // `from_uefi`), and the result borrows `self`.
        unsafe { CStr16::from_ptr(self.volume_label.as_ptr()) }
    }
}

impl Align for FileSystemVolumeLabel {
    fn alignment() -> usize {
        2
    }
}

// SAFETY: `RawFileSystemVolumeLabel::ID` is the GUID of `EFI_FILE_SYSTEM_VOLUME_LABEL`,
// whose layout this type matches.
unsafe impl Identify for FileSystemVolumeLabel {
    const GUID: Guid = RawFileSystemVolumeLabel::ID;
}

impl InfoInternal for FileSystemVolumeLabel {
    fn name_offset() -> usize {
        0
    }
}

impl FileProtocolInfo for FileSystemVolumeLabel {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CString16;
    use crate::runtime::{Daylight, Time, TimeParams};
    use alloc::vec;

    fn validate_layout<T: InfoInternal + ?Sized>(info: &T, name: &[Char16]) {
        // Check the hardcoded struct alignment.
        assert_eq!(align_of_val(info), T::alignment());
        // Check the hardcoded name slice offset.
        assert_eq!(
            // SAFETY: Callers pass a field of `info` as `name`, so both pointers are
            // in the same allocation.
            unsafe {
                name.as_ptr()
                    .cast::<u8>()
                    .offset_from(ptr::from_ref(info).cast::<u8>())
            },
            T::name_offset() as isize
        );
    }

    #[test]
    fn test_file_info() {
        let mut storage = vec![0; 128];

        let file_size = 123;
        let physical_size = 456;
        let tp = TimeParams {
            year: 1970,
            month: 1,
            day: 1,
            hour: 0,
            minute: 0,
            second: 0,
            nanosecond: 0,
            time_zone: None,
            daylight: Daylight::IN_DAYLIGHT,
        };
        let create_time = Time::new(tp).unwrap();
        let last_access_time = Time::new(TimeParams { year: 1971, ..tp }).unwrap();
        let modification_time = Time::new(TimeParams { year: 1972, ..tp }).unwrap();
        let attribute = FileAttribute::READ_ONLY;
        let name = CString16::try_from("test_name").unwrap();
        let info = FileInfo::new(
            &mut storage,
            file_size,
            physical_size,
            create_time,
            last_access_time,
            modification_time,
            attribute,
            &name,
        )
        .unwrap();

        validate_layout(info, &info.file_name);

        //   Header size: 80 bytes
        // + Name size (including trailing null): 20 bytes
        // = 100
        // Round size up to match FileInfo alignment of 8: 104
        assert_eq!(info.size, 104);
        assert_eq!(info.size, size_of_val(info) as u64);

        assert_eq!(info.file_size(), file_size);
        assert_eq!(info.physical_size(), physical_size);
        assert_eq!(info.create_time(), &create_time);
        assert_eq!(info.last_access_time(), &last_access_time);
        assert_eq!(info.modification_time(), &modification_time);
        assert_eq!(info.attribute(), attribute);
        assert_eq!(info.file_name(), name);
    }

    #[test]
    fn test_file_system_info() {
        let mut storage = vec![0; 128];

        let read_only = true;
        let volume_size = 123;
        let free_space = 456;
        let block_size = 789;
        let name = CString16::try_from("test_name2").unwrap();
        let info = FileSystemInfo::new(
            &mut storage,
            read_only,
            volume_size,
            free_space,
            block_size,
            &name,
        )
        .unwrap();

        validate_layout(info, &info.volume_label);

        //   Header size: 36 bytes
        // + Name size (including trailing null): 22 bytes
        // = 58
        // Round size up to match FileSystemInfo alignment of 8: 64
        assert_eq!(info.size, 64);
        assert_eq!(info.size, size_of_val(info) as u64);

        assert_eq!(info.read_only(), read_only);
        assert_eq!(info.volume_size, volume_size);
        assert_eq!(info.free_space, free_space);
        assert_eq!(info.block_size, block_size);
        assert_eq!(info.volume_label(), name);
    }

    #[test]
    fn test_file_system_volume_label() {
        let mut storage = vec![0; 128];

        let name = CString16::try_from("test_name").unwrap();
        let info = FileSystemVolumeLabel::new(&mut storage, &name).unwrap();

        validate_layout(info, &info.volume_label);

        assert_eq!(info.volume_label(), name);
    }

    #[test]
    fn test_file_info_from_uefi() {
        #[repr(align(8))]
        struct Storage([u8; 88]);

        // Header size 80 + name "ab" with NUL 6 = 86, padded to 88.
        let mut storage = Storage([0; 88]);
        let name = CString16::try_from("ab").unwrap();
        let time = Time::invalid();
        FileInfo::new(
            &mut storage.0,
            0,
            0,
            time,
            time,
            time,
            FileAttribute::empty(),
            &name,
        )
        .unwrap();

        // Firmware reports the unpadded size; the padding must be in the
        // buffer nevertheless.
        let info = FileInfo::from_uefi(&mut storage.0, 86).unwrap();
        assert_eq!(size_of_val(info), 88);
        assert_eq!(info.file_name(), name);
        assert_eq!(
            FileInfo::from_uefi(&mut storage.0[..86], 86).unwrap_err(),
            Error::new(Status::BUFFER_TOO_SMALL, Some(88))
        );

        // NUL terminator not within the written bytes.
        assert_eq!(
            FileInfo::from_uefi(&mut storage.0, 85).unwrap_err(),
            Error::new(Status::BAD_BUFFER_SIZE, None)
        );
        assert_eq!(
            FileInfo::from_uefi(&mut storage.0, 0).unwrap_err(),
            Error::new(Status::BAD_BUFFER_SIZE, None)
        );
    }
}
