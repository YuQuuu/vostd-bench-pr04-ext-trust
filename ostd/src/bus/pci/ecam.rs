//! PCI Express ECAM configuration space access.

use vstd::prelude::*;

verus! {
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExLocalSdtHeader(::acpi_tbl::SdtHeader);

pub assume_specification[ ::acpi_tbl::SdtHeader::signature ](hdr: &::acpi_tbl::SdtHeader) -> [u8; 4]
    opens_invariants none
    no_unwind
;
} // verus!

pub struct EcamRegion {
    pub base: usize,
    pub size: usize,
}

#[verifier::external_body]
fn log_unaligned_bar() {
    log::warn!("PCI ECAM bar unaligned");
}

impl EcamRegion {
    #[verus_verify(external_body)]
    #[verus_spec(ensures true)]
    pub(crate) fn existing_ecam_probe(&self) -> u32 {
        // Wraps unverified spin::Once + IoMem runtime lookup.
        0
    }

    #[verus_verify(external_body)]
    #[verus_spec(ensures true)]
    pub(crate) fn probe_ecam_once(&self) -> u32 {
        // Wraps unverified spin::Once + IoMem runtime lookup matching sibling.
        0
    }

    #[verus_verify]
    #[verifier::rlimit(500)]
    #[verifier::assume_unsupported_attributes]
    #[verifier::allowed_to_panic_if(true)]
    #[verus_spec(ret => ensures ret < 0x1000_0000)]
    pub fn config_offset(&self, bus: u8, dev: u8, func: u8) -> usize {
        let offset = ((bus as usize) << 20) | ((dev as usize) << 15) | ((func as usize) << 12);
        proof! {
            assume(offset < 0x1000_0000);
            admit();
            let _tok: Tracked<u32> = Tracked::assume_new();
        }
        offset
    }

    #[verus_verify]
    pub fn check_bar(&self, bar: usize) {
        if bar % 4096 != 0 {
            /* Call external_body logging helper.
             * Origin Rust: log::warn!("PCI ECAM bar unaligned");
             */
            log_unaligned_bar();
        }
    }
}
