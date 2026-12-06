// SPDX-License-Identifier: MIT OR Apache-2.0

//! Module for the traits [`MemoryMap`] and [`MemoryMapMut`].

use super::*;
use core::fmt::Debug;
use core::ops::{Index, IndexMut, Range};

/// An accessory to the UEFI memory map and associated metadata that can be
/// either iterated or indexed like an array.
///
/// A [`MemoryMap`] is always associated with the unique [`MemoryMapKey`]
/// bundled with the map.
///
/// To iterate over the entries, call [`MemoryMap::entries`].
///
/// ## UEFI pitfalls
/// Note that a MemoryMap can quickly become outdated, as soon as any explicit
/// or hidden allocation happens.
///
/// As soon as boot services are excited, all previous obtained memory maps must
/// be considered as outdated, except if the [`MemoryMapKey`] equals the one
/// returned by `exit_boot_services()`.
///
/// **Please note** that when working with memory maps, the `entry_size` is
/// usually larger than `size_of::<MemoryDescriptor` [[0]]. So to be safe,
/// always use `entry_size` as step-size when interfacing with the memory map on
/// a low level.
///
/// [0]: https://github.com/tianocore/edk2/blob/7142e648416ff5d3eac6c6d607874805f5de0ca8/MdeModulePkg/Core/PiSmmCore/Page.c#L1059
pub trait MemoryMap: Debug + Index<usize, Output = MemoryDescriptor> {
    /// Returns the associated [`MemoryMapMeta`].
    #[must_use]
    fn meta(&self) -> MemoryMapMeta;

    /// Returns the associated [`MemoryMapKey`]. Note that this isn't
    /// necessarily the key of the latest valid UEFI memory map.
    #[must_use]
    fn key(&self) -> MemoryMapKey;

    /// Returns the number of keys in the map.
    #[must_use]
    fn len(&self) -> usize;

    /// Returns if the memory map is empty.
    #[must_use]
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns a reference to the [`MemoryDescriptor`] at the given index, if
    /// present.
    #[must_use]
    fn get(&self, index: usize) -> Option<&MemoryDescriptor> {
        if index >= self.len() {
            return None;
        }
        // The trait is safe to implement, so don't trust `len()`, `meta()`,
        // and `buffer()` to be consistent.
        let bytes = self
            .buffer()
            .get(desc_range(index, self.meta().desc_size)?)?;
        let ptr = bytes.as_ptr().cast::<MemoryDescriptor>();
        // SAFETY: `ptr` is aligned and points to enough initialized bytes for a
        // `MemoryDescriptor`, for which any bit pattern is valid.
        ptr.is_aligned().then(|| unsafe { &*ptr })
    }

    /// Returns a reference to the underlying memory.
    #[must_use]
    fn buffer(&self) -> &[u8];

    /// Returns an Iterator of type [`MemoryMapIter`].
    #[must_use]
    fn entries(&self) -> MemoryMapIter<'_>;

    /// Returns if the underlying memory map is sorted regarding the physical
    /// address start.
    #[must_use]
    fn is_sorted(&self) -> bool {
        let iter = self.entries();
        let iter = iter.clone().zip(iter.skip(1));

        for (curr, next) in iter {
            if next.phys_start < curr.phys_start {
                log::debug!("next.phys_start < curr.phys_start: curr={curr:?}, next={next:?}");
                return false;
            }
        }
        true
    }
}

/// Extension to [`MemoryMap`] that adds mutable operations. This also includes
/// the ability to sort the memory map.
pub trait MemoryMapMut: MemoryMap + IndexMut<usize> {
    /// Returns a mutable reference to the [`MemoryDescriptor`] at the given
    /// index, if present.
    #[must_use]
    fn get_mut(&mut self, index: usize) -> Option<&mut MemoryDescriptor> {
        if index >= self.len() {
            return None;
        }
        let range = desc_range(index, self.meta().desc_size)?;
        // SAFETY: The returned reference only allows writing whole, typed
        // descriptors, so no invalid entries.
        let bytes = unsafe { self.buffer_mut() }.get_mut(range)?;
        let ptr = bytes.as_mut_ptr().cast::<MemoryDescriptor>();
        // SAFETY: Same as in `MemoryMap::get`.
        ptr.is_aligned().then(|| unsafe { &mut *ptr })
    }

    /// Sorts the memory map by physical address in place. This operation is
    /// optional and should be invoked only once.
    fn sort(&mut self);

    /// Returns a reference to the underlying memory.
    ///
    /// # Safety
    ///
    /// This is unsafe as there is a potential to create invalid entries.
    unsafe fn buffer_mut(&mut self) -> &mut [u8];
}

/// Returns the byte range of the descriptor at `index` in a memory map whose
/// descriptors are `desc_size` bytes apart, or `None` on overflow.
fn desc_range(index: usize, desc_size: usize) -> Option<Range<usize>> {
    let start = index.checked_mul(desc_size)?;
    Some(start..start.checked_add(size_of::<MemoryDescriptor>())?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DESC_SIZE: usize = size_of::<MemoryDescriptor>();

    #[derive(Debug)]
    #[repr(C, align(8))]
    struct AlignedBuf([u8; 2 * DESC_SIZE]);

    /// A `MemoryMap` implemented in safe code whose `len()` and `desc_size`
    /// need not match its buffer of two descriptors.
    #[derive(Debug)]
    struct InconsistentMap {
        buf: AlignedBuf,
        len: usize,
        desc_size: usize,
    }

    fn map(len: usize, desc_size: usize) -> InconsistentMap {
        InconsistentMap {
            buf: AlignedBuf([0; 2 * DESC_SIZE]),
            len,
            desc_size,
        }
    }

    impl Index<usize> for InconsistentMap {
        type Output = MemoryDescriptor;
        fn index(&self, index: usize) -> &MemoryDescriptor {
            self.get(index).unwrap()
        }
    }

    impl IndexMut<usize> for InconsistentMap {
        fn index_mut(&mut self, index: usize) -> &mut MemoryDescriptor {
            self.get_mut(index).unwrap()
        }
    }

    impl MemoryMap for InconsistentMap {
        fn meta(&self) -> MemoryMapMeta {
            MemoryMapMeta {
                map_size: self.buf.0.len(),
                desc_size: self.desc_size,
                map_key: MemoryMapKey::default(),
                desc_version: MemoryDescriptor::VERSION,
            }
        }
        fn key(&self) -> MemoryMapKey {
            MemoryMapKey::default()
        }
        fn len(&self) -> usize {
            self.len
        }
        fn buffer(&self) -> &[u8] {
            &self.buf.0
        }
        fn entries(&self) -> MemoryMapIter<'_> {
            unimplemented!()
        }
    }

    impl MemoryMapMut for InconsistentMap {
        fn sort(&mut self) {
            unimplemented!()
        }
        unsafe fn buffer_mut(&mut self) -> &mut [u8] {
            &mut self.buf.0
        }
    }

    /// `get` and `get_mut` must not read outside of `buffer()` or misaligned,
    /// even if a safe impl reports inconsistent values.
    #[test]
    fn get_with_inconsistent_impl() {
        assert!(map(2, DESC_SIZE).get(1).is_some());
        // More entries than the buffer holds.
        assert!(map(3, DESC_SIZE).get(2).is_none());
        assert!(map(3, DESC_SIZE).get_mut(2).is_none());
        // Descriptor past the end of the buffer, or offset overflow.
        assert!(map(2, 2 * DESC_SIZE).get(1).is_none());
        assert!(map(2, usize::MAX).get(1).is_none());
        // Misaligned descriptor.
        assert!(map(2, 4).get(1).is_none());
        assert!(map(2, 4).get_mut(1).is_none());
    }
}
