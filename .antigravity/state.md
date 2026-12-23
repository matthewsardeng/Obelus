# Obelus Session State

- **Active Branch:** `feat/m2-core-diff-and-wasm` (Draft PR pending merge to `main`)
- **Completed Milestones:** `M1` (`1b6374b`, merged PR #1), `M2` (`b23c3f9`: core diff, DOCX OOXML, Critical Value Radar, heatmap PNG, WASM bindings)
- **Next Eligible Milestones (Phase B parallel-safe after `M2` merges):**
  - `M3` (`pending`, `feat/m3-pro-scan-ocr-and-dossier`, tier `planner-executor`, `crates/obelus-pro/**`)
  - `M4` (`pending`, `feat/m4-airy-studio-ui-and-web`, tier `visual-fast`, `packages/ui/**` + `apps/web/**`)
- **Visual Direction:** Locked Direction A (`Airy Studio + Obsidian Desk`) + `04. Twin Leaves` brand mark (`docs/storyboard/STORYBOARD.md`)
- **Verified Local Toolchains:** `rustc 1.100.1`, `cargo 1.100.1`, `wasm32-unknown-unknown`, `wasm-pack 0.15.2`, `node v26.13.1`, `pnpm 12.29.0`, `tesseract 5.5.5`
- **Next Action:** Merge the `M2` Draft PR into `main`, pull `main`, then run `M3` and/or `M4` (use separate `git worktree` checkouts if running concurrently).
