# M6: Packaging CI, Security/Deslop Audit, Launch README & v1.0.0 Release Prep

## Kickoff Header
- **Locked Project Root:** `/home/matt/Documents/Work/Obelus`
- **Model Tier:** `visual-fast`
- **Track:** `release`
- **Branch:** `feat/m6-packaging-readme-release` (from updated `main`)
- **Parallel Safety:** `Release Gate (requires M5 merged)`
- **Active Skills:** `sardine-mode`, `sardine-readme`, `sardine-prose`, `sardine-review`, `sardine-verify`, `sardine-github`
- **Shell PATH Preflight:** `export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/share/mise/shims:/usr/lib/rustup/bin:$PATH"`

## Read First
- `docs/roadmap/state.json`
- `.antigravity/state.md`
- `AGENTS.md`
- `docs/PLAN.md`
- `docs/storyboard/STORYBOARD.md`

## Goal & Observable Outcome
Prepare **Obelus `v1.0.0`** for launch: cross-platform GitHub Actions CI & installer matrix (`.msi`, `.dmg`, `.deb`/`.AppImage`, plus Web WASM build check), explicit `docs/OPEN_CORE.md` license boundary documentation, crisp layman-first `README.md` with platform-native `#0d1117` banner featuring `04. Twin Leaves`, and `CHANGELOG.md`.

## Files Owned (Scope Boundary)
- Create / Modify: `.github/workflows/**`, `README.md`, `CHANGELOG.md`, `docs/OPEN_CORE.md`, `assets/readme/**`
- Do NOT touch: `crates/**`, `packages/**`, `apps/**` (except version notes if requested separately)

## Frozen Contracts to Respect
- Match exact verified commands and real feature scope (zero vaporware claims, zero fabricated metrics, zero AI slop, zero `U+2014` em dashes).
- Keep the Open-Core boundary clear: `crates/obelus-core` + `apps/web` (`MIT` / `Apache-2.0`) vs `crates/obelus-pro` + `apps/desktop` (Pro license).

## Vertical-Slice TDD Steps
1. Author `.github/workflows/ci.yml` (Rust tests, `wasm32` check, pnpm typecheck/build) and `.github/workflows/release.yml` (manual/tag cross-OS Tauri v2 installer artifacts).
2. Write `docs/OPEN_CORE.md` and `CHANGELOG.md` (`v1.0.0`).
3. Create cool-dark `#0d1117` README banner SVG featuring `04. Twin Leaves` (`assets/readme/banner.svg`) and visually verify it.
4. Write `README.md` following `sardine-readme` and run full `sardine-review` security/deslop/zero-em-dash sweep across the repository.

## Overlooked-Bug & Edge-Case Sweep (Mandatory Before Proof Gate)
- Confirm CI workflow YAML syntax is valid and uses least-privilege `permissions: contents: read`.
- Verify zero hardcoded secrets, tokens, or personal absolute paths inside tracked release files.
- Confirm every relative image/doc link inside `README.md` resolves cleanly.

## Verification Commands (Must Run Fresh After Final Edit)
```bash
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/share/mise/shims:/usr/lib/rustup/bin:$PATH"
cargo test --workspace && pnpm -r build
```

## Context-Weight Circuit Breaker
- If this session exceeds ~25-30 turns or hits Strike-2 on the same assumption: STOP, leave status `"in_progress"` in `docs/roadmap/state.json`, rewrite `.antigravity/state.md` (`<= 35` lines), commit WIP locally on `feat/m6-packaging-readme-release`, and hand off to a fresh chat.

## Exit Gate
1. Overlooked-Bug Sweep completed and all verification commands pass fresh after final edit.
2. Run `sardine-review` security/deslop preflight (zero secrets, zero untracked scratch files, zero em dashes in docs).
3. Mark ONLY `M6` `"done"` in `docs/roadmap/state.json`, check off `M6` in `docs/PLAN.md`, and rewrite `.antigravity/state.md` (`<= 35` lines).
4. Push `feat/m6-packaging-readme-release` and open a Draft PR (`gh pr create --draft`) with `## Summary` and exact `## Verification` output.
5. STOP after this single milestone and return a `<= 15`-line summary noting all 6 milestones are ready for `v1.0.0` tagging.
