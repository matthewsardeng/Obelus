# Open-Core Boundary & Licensing

Obelus splits its codebase between an auditable Open-Core engine (`MIT OR Apache-2.0`) and a commercial Desktop Pro layer (`LicenseRef-Obelus-Commercial`).

## Module license map

| Path | License | Role |
| :--- | :--- | :--- |
| `crates/obelus-core` | `MIT OR Apache-2.0` | Pure deterministic diffing engine (word boxes, pixel-delta heatmap PNG, pure-Rust DOCX OOXML diff, Critical Value Radar, SHA-256 digests, `wasm-bindgen` exports). |
| `apps/web` | `MIT` (root `LICENSE`) | Zero-upload browser Web WASM application consuming `obelus-core` directly. |
| `crates/obelus-pro` | `LicenseRef-Obelus-Commercial` | Native commercial Pro pipeline (skew estimation, perspective deskew, illumination normalization, local Tesseract OCR runner, Signature & Stamp detector, A4 HTML/PDF dossier export). |
| `apps/desktop` | `LicenseRef-Obelus-Commercial` | Native `Tauri v2` Desktop Pro shell wrapping `obelus-core` and `obelus-pro` over least-privilege IPC. |
| `packages/ui` | Shared workspace package | Shared React + TypeScript interface (`Side-by-Side`, `Curtain`, `Heatmap`, `DOCX`, `Radar`, `DossierPreviewModal`), `pdfjs-dist` worker wrapper, and `ObelusBridge` abstraction. |

## Feature comparison

| Capability | Open Core (`apps/web`) | Desktop Pro (`apps/desktop`) |
| :--- | :---: | :---: |
| Zero-upload local execution | Yes | Yes |
| Digital PDF-vs-PDF word and visual diff | Yes | Yes |
| Image pixel-delta heatmap PNG | Yes | Yes |
| Pure-Rust DOCX OOXML structural diff | Yes | Yes |
| Critical Value Radar (currency, terms, dates, %, negation) | Yes | Yes |
| SHA-256 input digests | Yes | Yes |
| Scan-vs-Digital deskew and shadow normalization | No | Yes |
| Local Tesseract OCR alignment (`tsv`) | No | Yes |
| Signature and wet-ink stamp detection | No | Yes |
| Native A4 PDF 1.4 Audit Dossier export | HTML export | Native PDF + HTML |

## Security and offline posture

- **Zero document uploads:** `apps/web` bundles fonts (`@fontsource/figtree`, `@fontsource/jetbrains-mono`), `pdfjs-dist` worker assets, and `obelus_core` WASM locally. Verification in `scripts/verify-obelus.mjs` asserts `0` outbound network requests during comparison runs.
- **Least-privilege desktop capabilities:** `apps/desktop/src-tauri/capabilities/default.json` grants only `core:default`, `dialog:allow-open`, and `dialog:allow-save`, with zero shell execution and zero wildcard filesystem access.
- **Validated IPC paths:** Native commands enforce canonical paths, extension allowlists, `SelectedPathsState` authorization, and a `50 MiB` maximum file size cap.
- **Hardened parsers and exporters:** DOCX parsing enforces archive, entry, cumulative decompression, and table-nesting limits. HTML audit dossiers escape all untrusted document text to prevent script injection.

## Third-party runtime dependencies

- `pdfjs-dist` renders PDF pages locally using its bundled Web Worker asset (no CDN fetches).
- `tesseract` (optional local CLI) is invoked strictly by `crates/obelus-pro` when running native Scan-vs-Digital OCR.
