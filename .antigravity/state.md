# Obelus Session State

- **Active Branch:** `feat/m5-desktop-tauri-integration` (Draft PR pending merge to `main`)
- **Completed Milestones:**
  - `M1` (`1b6374b`, merged PR #1): workspace scaffold, frozen contracts, synthetic fixtures
  - `M2` (`b23c3f9`, merged PR #2): core diff, DOCX OOXML, Critical Value Radar, heatmap PNG, WASM bindings
  - `M3` (`75422dd`, merged PR #3): Pro deskew/normalization, Tesseract OCR runner, Signature & Stamp detector, A4 HTML/PDF dossier
  - `M4` (`d86c96d`, merged PR #4): `packages/ui` Airy Studio + Obsidian Desk shell, `pdfjs-dist` offline worker, `apps/web` zero-upload WASM app
  - `M5` (`d505434`): `apps/desktop` Tauri v2 shell + native IPC (`SelectedPathsState`, offline CSP, least-privilege caps, `04. Twin Leaves` icons), `tauriBridge.ts`, `scripts/verify-obelus.mjs`
- **Next Eligible Milestone:** `M6` (`pending`, `feat/m6-packaging-readme-release`, tier `visual-fast`, `.github/workflows/**`, `README.md`, `CHANGELOG.md`, `docs/OPEN_CORE.md`, `assets/readme/**`)
- **Visual Direction:** Locked Direction A (`Airy Studio + Obsidian Desk`) + `04. Twin Leaves` brand mark (`docs/storyboard/STORYBOARD.md`)
- **Verified Local Toolchains:** `rustc 1.100.1`, `cargo 1.100.1`, `wasm32-unknown-unknown`, `wasm-pack 0.15.2`, `node v26.13.1`, `pnpm 12.29.0`, `tesseract 5.5.5`, `webkit2gtk-4.1`, `/usr/bin/brave`
- **Next Action:** Merge the `M5` Draft PR into `main`, pull `main`, and run `M6` (`track=release`).
