//! Native commercial Pro engine crate consuming frozen `obelus-core` contracts.

pub mod deskew;
pub mod dossier;
pub mod error;
pub mod image;
pub mod ocr;
pub mod pipeline;
pub mod signature;

pub use obelus_core::contracts::{
    AuditDossierInput, CriticalFinding, DiffReport, FindingKind, ProofCrop, SCHEMA_VERSION,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reexports_frozen_core_contracts() {
        assert_eq!(SCHEMA_VERSION, 1);
        let _kind = FindingKind::SignatureStamp;
    }
}
