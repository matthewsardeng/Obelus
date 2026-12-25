<p align="center">
  <img src="./assets/readme/banner.svg" width="100%" alt="Obelus: Offline document comparison for contracts, PDFs, and Word files" />
</p>

<p align="center">
  <a href="./docs/PLAN.md"><img src="https://img.shields.io/badge/Architecture-0B7A6E?style=flat&logo=diagramsdotnet&logoColor=white" alt="Architecture" /></a>
  <a href="./docs/OPEN_CORE.md"><img src="https://img.shields.io/badge/Open--Core%20Boundary-161619?style=flat&logo=opensourceinitiative&logoColor=white" alt="Open-Core Boundary" /></a>
  <a href="./CHANGELOG.md"><img src="https://img.shields.io/badge/Changelog-475569?style=flat&logo=keepachangelog&logoColor=white" alt="Changelog" /></a>
</p>

Obelus compares original contracts, PDFs, images, and Word (`.docx`) files directly on your device so sensitive agreements never leave your machine.

## Preview

<p align="center">
  <img src="./docs/storyboard/01-side-by-side-stage.png" width="49%" alt="Obelus Side-by-Side light mode comparing a digital contract with a scanned return" />
  <img src="./docs/storyboard/04-obsidian-dark-docx.png" width="49%" alt="Obelus Obsidian dark mode showing pure-Rust DOCX structural changes" />
</p>

## What Obelus does

- **Spot money, date, and obligation flips fast:** Flags changed amounts (`$`, `€`, `£`, `₱`, ISO codes), payment terms, dates, percentages, and negation reversals (`shall retain` to `shall not retain`) in the Critical Value Radar.
- **Compare pages visually:** Switch between **Side-by-Side**, **Curtain** (drag or keyboard split line), and **Heatmap** (pixel-level removed and added ink overlay).
- **Read Word files without LibreOffice:** Parses `.docx` OOXML sections, nested tables, headers, footers, author changes, and unresolved tracked changes directly in Rust.
- **Verify scanned returns (Desktop Pro):** Straightens tilted scans, evens out page shadows, runs local Tesseract OCR alignment, and flags added handwritten signatures and wet-ink stamps.
- **Export tamper-evident audit reports:** Produces printable A4 reports containing critical deltas, proof crops, and full SHA-256 input digests.

## Open Core and Desktop Pro

| Edition | License | Included scope |
| :--- | :--- | :--- |
| **Open Core (`crates/obelus-core`, `apps/web`)** | MIT / Apache-2.0 | Zero-upload Web WASM app, digital PDF and image diff, pixel-delta heatmap, pure-Rust DOCX diff, Critical Value Radar, HTML A4 report |
| **Desktop Pro (`crates/obelus-pro`, `apps/desktop`)** | Commercial | Native `Tauri v2` desktop app, scan deskew and shadow normalization, local Tesseract OCR alignment, Signature and Stamp detector, native PDF A4 Audit Dossier |

See [docs/OPEN_CORE.md](./docs/OPEN_CORE.md) for the complete license map, security posture, and module boundaries.

## Guides and docs

- [docs/PLAN.md](./docs/PLAN.md): Architecture, frozen domain contracts, and milestone roadmap.
- [docs/OPEN_CORE.md](./docs/OPEN_CORE.md): Open-Core licensing boundary and offline security rules.
- [docs/storyboard/STORYBOARD.md](./docs/storyboard/STORYBOARD.md): Locked `Airy Studio` and `Obsidian Desk` design frames.
- [fixtures/README.md](./fixtures/README.md): Synthetic zero-PII test fixtures and SHA-256 digests.
- [CHANGELOG.md](./CHANGELOG.md): Release history starting at `v1.0.0`.

## Running locally

### Prerequisites

- Rust toolchain (`stable`) with target `wasm32-unknown-unknown` and `wasm-pack`
- Node.js 22+ and `pnpm` 12+
- Local `tesseract` CLI (optional; required for `obelus-pro` Scan-vs-Digital OCR tests)
- Linux `webkit2gtk-4.1` and `gtk+-3.0` dev headers (required only for `apps/desktop/src-tauri`)

### Build and verify

```bash
# Install JavaScript workspace packages
pnpm install --ignore-scripts

# Run Rust core and Pro tests (plus WASM target checks)
cargo test --workspace
cargo check -p obelus-core --target wasm32-unknown-unknown
cargo check -p obelus-core --target wasm32-unknown-unknown --features wasm

# Test native Tauri v2 desktop IPC and security guards
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml

# Run UI tests, typecheck, and build all frontends (including WASM)
pnpm --filter @obelus/ui test
pnpm -r typecheck
pnpm -r build

# Run full-story verification (zero-upload browser proof + desktop security checks)
node scripts/verify-obelus.mjs
```

To run the zero-upload web app in development mode:

```bash
pnpm --filter @obelus/web run dev
```

## License

Root repository and `apps/web` are licensed under the [MIT License](./LICENSE). `crates/obelus-core` is dual-licensed under `MIT OR Apache-2.0`. `crates/obelus-pro` and `apps/desktop` are proprietary components documented in [docs/OPEN_CORE.md](./docs/OPEN_CORE.md).
