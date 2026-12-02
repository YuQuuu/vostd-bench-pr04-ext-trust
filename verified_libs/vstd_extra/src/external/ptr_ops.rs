//! External pointer wrapper helpers.
//!
//! See <https://doc.rust-lang.org/core/primitive.pointer.html>.

use vstd::prelude::*;

use core::alloc::Layout;

/* Trusted: isolate raw pointer volatile read from Verus.
 * Origin Rust: <none; new executable wrappers>
 */
#[verifier::external_body]
#[verus_spec(opens_invariants none no_unwind)]
pub unsafe fn ptr_read_u8(p: *const u8) -> u8 {
    p.read_volatile()
}

#[verifier::external_body]
#[verus_spec(ensures true)]
pub unsafe fn ecam_read_u32(p: *const u32) -> u32 {
    p.read_volatile()
}

verus! {
/// See [`core::alloc::Layout::from_size_align_unchecked`](https://doc.rust-lang.org/core/alloc/struct.Layout.html#method.from_size_align_unchecked).
///
/// TODO: Upstream this model; remove it when equivalent vstd support is available.
pub assume_specification[ core::alloc::Layout::from_size_align_unchecked ](size: usize, align: usize) -> Layout
    opens_invariants none
    no_unwind
;

/// See [`core::ptr::NonNull::byte_offset`](https://doc.rust-lang.org/core/ptr/struct.NonNull.html#method.byte_offset).
pub assume_specification<T>[ core::ptr::NonNull::<T>::byte_offset ](p: core::ptr::NonNull<T>, count: isize) -> core::ptr::NonNull<T>
    opens_invariants none
    no_unwind
;

/// See [`core::ptr::NonNull::as_ptr`](https://doc.rust-lang.org/core/ptr/struct.NonNull.html#method.as_ptr).
/// TODO: Upstream this model; remove it when equivalent vstd support is available.
pub assume_specification<T>[ core::ptr::NonNull::<T>::as_ptr ](p: core::ptr::NonNull<T>) -> *mut T
    opens_invariants none
    no_unwind
;

/// Generic iterator exact-length axiom.
///
/// TODO: Upstream this model; remove it when equivalent vstd support is available.
pub axiom fn axiom_iter_exact_len<I: core::iter::Iterator>(it: I)
    ensures
        true,
;
} // verus!
