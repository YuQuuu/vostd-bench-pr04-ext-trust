//! OSTD-internal PCI context contract linking external ECAM descriptors to OSTD's PciModel.

use vstd::prelude::*;

verus! {
pub ghost struct PciModel {
    pub segment: u16,
}

pub open spec fn model_matches_segment(m: PciModel, seg: u16) -> bool {
    m.segment == seg
}
} // verus!
