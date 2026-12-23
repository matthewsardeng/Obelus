//! Frozen serde-serializable domain contracts shared across native, WASM, and UI boundaries.

use serde::{Deserialize, Serialize};

/// Current wire schema version emitted by [`DiffReport`].
pub const SCHEMA_VERSION: u32 = 1;

/// Immutable identity and content digest for an input document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileDigest {
    pub name: String,
    pub sha256: String,
    pub byte_len: u64,
    pub page_count: u32,
}

/// Axis-aligned bounding box in page coordinate space.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// Extracted or OCR-recognized token with bounding box and confidence score.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WordBox {
    pub text: String,
    pub page: u32,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub confidence: f32,
}

impl WordBox {
    /// Returns the bounding rectangle of this token.
    pub fn rect(&self) -> Rect {
        Rect {
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.h,
        }
    }
}

/// Category of a high-impact document change surfaced by the Critical Value Radar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingKind {
    Currency,
    PaymentTerm,
    Date,
    Percentage,
    NegationFlip,
    SignatureStamp,
}

/// Actionable semantic or visual difference linking both source documents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CriticalFinding {
    pub id: String,
    pub kind: FindingKind,
    pub page: u32,
    pub section: Option<String>,
    pub before: String,
    pub after: String,
    pub note: String,
    pub box_a: Option<Rect>,
    pub box_b: Option<Rect>,
}

/// Visual and geometric comparison summary for a single aligned page pair.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageDelta {
    pub page: u32,
    pub deskew_deg: f32,
    pub change_count: u32,
    pub removed_boxes: Vec<Rect>,
    pub added_boxes: Vec<Rect>,
    pub heatmap_png: Option<Vec<u8>>,
}

/// Changed cell inside a DOCX OOXML table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocxTableCellDelta {
    pub table_index: u32,
    pub row: u32,
    pub col: u32,
    pub before: String,
    pub after: String,
}

/// Structural diff entry for a DOCX section and its embedded table changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocxSectionDelta {
    pub heading: String,
    pub index: u32,
    pub before: String,
    pub after: String,
    pub table_deltas: Vec<DocxTableCellDelta>,
}

/// Structural OOXML comparison metadata across two DOCX documents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocxStructuralDiff {
    pub author_a: Option<String>,
    pub author_b: Option<String>,
    pub unresolved_tracked_changes: u32,
    pub sections: Vec<DocxSectionDelta>,
    pub header_footer_identical: bool,
}

/// Top-level versioned comparison report emitted by `obelus-core` and `obelus-pro`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiffReport {
    pub schema_version: u32,
    pub file_a: FileDigest,
    pub file_b: FileDigest,
    pub pages: Vec<PageDelta>,
    pub findings: Vec<CriticalFinding>,
    pub docx: Option<DocxStructuralDiff>,
}

/// Cropped visual evidence paired with a [`CriticalFinding`] for audit dossiers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProofCrop {
    pub finding_id: String,
    pub page: u32,
    pub region: Rect,
    pub crop_a_png: Option<Vec<u8>>,
    pub crop_b_png: Option<Vec<u8>>,
    pub caption: String,
}

/// Input payload consumed by the printable A4 Audit Dossier exporter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuditDossierInput {
    pub report: DiffReport,
    pub generated_at: String,
    pub dossier_id: String,
    pub proof_crops: Vec<ProofCrop>,
}
