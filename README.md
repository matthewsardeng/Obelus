<p align="center">
  <img src="./assets/readme/banner.png" width="100%" alt="Obelus: spot every file edit, entirely offline" />
</p>

<p align="center">
  <a href="https://github.com/matthewsardeng/Obelus/releases"><img src="https://img.shields.io/badge/Releases-0B7A6E?style=flat&logo=github&logoColor=white" alt="Releases" /></a>
  <a href="./docs/OPEN_CORE.md"><img src="https://img.shields.io/badge/Open--Core%20Boundary-161616?style=flat&logo=opensourceinitiative&logoColor=white" alt="Open-Core Boundary" /></a>
  <a href="./docs/PLAN.md"><img src="https://img.shields.io/badge/Architecture-262626?style=flat&logo=readthedocs&logoColor=white" alt="Architecture" /></a>
  <a href="./CHANGELOG.md"><img src="https://img.shields.io/badge/Changelog-595854?style=flat&logo=keepachangelog&logoColor=white" alt="Changelog" /></a>
</p>

> **Local-first and private:** Obelus compares two versions of a PDF, Word (`.docx`) file, image, or scan directly on your device with zero cloud uploads.

## Preview

https://github.com/user-attachments/assets/3024b41d-169d-42e8-833b-77e1b80652c4

## What Obelus does

- **Spots critical edits fast:** Flags changed numbers, currencies (`$`, `€`, `£`, `₱`, ISO codes), dates, delivery windows, and wording reversals (`required` to `not required`).
- **Compares pages visually:** Switch between **Side-by-Side**, **Curtain** (drag or keyboard split line), and **Heatmap** overlays.
- **Reads Word files natively:** Parses `.docx` OOXML sections, nested tables, headers, footers, author edits, and tracked changes directly in Rust without LibreOffice.
- **Checks scanned copies (Desktop Pro):** Deskews tilted scans, evens out shadows, runs local Tesseract OCR alignment, and flags added ink, signatures, and stamps.
- **Exports verifiable reports:** Generates printable A4 summaries with flagged edits, proof crops, and SHA-256 digests for both files.

## Download and install

Download the latest desktop installer (`v1.0.1`) from [GitHub Releases](https://github.com/matthewsardeng/Obelus/releases):

<table>
  <thead>
    <tr>
      <th width="280" align="left">Platform</th>
      <th width="980" align="left">Packages</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><strong>Windows (x64)</strong></td>
      <td><code>.msi</code> or <code>-setup.exe</code></td>
    </tr>
    <tr>
      <td><strong>macOS (Apple Silicon)</strong></td>
      <td><code>.dmg</code> (<code>.app.tar.gz</code> archive also available)</td>
    </tr>
    <tr>
      <td><strong>Linux (x86_64)</strong></td>
      <td><code>.deb</code>, <code>.AppImage</code>, or <code>.rpm</code></td>
    </tr>
  </tbody>
</table>

Check each download against its SHA-256 digest on the release page before installing.

## Open core and Desktop Pro

<table>
  <thead>
    <tr>
      <th width="320" align="left">Edition</th>
      <th width="220" align="left">License</th>
      <th width="720" align="left">Scope</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><strong>Open Core</strong> (<code>obelus-core</code>, <code>apps/web</code>)</td>
      <td><code>MIT OR Apache-2.0</code></td>
      <td>Zero-upload Web WASM app, PDF/image/DOCX diff, heatmap, Critical Value Radar, HTML A4 report</td>
    </tr>
    <tr>
      <td><strong>Desktop Pro</strong> (<code>obelus-pro</code>, <code>apps/desktop</code>)</td>
      <td>Commercial</td>
      <td>Native Tauri v2 app, scan deskew, local Tesseract OCR alignment, signature/stamp detection, native PDF A4 dossier</td>
    </tr>
  </tbody>
</table>

See [docs/OPEN_CORE.md](./docs/OPEN_CORE.md) for full license boundaries and security rules.

## Requirements

- **Web app:** Any modern browser (no account, no uploads).
- **Desktop Pro:** Windows 10/11 (x64), macOS 12+ (Apple Silicon), or Linux (x86_64). Install `tesseract` locally only for Scan-vs-Digital OCR alignment.
- **Source builds:** Rust stable (`wasm32-unknown-unknown` + `wasm-pack`), Node.js 22+, `pnpm` 12+, and Linux `webkit2gtk-4.1` / `gtk+-3.0` dev headers.

## Guides

- **Open-core boundary:** Licensing map and offline rules ([docs/OPEN_CORE.md](./docs/OPEN_CORE.md)).
- **Architecture:** Frozen domain contracts and roadmap ([docs/PLAN.md](./docs/PLAN.md)).
- **Storyboard:** Locked `Airy Studio` and `Obsidian Desk` frames ([docs/storyboard/STORYBOARD.md](./docs/storyboard/STORYBOARD.md)).
- **Fixtures and changelog:** [fixtures/README.md](./fixtures/README.md), [CHANGELOG.md](./CHANGELOG.md).

<details>
<summary>Building from source and verification</summary>

```bash
pnpm install --ignore-scripts

cargo test --workspace
cargo check -p obelus-core --target wasm32-unknown-unknown
cargo check -p obelus-core --target wasm32-unknown-unknown --features wasm
cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml

pnpm --filter @obelus/ui test
pnpm -r typecheck
pnpm -r build

node scripts/verify-obelus.mjs
```

Run the zero-upload web app in development mode:

```bash
pnpm --filter @obelus/web run dev
```

</details>

## License

Root repository and `apps/web` are licensed under [MIT](./LICENSE). `crates/obelus-core` is dual-licensed under `MIT OR Apache-2.0`. `crates/obelus-pro` and `apps/desktop` are proprietary components documented in [docs/OPEN_CORE.md](./docs/OPEN_CORE.md).
