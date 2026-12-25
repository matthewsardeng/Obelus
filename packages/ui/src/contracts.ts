/**
 * Current wire schema version emitted by `DiffReport`.
 * Mirrors `crates/obelus-core/src/contracts.rs`.
 */
export const SCHEMA_VERSION = 1;

/** Immutable identity and content digest for an input document. */
export interface FileDigest {
  name: string;
  sha256: string;
  byte_len: number;
  page_count: number;
}

/** Axis-aligned bounding box in page coordinate space. */
export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** Extracted or OCR-recognized token with bounding box and confidence score. */
export interface WordBox {
  text: string;
  page: number;
  x: number;
  y: number;
  w: number;
  h: number;
  confidence: number;
}

/** Category of a high-impact document change surfaced by the Critical Value Radar. */
export type FindingKind =
  | 'currency'
  | 'payment_term'
  | 'date'
  | 'percentage'
  | 'negation_flip'
  | 'signature_stamp';

/** Actionable semantic or visual difference linking both source documents. */
export interface CriticalFinding {
  id: string;
  kind: FindingKind;
  page: number;
  section: string | null;
  before: string;
  after: string;
  note: string;
  box_a: Rect | null;
  box_b: Rect | null;
}

/** Visual and geometric comparison summary for a single aligned page pair. */
export interface PageDelta {
  page: number;
  deskew_deg: number;
  change_count: number;
  removed_boxes: Rect[];
  added_boxes: Rect[];
  heatmap_png: number[] | null;
}

/** Changed cell inside a DOCX OOXML table. */
export interface DocxTableCellDelta {
  table_index: number;
  row: number;
  col: number;
  before: string;
  after: string;
}

/** Structural diff entry for a DOCX section and its embedded table changes. */
export interface DocxSectionDelta {
  heading: string;
  index: number;
  before: string;
  after: string;
  table_deltas: DocxTableCellDelta[];
}

/** Structural OOXML comparison metadata across two DOCX documents. */
export interface DocxStructuralDiff {
  author_a: string | null;
  author_b: string | null;
  unresolved_tracked_changes: number;
  sections: DocxSectionDelta[];
  header_footer_identical: boolean;
}

/** Top-level versioned comparison report emitted by `obelus-core` and `obelus-pro`. */
export interface DiffReport {
  schema_version: number;
  file_a: FileDigest;
  file_b: FileDigest;
  pages: PageDelta[];
  findings: CriticalFinding[];
  docx: DocxStructuralDiff | null;
}

/** Cropped visual evidence paired with a `CriticalFinding` for audit dossiers. */
export interface ProofCrop {
  finding_id: string;
  page: number;
  region: Rect;
  crop_a_png: number[] | null;
  crop_b_png: number[] | null;
  caption: string;
}

/** Input payload consumed by the printable A4 Audit Dossier exporter. */
export interface AuditDossierInput {
  report: DiffReport;
  generated_at: string;
  dossier_id: string;
  proof_crops: ProofCrop[];
}

/** Request payload passed to `compare_word_boxes_json`. */
export interface WordBoxCompareRequest {
  file_a: FileDigest;
  file_b: FileDigest;
  boxes_a: WordBox[];
  boxes_b: WordBox[];
}
