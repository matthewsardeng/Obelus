# Obelus Approved Visual Storyboard (`v1.0`)

Locked visual specification for **Obelus**: **Direction A (`Airy Studio` light + `Obsidian Desk` dark)** paired with brand mark **`04. Twin Leaves`** ([`assets/brand/obelus-mark.svg`](../../assets/brand/obelus-mark.svg)). All 4 frames are rendered at `2560x1600` (`1280x800` @ `2x` DPR).

---

## 01. Primary Hero Stage: Side-by-Side Digital vs Scanned Return

Full-bleed `#F9FAFC` stage keeping ~90% of the viewport on the two A4 sheets (`MSA_v3_Final.pdf` vs deskewed `MSA_v3_Signed_Scan.pdf`). Subtle gutter alignment hairlines connect each caught delta (`$14,500.00 -> $12,500.00`, `thirty (30) days -> ninety (90) days`, `shall retain -> shall not retain`, and added handwritten signature + wet-ink stamp).

![Obelus Frame 01: Side-by-Side Stage](./01-side-by-side-stage.png)

## 02. Primary Interaction: Critical Value Radar Popover

Clicking **Radar** opens a floating `360px` popover over the right edge while both pages remain cleanly scaled and unclipped beside it. Underline filter tabs (`All 4`, `Values 2`, `Negations 1`, `Marks 1`) organize deterministic currency, payment-term, negation-flip, and Signature & Stamp detections.

![Obelus Frame 02: Critical Value Radar Popover](./02-critical-radar-popover.png)

## 03. Curtain Mode + A4 Verification Dossier Export

**Curtain** mode overlays the deskewed scan onto the digital PDF with a draggable `#0B7A6E` split line (`49%` default). The floating **Export Audit Dossier** dialog previews the formal printable A4 verification report with critical deltas, cropped visual proof, SHA-256 digests, and monochrome `04. Twin Leaves` print stamp.

![Obelus Frame 03: Curtain Mode and Audit Dossier](./03-curtain-and-audit-dossier.png)

## 04. Obsidian Dark Mode: Pure-Rust DOCX Structural Diff

Companion matte `#0E0E10` dark desk featuring the direct OOXML comparison (`word/document.xml`), borderless section outline, changed fee-schedule table cells, inline liability cap deltas, and aligned top-bar actions (`Radar 4`, `Export`, theme toggle).

![Obelus Frame 04: Obsidian Dark DOCX Diff](./04-obsidian-dark-docx.png)

---

## Locked Tokens & Brand Mark

| Token | Airy Studio (Light) | Obsidian Desk (Dark) | Usage |
| :--- | :--- | :--- | :--- |
| `--canvas` | `#F9FAFC` | `#0E0E10` | Full-bleed document stage |
| `--panel` | `#FFFFFF` | `#161619` | Top bar, floating dock, popovers |
| `--ink` | `#0F172A` | `#F4F4F6` | Primary UI text & headlines |
| `--ink-muted` | `#475569` | `#A1A1AA` | Secondary labels & metadata |
| `--hairline` | `#E2E8F0` | `#27272A` | Single-perimeter `1px` rules |
| `--accent` | `#0B7A6E` | `#14B8A6` | `04. Twin Leaves` mark, active mode toggle, primary CTA |
| Removal / Insertion | `#991B1B` on `#FEE2E2` / `#166534` on `#DCFCE7` | `#FCA5A5` / `#86EFAC` (22% tint) | Strictly inside document deltas & Radar |
| Signature / Stamp | `#92400E` on `#FEF3C7` (`#D97706` dashed) | Same warm amber highlight | Handwritten signature & wet-ink stamp boxes |

- **Brand Mark (`04. Twin Leaves`):** Pure single-path `fill-rule="evenodd"` SVG (`viewBox="0 0 32 32"`) using `currentColor` for `#0B7A6E` light bar, `#14B8A6` dark bar, and `#0F172A` monochrome print header.
- **Anti-Slop Contract:** Zero filler privacy/telemetry banners in UI chrome, zero rounded pill/badge walls, zero one-sided `3px` accent bars on cards, single elevation declaration per surface, offline bundled fonts (`Plus Jakarta Sans` or `Figtree` + `JetBrains Mono` with `tabular-nums`, and serif strictly inside rendered legal sheets).
