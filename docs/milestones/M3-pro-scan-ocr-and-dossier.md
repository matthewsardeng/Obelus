# M3: Pro Scan-vs-Digital Deskew, Tesseract OCR Alignment, Signature Detector & A4 Dossier PDF

## Kickoff Header
- **Locked Project Root:** `/home/matt/Documents/Work/Obelus`
- **Model Tier:** `planner-executor`
- **Track:** `pro-engine`
- **Branch:** `feat/m3-pro-scan-ocr-and-dossier` (from updated `main`)
- **Parallel Safety:** `Parallel-Safe with M4 (git worktree)`
- **Active Skills:** `sardine-mode`, `sardine-design`, `sardine-verify`, `sardine-review`, `sardine-github`
- **Shell PATH Preflight:** `export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/share/mise/shims:/usr/lib/rustup/bin:$PATH"`

## Read First
- `docs/roadmap/state.json`
- `.antigravity/state.md`
- `AGENTS.md`
- `docs/PLAN.md` (sections: `Frozen Domain Contracts`, `Open-Core Boundary`)
- `docs/storyboard/STORYBOARD.md` (inspect Frame 03 A4 Dossier layout)

## Goal & Observable Outcome
Build the native commercial Pro pipeline inside `crates/obelus-pro`: skew-angle estimation and perspective deskew, shadow/illumination normalization, local `tesseract` TSV OCR word-box extraction (with graceful error when binary is absent), **Signature & Stamp Presence** detection (`FindingKind::SignatureStamp`) for added/removed handwritten ink or circular wet stamps on scanned returns, and a printable **Tamper-Evident A4 Audit Dossier** HTML/PDF exporter embedding `04. Twin Leaves` monochrome SVG, critical delta table, cropped proof regions, and SHA-256 input digests.

## Files Owned (Scope Boundary)
- Create / Modify: `crates/obelus-pro/**`
- Do NOT touch: `crates/obelus-core/**`, `packages/ui/**`, `apps/web/**`, `apps/desktop/**`

## Frozen Contracts to Respect
- Reuse `obelus_core::contracts::{WordBox, CriticalFinding, FindingKind, DiffReport, AuditDossierInput, ProofCrop}` without altering their definitions.

## Vertical-Slice TDD Steps
1. Write failing deskew and shadow-normalization tests using `fixtures/page_digital.png` vs `fixtures/page_scan_skewed.png` verifying detected angle and aligned bounds.
2. Write failing Tesseract TSV parser tests (unit test TSV fixture + integration test against local `tesseract 5.5.5` when present).
3. Write failing Signature & Stamp detector tests distinguishing handwritten ink strokes and colored circular stamps from plain horizontal signature lines and printed body text.
4. Write failing A4 Audit Dossier generator tests verifying valid HTML/A4 CSS output, SHA-256 digests, escaped untrusted document text (XSS-safe), and monochrome `04. Twin Leaves` stamp.
5. Implement cleanly with formal comments only.

## Overlooked-Bug & Edge-Case Sweep (Mandatory Before Proof Gate)
- Escape all document text injected into A4 dossier HTML/PDF to prevent XSS/script injection.
- Handle missing `tesseract` binary gracefully with a clear actionable error (never panic).
- Enforce subprocess timeout and temp-file cleanup (`tempfile` RAII) so OCR runs never leak files or hang.
- Verify Signature & Stamp heuristic ignores blank rule lines and form checkboxes.

## Verification Commands (Must Run Fresh After Final Edit)
```bash
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/share/mise/shims:/usr/lib/rustup/bin:$PATH"
cargo test -p obelus-pro
```

## Context-Weight Circuit Breaker
- If this session exceeds ~25-30 turns or hits Strike-2 on the same assumption: STOP, leave status `"in_progress"` in `docs/roadmap/state.json`, rewrite `.antigravity/state.md` (`<= 35` lines), commit WIP locally on `feat/m3-pro-scan-ocr-and-dossier`, and hand off to a fresh chat.

## Exit Gate
1. Overlooked-Bug Sweep completed and all verification commands pass fresh after final edit.
2. Run `sardine-review` security/deslop preflight (zero secrets, zero untracked scratch files, zero em dashes in docs).
3. Mark ONLY `M3` `"done"` in `docs/roadmap/state.json`, check off `M3` in `docs/PLAN.md`, and rewrite `.antigravity/state.md` (`<= 35` lines).
4. Push `feat/m3-pro-scan-ocr-and-dossier` and open a Draft PR (`gh pr create --draft`) with `## Summary` and exact `## Verification` output.
5. STOP after this single milestone and return a `<= 15`-line summary noting whether `M4` is also done to unlock `M5` (`planner-executor`).
