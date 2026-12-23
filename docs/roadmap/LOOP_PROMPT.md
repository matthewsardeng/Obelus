# Obelus Universal Loop Prompt

Paste the exact prompt block below into a **fresh chat** on the milestone's recommended model tier. Repeat unmodified until every milestone in `docs/roadmap/state.json` reaches `"done"`.

## Copy-Paste Universal Loop Prompt (Zero-Edit Repeat)

```text
Read `AGENTS.md`, `docs/roadmap/state.json`, and `.antigravity/state.md`. Follow `sardine-mode` (plus any phase skill listed in the selected milestone card).
Active Project: `/home/matt/Documents/Work/Obelus` (prepend `$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/share/mise/shims:/usr/lib/rustup/bin` to PATH when running shell commands).

Execute STRICTLY ONE milestone in this session:
1. Inspect `docs/roadmap/state.json` and select the FIRST milestone whose `status` is `"in_progress"` or `"pending"` AND whose `depends_on` milestones are all `"done"` (if a track filter like `track=<name>` is appended to this message, filter to that track). If every milestone is `"done"`, report DONE and stop. If the next milestone is blocked on an unmerged dependency PR, report the blocker and stop.
2. Read the selected milestone's card (`card` path in `state.json`), any frozen contract files it lists, and the approved storyboard (`storyboard` path in `state.json`, when present for UI milestones). Ensure you are on the card's dedicated feature branch (never push directly to `main`; use a separate git worktree if running alongside a parallel track).
3. Strictly respect the milestone's `files_owned` boundary. Do NOT modify files owned by another track or out-of-scope module.
4. Implement the milestone cleanly using vertical-slice TDD (`sardine-mode`). Permit only formal open-source comments (zero narration slop, zero dead code, zero `U+2014` em dashes in docs/prose).
5. Respect the Context-Weight Circuit Breaker: if the session exceeds ~25-30 turns or hits Strike-2 on the same assumption, STOP, keep `"status": "in_progress"`, update `.antigravity/state.md` (`<= 35` lines), commit WIP locally, and hand off to a fresh chat.
6. Before finishing, run an explicit Overlooked-Bug & Edge-Case Sweep (async races, resource/worker leaks, offline/timeout/permission errors, cross-OS path edge cases, security/auth gaps, performance regressions), then run the card's exact Proof Gate fresh after the final edit plus `sardine-review` deslop/security preflight.
7. Update ONLY this milestone in `docs/roadmap/state.json` (`status: "done"`, `completed_at`, `commit`, `verification_note`), check it off in `docs/PLAN.md`, and rewrite `.antigravity/state.md` (`<= 35` lines).
8. Commit atomically on the feature branch (Conventional Commit, zero AI trailers), push the branch, and open a Draft PR (`gh pr create --draft`) with `## Summary` and exact `## Verification` output.
9. STOP strictly after this single milestone and return a <= 15-line summary: what passed, Draft PR URL, and the next eligible milestone (plus its recommended model tier).
```

## Two-Step Workspace Handoff Note
- Open `/home/matt/Documents/Work/Obelus` as its own separated project in your sidebar for clean context hygiene.
- Start a fresh chat on `M1`'s tier (`planner-executor`) and paste the prompt above unmodified.
- During Phase B, you may run `M3` (`track=pro-engine`) and `M4` (`track=ui-web`) concurrently in separate git worktrees (`git worktree add ../Obelus-wt-ui -b feat/m4-airy-studio-ui-and-web`).
