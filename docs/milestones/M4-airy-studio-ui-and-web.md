# M4: Airy Studio + Obsidian UI Shell, pdfjs-dist Viewer, Curtain, Radar & Web WASM App

## Kickoff Header
- **Locked Project Root:** `/home/matt/Documents/Work/Obelus`
- **Model Tier:** `visual-fast`
- **Track:** `ui-web`
- **Branch:** `feat/m4-airy-studio-ui-and-web` (from updated `main`)
- **Parallel Safety:** `Parallel-Safe with M3 (git worktree)`
- **Active Skills:** `sardine-mode`, `sardine-design`, `sardine-verify`, `sardine-review`, `sardine-github`
- **Shell PATH Preflight:** `export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/share/mise/shims:/usr/lib/rustup/bin:$PATH"`

## Read First
- `docs/roadmap/state.json`
- `.antigravity/state.md`
- `AGENTS.md`
- `docs/PLAN.md` (sections: `Architecture`, `Frozen Domain Contracts`)
- `docs/storyboard/STORYBOARD.md` (inspect ALL 4 approved PNG frames before coding)

## Goal & Observable Outcome
Implement the shared React + TypeScript UI package (`packages/ui`) and the zero-upload Web WASM app (`apps/web`) matching Direction A (**Airy Studio** light + **Obsidian Desk** dark) and the **`04. Twin Leaves`** brand mark (`assets/brand/obelus-mark.svg`). Deliver Side-by-Side (with gutter connector ticks), Curtain (pixel-registered drag divider), Heatmap, DOCX OOXML structural diff view, Critical Value Radar popover (`All`, `Values`, `Negations`, `Marks`), Export Audit Dossier preview dialog, and an `ObelusBridge` abstraction with the Web WASM adapter.

## Files Owned (Scope Boundary)
- Create / Modify: `packages/ui/**`, `apps/web/**`
- Do NOT touch: `crates/obelus-core/**`, `crates/obelus-pro/**`, `apps/desktop/**`, `docs/storyboard/**`

## Frozen Contracts to Respect
- Implement TypeScript types mirroring `crates/obelus-core/src/contracts.rs` exactly.
- Define clean `ObelusBridge` interface so `M5` plugs in the Tauri v2 IPC adapter without rewriting views.
- Match all 4 approved storyboard frames: `48px` top bar (`Radar`, aligned `Export`, theme toggle), full-bleed stage, floating bottom dock (`Side-by-Side`, `Curtain`, `Heatmap`, `DOCX`, `< i / N >`, zoom), scaled pages beside open Radar popover, offline bundled `@fontsource` fonts, zero filler telemetry slogans.

## Vertical-Slice TDD Steps
1. Add CSS custom property tokens (`airy-studio` + `obsidian-desk`), offline bundled fonts, and `ObelusMark` (`04. Twin Leaves`).
2. Build `ObelusBridge` + Web WASM adapter wiring `pdfjs-dist` worker rendering offline (local worker asset, zero CDN).
3. Implement `SideBySideView`, `CurtainView`, `HeatmapView`, `DocxDiffView`, `RadarPopover`, and `DossierPreviewModal` with full keyboard operation (`ArrowLeft`/`ArrowRight`, `Escape` focus return, `Tab`).
4. Wire `apps/web` drop-zone/sample loader using zero-upload client-side execution.
5. Run typecheck, build, and capture real `1280x800` / `360px` visual proofs in light and dark modes (zero overflow, WCAG contrast verified).

## Overlooked-Bug & Edge-Case Sweep (Mandatory Before Proof Gate)
- Verify `0` outbound network requests during `apps/web` document diffing (zero CDN fonts, zero remote PDF workers).
- Guard large PDFs against blocking the UI thread; clean up `pdfjs-dist` document/canvas handles on file switch.
- Ensure `user-select: none` on UI chrome while preserving selectable text on diffs, hashes, and contract copy.
- Ensure top-bar `Radar`, `Export`, and theme toggle sit on the exact same optical centerline in both light and dark modes.

## Verification Commands (Must Run Fresh After Final Edit)
```bash
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/share/mise/shims:/usr/lib/rustup/bin:$PATH"
pnpm --filter @obelus/ui --filter @obelus/web run typecheck && pnpm --filter @obelus/web run build
```

## Context-Weight Circuit Breaker
- If this session exceeds ~25-30 turns or hits Strike-2 on the same assumption: STOP, leave status `"in_progress"` in `docs/roadmap/state.json`, rewrite `.antigravity/state.md` (`<= 35` lines), commit WIP locally on `feat/m4-airy-studio-ui-and-web`, and hand off to a fresh chat.

## Exit Gate
1. Overlooked-Bug Sweep completed and all verification commands pass fresh after final edit.
2. Run `sardine-review` security/deslop preflight (zero secrets, zero untracked scratch files, zero em dashes in docs).
3. Mark ONLY `M4` `"done"` in `docs/roadmap/state.json`, check off `M4` in `docs/PLAN.md`, and rewrite `.antigravity/state.md` (`<= 35` lines).
4. Push `feat/m4-airy-studio-ui-and-web` and open a Draft PR (`gh pr create --draft`) with `## Summary` and exact `## Verification` output.
5. STOP after this single milestone and return a `<= 15`-line summary noting whether `M3` is also done to unlock `M5` (`planner-executor`).
