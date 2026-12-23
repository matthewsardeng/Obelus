# Obelus Project Rules

- **Locked Project Root:** `/home/matt/Documents/Work/Obelus`
- **Product:** Offline visual, structural, and scan-vs-digital document diff tool for legal, finance, and agency professionals.
- **License & Open-Core Posture:** Root repository and `crates/obelus-core` are Open-Core (`MIT` / `Apache-2.0` intent; root `LICENSE` is MIT). `crates/obelus-pro` marks the commercial Desktop Pro boundary (Scan-vs-Digital deskew + OCR alignment, Signature & Stamp presence detection, Tamper-Evident A4 Audit Dossier PDF export).

## Architecture Invariants

- **Shared Rust Core (`crates/obelus-core`):** Pure deterministic diffing targeting both native Rust and `wasm32-unknown-unknown` (no filesystem or network I/O inside WASM code paths).
- **Commercial Native Module (`crates/obelus-pro`):** Native-only crate consuming `obelus-core` frozen contracts (`DiffReport`, `CriticalFinding`, `AuditDossierInput`) for perspective deskew, local Tesseract OCR alignment, Signature & Stamp detection, and A4 PDF dossier generation.
- **PDF Rendering Split:** Render PDF pages offline via `pdfjs-dist` (Web Worker + Canvas) inside `packages/ui`, passing extracted text/word boxes and raster buffers to `obelus-core` / `obelus-pro`. Zero external network calls or cloud uploads.
- **Zero-Upload Guarantee:** `apps/web` must emit `0` document upload requests during comparison runs.
- **Pure-Rust DOCX:** Parse OOXML (`word/document.xml`, headers, footers, tables, tracked changes) directly in `crates/obelus-core` with zero LibreOffice dependency.

## Locked Brand & Visual Direction

- **Approved Storyboard:** `docs/storyboard/STORYBOARD.md` (Direction A: **Airy Studio** light `#F9FAFC` + `#0B7A6E` and **Obsidian Desk** dark `#0E0E10` + `#14B8A6`).
- **Brand Mark:** `assets/brand/obelus-mark.svg` (`04. Twin Leaves`, single-path `fill-rule="evenodd"`, `viewBox="0 0 32 32"`).
- **UI Rules (`sardine-design`):** Bundle fonts offline (`@fontsource/plus-jakarta-sans` or `@fontsource/figtree` + `@fontsource/jetbrains-mono`), single elevation declaration per surface, zero filler telemetry slogans, zero rounded pill/badge walls, zero one-sided `3px` accent bars on cards, WCAG 2.2 AA contrast, and native desktop WebView ergonomics (`user-select: none` chrome, selectable document/hash values).

## Shell PATH Preflight & Verification Commands

```bash
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/share/mise/shims:/usr/lib/rustup/bin:$PATH"
cargo test --workspace
cargo check -p obelus-core --target wasm32-unknown-unknown
pnpm -r typecheck
pnpm -r build
python3 /home/matt/.gemini/config/skills/sardine-launch/scripts/validate-roadmap.py "/home/matt/Documents/Work/Obelus"
```

## Working Rules & Active Skills

- Primary workflow: `sardine-mode` (plus `sardine-design`, `sardine-verify`, `sardine-review`, `sardine-prose`, `sardine-readme`, `sardine-github`).
- Work strictly on dedicated feature branches (`feat/m<k>-*`) and open Draft PRs (`gh pr create --draft`). Never push directly to `main`.
- Keep `.antigravity/state.md` under 35 lines and update ONLY the active milestone in `docs/roadmap/state.json`.
- Permit only formal open-source comments (API docstrings, non-obvious *why* invariants, machine directives). Zero narration slop, zero stray TODOs, zero `U+2014` em dashes in docs/prose.
