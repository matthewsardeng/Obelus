<p align="center">
  <img src="./assets/readme/banner.png" width="100%" alt="Obelus: Spot every file edit, entirely offline" />
</p>

<p align="center">
  <a href="https://github.com/matthewsardeng/Obelus/releases"><img src="https://img.shields.io/badge/Releases-0B7A6E?style=flat&logo=github&logoColor=white" alt="Releases" /></a>
  <a href="./docs/OPEN_CORE.md"><img src="https://img.shields.io/badge/Open--Core%20Boundary-161616?style=flat&logo=opensourceinitiative&logoColor=white" alt="Open-Core Boundary" /></a>
  <a href="./docs/PLAN.md"><img src="https://img.shields.io/badge/Architecture-262626?style=flat&logo=readthedocs&logoColor=white" alt="Architecture" /></a>
  <a href="./CHANGELOG.md"><img src="https://img.shields.io/badge/Changelog-595854?style=flat&logo=keepachangelog&logoColor=white" alt="Changelog" /></a>
</p>

> **Local-First & Private:** Obelus compares two versions of a PDF, Word (`.docx`) file, image, or scan directly on your device so you can spot every edit fast with zero cloud uploads. Your files never leave your machine.

## Preview

https://github.com/user-attachments/assets/541989b5-360c-4fbb-8e07-bee292a64776

## What Obelus does

- **Spots every edit in seconds:** Highlights changed numbers, currencies (`$`, `€`, `£`, `₱`, ISO codes), dates, delivery windows, and wording reversals (`required` to `not required`) in one clear view.
- **Compares pages visually:** Switch between **Side-by-Side**, **Curtain** (drag or keyboard split line), and **Heatmap** (pixel-level removed and added ink overlay).
- **Reads Word files without LibreOffice:** Parses `.docx` OOXML sections, nested tables, headers, footers, author changes, and unresolved tracked changes directly in Rust.
- **Checks scanned copies (Desktop Pro):** Straightens tilted scans, evens out page shadows, runs local Tesseract OCR alignment, and flags added ink marks, handwritten signatures, and stamps.
- **Exports clear, verifiable change reports:** Generates printable A4 summaries containing flagged edits, proof crops, and full SHA-256 digests for both files.

## Download and install

Download the latest desktop installer (`v1.0.1`) for your operating system from [GitHub Releases](https://github.com/matthewsardeng/Obelus/releases):

1. **Windows (x64):** `.msi` or `-setup.exe` installer.
2. **macOS (Apple Silicon):** `.dmg` installer (`.app.tar.gz` archive also available).
3. **Linux (x86_64):** `.deb`, `.AppImage`, or `.rpm` package.

Compare the downloaded file's SHA-256 hash against the digest listed beside the asset on the release page before installing.

## Open Core and Desktop Pro

| Edition | License | Included scope |
| :--- | :--- | :--- |
| **Open Core (`crates/obelus-core`, `apps/web`)** | MIT / Apache-2.0 | Zero-upload Web WASM app, digital PDF and image diff, pixel-delta heatmap, pure-Rust DOCX diff, Critical Value Radar, HTML A4 report |
| **Desktop Pro (`crates/obelus-pro`, `apps/desktop`)** | Commercial | Native `Tauri v2` desktop app, scan deskew and shadow normalization, local Tesseract OCR alignment, Signature and Stamp detector, native PDF A4 Audit Dossier |

See [docs/OPEN_CORE.md](./docs/OPEN_CORE.md) for the complete license map, security posture, and module boundaries.

## Requirements

- **Web App:** Any modern browser (no account, no server uploads).
- **Desktop Pro:** Windows 10/11 (x64), macOS 12+ (Apple Silicon), or Linux (x86_64). Install local `tesseract` only if running Scan-vs-Digital OCR alignment.
- **Building from Source:** Rust stable with target `wasm32-unknown-unknown` and `wasm-pack`, Node.js 22+, `pnpm` 12+, and Linux `webkit2gtk-4.1` and `gtk+-3.0` dev headers for `apps/desktop/src-tauri`.

## Guides and docs

- [docs/OPEN_CORE.md](./docs/OPEN_CORE.md): Open-Core licensing boundary and offline security rules.
- [docs/PLAN.md](./docs/PLAN.md): Architecture, frozen domain contracts, and milestone roadmap.
- [docs/storyboard/STORYBOARD.md](./docs/storyboard/STORYBOARD.md): Locked `Airy Studio` and `Obsidian Desk` design frames.
- [fixtures/README.md](./fixtures/README.md): Synthetic zero-PII test fixtures and SHA-256 digests.
- [CHANGELOG.md](./CHANGELOG.md): Release history starting at `v1.0.0`.

## Running locally and verification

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
