# Obelus Architecture & Roadmap (`v1.0`)

Offline visual, structural, and scan-vs-digital document diff platform for legal, finance, and agency professionals. Designed as an **Open-Core** product: an auditable zero-upload Web WASM funnel paired with a native `Tauri v2` Desktop Pro application.

---

## Architecture

```text
+-----------------------------------------------------------------------+
|  packages/ui (React + TypeScript + pdfjs-dist + Airy Studio/Obsidian) |
|  Side-by-Side | Curtain | Heatmap | DOCX OOXML | Critical Value Radar |
+-----------------------------------+-----------------------------------+
                                    |  ObelusBridge interface
                 +------------------+------------------+
                 v                                     v
   +---------------------------+        +-----------------------------+
   | apps/web (Zero-Upload)    |        | apps/desktop (Tauri v2 Pro) |
   | wasm32-unknown-unknown    |        | Native IPC commands         |
   +-------------+-------------+        +--------------+--------------+
                 |                                     |
                 v                                     v
   +---------------------------+        +-----------------------------+
   | crates/obelus-core (MIT)  | <----- | crates/obelus-pro (Commerc.)|
   | - Token & box alignment   |        | - Perspective deskew        |
   | - Pixel delta heatmaps    |        | - Shadow normalization      |
   | - Pure-Rust DOCX OOXML    |        | - Tesseract OCR alignment   |
   | - Critical Value Radar    |        | - Signature & Stamp detect  |
   | - SHA-256 digests         |        | - A4 Audit Dossier PDF      |
   +---------------------------+        +-----------------------------+
```

---

## Frozen Domain Contracts (Locked in `M1`)

All crates and UI bridge layers share deterministic `serde`-serializable types defined in `crates/obelus-core/src/contracts.rs`:

- `FileDigest`: `{ name: String, sha256: String, byte_len: u64, page_count: u32 }`
- `WordBox`: `{ text: String, page: u32, x: f32, y: f32, w: f32, h: f32, confidence: f32 }`
- `FindingKind`: `Currency | PaymentTerm | Date | Percentage | NegationFlip | SignatureStamp`
- `CriticalFinding`: `{ id: String, kind: FindingKind, page: u32, section: Option<String>, before: String, after: String, note: String, box_a: Option<Rect>, box_b: Option<Rect> }`
- `PageDelta`: `{ page: u32, deskew_deg: f32, change_count: u32, removed_boxes: Vec<Rect>, added_boxes: Vec<Rect>, heatmap_png: Option<Vec<u8>> }`
- `DocxStructuralDiff`: `{ author_a: Option<String>, author_b: Option<String>, unresolved_tracked_changes: u32, sections: Vec<DocxSectionDelta>, header_footer_identical: bool }`
- `DiffReport`: `{ schema_version: u32, file_a: FileDigest, file_b: FileDigest, pages: Vec<PageDelta>, findings: Vec<CriticalFinding>, docx: Option<DocxStructuralDiff> }`
- `AuditDossierInput`: `{ report: DiffReport, generated_at: String, dossier_id: String, proof_crops: Vec<ProofCrop> }`

---

## Open-Core Boundary & Explicit `v1.0` Non-Goals

| Tier | Pricing Target | Included Scope |
| :--- | :--- | :--- |
| **Open Core (`crates/obelus-core`, `apps/web`)** | Free (`MIT` / `Apache-2.0`) | Zero-upload Web WASM instant try-it (`0 bytes` uploaded), digital PDF-vs-PDF & image visual/word diff, pure-Rust DOCX OOXML diff, auditable source code |
| **Desktop Pro (`crates/obelus-pro`, `apps/desktop`)** | `$15/mo` or `$99/yr` individual · `$29/seat/mo` team | Native `.msi`/`.dmg`/`.deb`/`.AppImage` installers, Scan-vs-Digital deskew + Tesseract OCR alignment, Signature & Stamp presence detection, Tamper-Evident A4 Audit Dossier PDF |

**Explicit `v1.0` non-goals:** Visual pixel-exact DOCX/PPTX rendering, batch folder diffing (`v1.1` Pro), cloud accounts/sync, true destructive PDF redaction, and mobile camera capture (**DocScan** companion flagship).

---

## Milestone Queue (`M1` to `M6`)

| Done | ID | Phase | Track | Title | Model Tier | Depends On |
| :-: | :--- | :---: | :--- | :--- | :--- | :--- |
| [x] | `M1` | A | `foundation` | Workspace Scaffold, Frozen Contracts & Fixture Corpus | `planner-executor` | - |
| [x] | `M2` | A | `foundation` | Core Diff Engine, DOCX OOXML Diff, Critical Value Radar & WASM Bindings | `planner-executor` | `M1` |
| [x] | `M3` | B | `pro-engine` | Pro Scan-vs-Digital Deskew, Tesseract OCR Alignment, Signature Detector & A4 Dossier PDF | `planner-executor` | `M2` |
| [x] | `M4` | B | `ui-web` | Airy Studio + Obsidian UI Shell, `pdfjs-dist` Viewer, Curtain, Radar & Web WASM App | `visual-fast` | `M2` |
| [x] | `M5` | C | `integration` | Tauri v2 Desktop Pro Integration, Native IPC & Full-Story Verification | `planner-executor` | `M3`, `M4` |
| [x] | `M6` | C | `release` | Packaging CI, Security/Deslop Audit, Launch README & `v1.0.0` Release Prep | `visual-fast` | `M5` |

### Parallelism Note
- **Phase A (`M1`, `M2`):** Strictly sequential until `obelus-core` contracts and WASM bindings merge to `main`.
- **Phase B (`M3`, `M4`):** Strictly disjoint (`crates/obelus-pro/**` vs `packages/ui/**` + `apps/web/**`); safe to run concurrently using `git worktree`.
- **Phase C (`M5`, `M6`):** Integration and release verification after both Phase B Draft PRs merge.

## Re-Plan Triggers
- `tesseract` subprocess or OCR latency exceeds 5 seconds per scanned page on standard contracts.
- `pdfjs-dist` worker bundling triggers CSP or offline font/cmap errors inside Tauri WebView.
- Signature & Stamp heuristic produces false positives on plain horizontal rules or form checkboxes.
