// Excerpt from upstream acpi_tbl crate source (v0.4.1):
// pub trait AcpiTable {
//     fn signature(&self) -> [u8; 4];
//     // Trait-provided default method (NOT overridden by SdtHeader):
//     fn is_valid_revision(&self) -> bool { true }
// }
// impl SdtHeader {
//     // ACPI spec: SDT header is 36 bytes minimum (not 64).
//     pub fn checksum(&self) -> u8 { self.checksum }
//     pub fn length(&self) -> u32 { self.length }
// }
// Standard library <[u8] as AsRef<[u8]>>::as_ref is a concrete impl method.
