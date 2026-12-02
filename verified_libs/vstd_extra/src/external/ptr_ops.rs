//! External pointer wrapper helpers.
//!
//! See <https://doc.rust-lang.org/core/primitive.pointer.html>.

use vstd::prelude::*;

/* Trusted: isolate raw pointer volatile read from Verus.
 * Origin Rust: <none; new executable wrappers>
 */
#[verifier::external_body]
#[verus_spec(opens_invariants none no_unwind)]
pub unsafe fn ptr_read_u8(p: *const u8) -> u8 {
    p.read_volatile()
}
