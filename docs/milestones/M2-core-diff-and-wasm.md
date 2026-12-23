# M2: Core Diff Engine, DOCX OOXML Diff, Critical Value Radar & WASM Bindings

## Kickoff Header
- **Locked Project Root:** `/home/matt/Documents/Work/Obelus`
- **Model Tier:** `planner-executor`
- **Track:** `foundation`
- **Branch:** `feat/m2-core-diff-and-wasm` (from updated `main`)
- **Parallel Safety:** `Sequential (Phase A)`
- **Active Skills:** `sardine-mode`, `sardine-verify`, `sardine-review`, `sardine-github`
- **Shell PATH Preflight:** `export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/share/mise/shims:/usr/lib/rustup/bin:$PATH"`

## Read First
- `docs/roadmap/state.json`
- `.antigravity/state.md`
- `AGENTS.md`
- `docs/PLAN.md` (sections: `Architecture`, `Frozen Domain Contracts`)

## Goal & Observable Outcome
Implement the complete deterministic Open-Core engine inside `crates/obelus-core`: word/line bounding-box diffing, pixel-delta heatmap PNG synthesis, pure-Rust DOCX OOXML structural comparison (`word/document.xml`, tables, headers/footers, tracked changes, author metadata) with zero LibreOffice dependency, Critical Value Radar (`Currency`, `PaymentTerm`, `Date`, `Percentage`, `NegationFlip`), SHA-256 file digests, and `wasm-bindgen` entry points for `apps/web`.

## Files Owned (Scope Boundary)
- Create / Modify: `crates/obelus-core/**`
- Do NOT touch: `crates/obelus-pro/**`, `packages/ui/**`, `apps/web/**`, `apps/desktop/**`

## Frozen Contracts to Respect
- Consume and emit the frozen types from `crates/obelus-core/src/contracts.rs` without breaking serialized JSON shape.
- Export WASM entry points (`compare_word_boxes_json`, `compare_docx_bytes`, `diff_raster_rgba_json`, `digest_bytes_json`) under `#[cfg(feature = "wasm")]`.

## Vertical-Slice TDD Steps
1. Write failing tests for token/box diff alignment and pixel-delta heatmap generation.
2. Write failing tests for pure-Rust DOCX OOXML diffing using `fixtures/msa_v3_final.docx` vs `fixtures/msa_v3_modified.docx` (paragraphs, nested table cells, headers/footers, tracked changes).
3. Write failing tests for Critical Value Radar catching `$14,500.00 -> $12,500.00`, `thirty (30) days -> ninety (90) days`, percentages, dates, and `shall retain -> shall not retain` (including `€`, `£`, `₱`, `may`/`must`, `include`/`exclude`).
4. Implement the modules cleanly and verify `cargo check -p obelus-core --target wasm32-unknown-unknown` (plus `--features wasm` if `wasm-bindgen` is wired).

## Overlooked-Bug & Edge-Case Sweep (Mandatory Before Proof Gate)
- Guard against ZIP-bomb / oversized OOXML entries and malformed XML panics (return typed errors).
- Guard against empty pages, zero-dimension bitmaps, mismatched DPI aspect ratios, and multi-currency unicode symbols (`€`, `£`, `₱`).
- Confirm zero `std::fs` or network calls inside WASM compilation paths.

## Verification Commands (Must Run Fresh After Final Edit)
```bash
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/share/mise/shims:/usr/lib/rustup/bin:$PATH"
cargo test -p obelus-core && cargo check -p obelus-core --target wasm32-unknown-unknown
```

## Context-Weight Circuit Breaker
- If this session exceeds ~25-30 turns or hits Strike-2 on the same assumption: STOP, leave status `"in_progress"` in `docs/roadmap/state.json`, rewrite `.antigravity/state.md` (`<= 35` lines), commit WIP locally on `feat/m2-core-diff-and-wasm`, and hand off to a fresh chat.

## Exit Gate
1. Overlooked-Bug Sweep completed and all verification commands pass fresh after final edit.
2. Run `sardine-review` security/deslop preflight (zero secrets, zero untracked scratch files, zero em dashes in docs).
3. Mark ONLY `M2` `"done"` in `docs/roadmap/state.json`, check off `M2` in `docs/PLAN.md`, and rewrite `.antigravity/state.md` (`<= 35` lines).
4. Push `feat/m2-core-diff-and-wasm` and open a Draft PR (`gh pr create --draft`) with `## Summary` and exact `## Verification` output.
5. STOP after this single milestone and return a `<= 15`-line summary noting Phase B parallel tracks (`M3` `planner-executor` and `M4` `visual-fast`) are unlocked after merge.
