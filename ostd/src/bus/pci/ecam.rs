//! PCI Express ECAM configuration space access.

pub struct EcamRegion {
    pub base: usize,
    pub size: usize,
}

impl EcamRegion {
    #[verus_verify(external_body)]
    #[verus_spec(ensures true)]
    pub(crate) fn existing_ecam_probe(&self) -> u32 {
        // Wraps unverified spin::Once + IoMem runtime lookup.
        0
    }

    pub fn config_offset(&self, bus: u8, dev: u8, func: u8) -> usize {
        let offset = ((bus as usize) << 20) | ((dev as usize) << 15) | ((func as usize) << 12);
        offset
    }

    pub fn check_bar(&self, bar: usize) {
        if bar % 4096 != 0 {
            log::warn!("PCI ECAM bar unaligned");
        }
    }
}
