# M5: Tauri v2 Desktop Pro Integration, Native IPC & Full-Story Verification

## Kickoff Header
- **Locked Project Root:** `/home/matt/Documents/Work/Obelus`
- **Model Tier:** `planner-executor`
- **Track:** `integration`
- **Branch:** `feat/m5-desktop-tauri-integration` (from updated `main`)
- **Parallel Safety:** `Integration Gate (requires M3 and M4 merged)`
- **Active Skills:** `sardine-mode`, `sardine-design`, `sardine-verify`, `sardine-review`, `sardine-github`
- **Shell PATH Preflight:** `export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/share/mise/shims:/usr/lib/rustup/bin:$PATH"`

## Read First
- `docs/roadmap/state.json`
- `.antigravity/state.md`
- `AGENTS.md`
- `docs/PLAN.md` (sections: `Architecture`, `Frozen Domain Contracts`, `Open-Core Boundary`)
- `docs/storyboard/STORYBOARD.md`

## Goal & Observable Outcome
Wire the native `Tauri v2` Desktop Pro shell (`apps/desktop`) connecting `packages/ui` directly to `obelus-core` + `obelus-pro` over typed IPC commands (`compare_files_native`, `detect_signatures_and_stamps`, `export_audit_dossier_pdf`, `open_file_dialog`), generate app icons from `assets/brand/obelus-mark.svg` (`04. Twin Leaves`), and add an automated end-to-end verification script (`scripts/verify-obelus.mjs`) proving the zero-network Web WASM funnel, DOCX structural diff, Scan-vs-Digital alignment, Signature & Stamp flag, and valid printable A4 Audit Dossier PDF.

## Files Owned (Scope Boundary)
- Create / Modify: `apps/desktop/**`, `packages/ui/src/bridge/**`, `scripts/verify-obelus.mjs`
- Do NOT touch: `crates/obelus-core/**`, `crates/obelus-pro/**`, `docs/storyboard/**`

## Frozen Contracts to Respect
- Implement `ObelusBridge` for Tauri IPC without changing shared UI view contracts.
- Keep strict Tauri capability permissions (no shell execution capability exposed to the WebView; only explicit Rust commands).

## Vertical-Slice TDD Steps
1. Scaffold `apps/desktop/src-tauri` with minimal least-privilege capabilities, CSP blocking external network requests, and `04. Twin Leaves` desktop icons.
2. Implement typed Tauri commands wrapping `obelus-core` + `obelus-pro` with proper error serialization.
3. Add `packages/ui/src/bridge/tauriBridge.ts` and wire native drag-and-drop file paths cleanly.
4. Build `scripts/verify-obelus.mjs` exercising real built artifacts: Web WASM zero-upload check (`0` external requests), `Side-by-Side`, `Curtain`, `Radar`, `Obsidian DOCX`, and exported A4 Audit Dossier PDF verification.

## Overlooked-Bug & Edge-Case Sweep (Mandatory Before Proof Gate)
- Guard Tauri file-read commands against path traversal/unselected paths and oversized files.
- Verify offline CSP allows local bundled fonts and `pdfjs-dist` worker without opening external hosts.
- Test clean window close and IPC cancellation when switching documents mid-diff.

## Verification Commands (Must Run Fresh After Final Edit)
```bash
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/share/mise/shims:/usr/lib/rustup/bin:$PATH"
cargo test --workspace && pnpm -r typecheck && node scripts/verify-obelus.mjs
```

## Context-Weight Circuit Breaker
- If this session exceeds ~25-30 turns or hits Strike-2 on the same assumption: STOP, leave status `"in_progress"` in `docs/roadmap/state.json`, rewrite `.antigravity/state.md` (`<= 35` lines), commit WIP locally on `feat/m5-desktop-tauri-integration`, and hand off to a fresh chat.

## Exit Gate
1. Overlooked-Bug Sweep completed and all verification commands pass fresh after final edit.
2. Run `sardine-review` security/deslop preflight (zero secrets, zero untracked scratch files, zero em dashes in docs).
3. Mark ONLY `M5` `"done"` in `docs/roadmap/state.json`, check off `M5` in `docs/PLAN.md`, and rewrite `.antigravity/state.md` (`<= 35` lines).
4. Push `feat/m5-desktop-tauri-integration` and open a Draft PR (`gh pr create --draft`) with `## Summary` and exact `## Verification` output.
5. STOP after this single milestone and return a `<= 15`-line summary noting `M6` (`visual-fast`) is next.
