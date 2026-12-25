# Changelog

All notable changes to Obelus are documented in this file.
The format follows Keep a Changelog and Semantic Versioning.

## [1.0.0] - 2026-12-25

### Added
- **Shared Core (`crates/obelus-core`):** Frozen `SCHEMA_VERSION = 1` domain contracts, deterministic SHA-256 digest helpers, Myers word-box reading-order diffing with linear fallback, RGBA pixel-delta heatmap PNG synthesis (with DPI resampling and mismatched aspect-ratio handling), pure-Rust OOXML DOCX structural comparison with bounded ZIP extraction, Critical Value Radar (currency across `$`, `€`, `£`, `₱`, and ISO codes; payment terms; dates; percentages; negation and obligation flips), and `wasm-bindgen` entry points under `--features wasm`.
- **Desktop Pro Engine (`crates/obelus-pro`):** Illumination normalization, horizontal-projection skew detection and counter-rotation deskew, translation alignment, local Tesseract TSV OCR runner with RAII temp cleanup and subprocess timeout killing, handwritten signature and wet-ink stamp presence detector (rejecting blank rules, checkboxes, and body text), and standalone XSS-safe A4 HTML and PDF 1.4 Audit Dossier exporters.
- **Shared UI (`packages/ui`):** Direction A (`Airy Studio` light and `Obsidian Desk` dark) interface with `04. Twin Leaves` brand mark, offline bundled `@fontsource/figtree` and `@fontsource/jetbrains-mono` fonts, offline `pdfjs-dist` Web Worker renderer, `SideBySideView`, `CurtainView`, `HeatmapView`, `DocxDiffView`, `RadarPopover`, `DossierPreviewModal`, and `ObelusBridge` / `createTauriBridge` adapters.
- **Zero-Upload Web App (`apps/web`):** Client-side Vite + React + WASM app bundling synthetic contract samples with zero outbound network requests during comparison runs.
- **Desktop Pro Shell (`apps/desktop`):** `Tauri v2` application with `04. Twin Leaves` icons, strict offline CSP, least-privilege capabilities, `SelectedPathsState` path-allowlist security guards, and native IPC wrappers for DOCX, Scan-vs-Digital, Signature & Stamp, and A4 PDF dossier export.
- **Verification & CI:** Full-story verification script (`scripts/verify-obelus.mjs`), synthetic zero-PII fixture corpus (`fixtures/`), GitHub Actions CI (`.github/workflows/ci.yml`), and cross-platform release packaging workflow (`.github/workflows/release.yml`).
