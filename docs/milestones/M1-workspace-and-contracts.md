# M1: Workspace Scaffold, Frozen Contracts & Fixture Corpus

## Kickoff Header
- **Locked Project Root:** `/home/matt/Documents/Work/Obelus`
- **Model Tier:** `planner-executor`
- **Track:** `foundation`
- **Branch:** `feat/m1-workspace-and-contracts` (from updated `main`)
- **Parallel Safety:** `Sequential (Phase A)`
- **Active Skills:** `sardine-mode`, `sardine-verify`, `sardine-review`, `sardine-github`
- **Shell PATH Preflight:** `export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/share/mise/shims:/usr/lib/rustup/bin:$PATH"`

## Read First
- `docs/roadmap/state.json`
- `.antigravity/state.md`
- `AGENTS.md`
- `docs/PLAN.md` (sections: `Architecture`, `Frozen Domain Contracts`, `Open-Core Boundary`)

## Goal & Observable Outcome
Bootstrap the Cargo + pnpm Open-Core workspace, install missing WASM prerequisites (`wasm32-unknown-unknown` target and `wasm-pack` if needed), define the frozen `serde`-serializable domain contract types in `crates/obelus-core/src/contracts.rs`, wire `crates/obelus-pro` to depend on `obelus-core`, and check in deterministic synthetic contract fixtures (digital PDF/DOCX + skewed scanned return PNG) for downstream tests.

## Files Owned (Scope Boundary)
- Create / Modify: `Cargo.toml`, `package.json`, `pnpm-workspace.yaml`, `crates/obelus-core/**`, `crates/obelus-pro/Cargo.toml`, `crates/obelus-pro/src/lib.rs`, `fixtures/**`, `apps/web/package.json`, `packages/ui/package.json`
- Do NOT touch: `docs/storyboard/**`, `assets/brand/**`, `apps/desktop/**`, `.github/workflows/**`

## Frozen Contracts to Respect
- Define exactly: `FileDigest`, `Rect`, `WordBox`, `FindingKind`, `CriticalFinding`, `PageDelta`, `DocxSectionDelta`, `DocxTableCellDelta`, `DocxStructuralDiff`, `DiffReport`, `ProofCrop`, `AuditDossierInput`.
- Include JSON round-trip unit tests verifying `schema_version` and stable field names.

## Vertical-Slice TDD Steps
1. Install `rustup target add wasm32-unknown-unknown` and verify `wasm-pack` availability (note if installing via cargo/binary fails).
2. Scaffold Cargo workspace (`crates/obelus-core`, `crates/obelus-pro`) and pnpm workspace (`packages/ui`, `apps/web`) with minimal `tsconfig` typecheck scripts.
3. Write failing `serde_json` round-trip and SHA-256 contract tests in `crates/obelus-core`.
4. Implement `contracts.rs` and `sha256_hex` helper cleanly; generate deterministic synthetic fixtures (`fixtures/msa_v3_final.docx`, `fixtures/msa_v3_modified.docx`, `fixtures/page_digital.png`, `fixtures/page_scan_skewed.png`, plus metadata README).
5. Refactor cleanly with formal comments only (zero narration slop, zero em dashes).

## Overlooked-Bug & Edge-Case Sweep (Mandatory Before Proof Gate)
- Check `crates/obelus-core` builds cleanly without filesystem or OS-specific dependencies on default features (WASM safe).
- Verify no real personal data or copyrighted documents exist in `fixtures/`.
- Confirm `pnpm -r typecheck` exits 0 without hidden network installs or warnings.

## Verification Commands (Must Run Fresh After Final Edit)
```bash
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/share/mise/shims:/usr/lib/rustup/bin:$PATH"
cargo test --workspace && pnpm -r typecheck
```

## Context-Weight Circuit Breaker
- If this session exceeds ~25-30 turns or hits Strike-2 on the same assumption: STOP, leave status `"in_progress"` in `docs/roadmap/state.json`, rewrite `.antigravity/state.md` (`<= 35` lines), commit WIP locally on `feat/m1-workspace-and-contracts`, and hand off to a fresh chat.

## Exit Gate
1. Overlooked-Bug Sweep completed and all verification commands pass fresh after final edit.
2. Run `sardine-review` security/deslop preflight (zero secrets, zero untracked scratch files, zero em dashes in docs).
3. Mark ONLY `M1` `"done"` in `docs/roadmap/state.json` (with `completed_at`, `commit`, `verification_note`), check off `M1` in `docs/PLAN.md`, and rewrite `.antigravity/state.md` (`<= 35` lines).
4. Push `feat/m1-workspace-and-contracts` and open a Draft PR (`gh pr create --draft`) with `## Summary` and exact `## Verification` output.
5. STOP after this single milestone and return a `<= 15`-line summary of what passed, the Draft PR URL, and which milestone + model tier is next (`M2`, `planner-executor`).
