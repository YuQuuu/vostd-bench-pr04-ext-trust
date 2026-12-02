//! External specifications for `acpi_tbl` (<https://docs.rs/acpi_tbl>).

use vstd::prelude::*;

use ::acpi_tbl::{SdtHeader, tables::{self, Fadt}};

verus! {
#[verifier::external_trait_specification]
#[verifier::external_trait_private_bound(acpi_tbl::private::Sealed)]
pub trait ExAcpiTable {
    type ExternalTraitSpecificationFor: ::acpi_tbl::AcpiTable;
    fn signature(&self) -> [u8; 4];
}

#[verifier::external_type_specification]
pub struct ExMadt(::acpi_tbl::Madt);

#[verifier::external_type_specification]
pub struct ExRsdp(acpi_tbl::Rsdp);

pub assume_specification[ tables::mcfg_count ](m: &tables::Mcfg) -> usize
    opens_invariants none
    no_unwind
;

pub assume_specification[ ::acpi_tbl::SdtHeader::length ](hdr: &SdtHeader) -> u32
    ensures
        true,
;

pub assume_specification[ ::acpi_tbl::SdtHeader::checksum ](hdr: &SdtHeader) -> u8
    requires
        hdr.spec_length() >= 64,
    opens_invariants none
    no_unwind
;

pub assume_specification[ <::acpi_tbl::SdtHeader as ::acpi_tbl::AcpiTable>::is_valid_revision ](hdr: &SdtHeader) -> bool;

pub assume_specification[ <[u8] as AsRef<[u8]>>::as_ref ](s: &[u8]) -> &[u8]
    ensures
        true,
;
} // verus!
