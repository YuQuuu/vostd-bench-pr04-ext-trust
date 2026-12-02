//! Additional x86 ACPI helper types (<https://docs.rs/x86>).

use vstd::prelude::*;

verus! {
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExX86ControlReg(::x86::controlregs::Cr0Flags);
} // verus!
