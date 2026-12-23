# Obelus Synthetic Fixture Corpus

Deterministic, synthetic contract fixtures used by unit, integration, and end-to-end verification tests across `obelus-core`, `obelus-pro`, `apps/web`, and `apps/desktop`.

## Zero PII & Copyright Attestation

All entities (`Northwind Advisory LLC`, `Meridian Logistics Corp`), authors (`Alex Mercer (Counsel)`, `Jordan Vance (Counterparty)`), terms, and signatures in this directory are entirely fictional and synthetically generated. No real personal data, client documents, or copyrighted third-party text appear in any fixture.

## Inventory & SHA-256 Digests

| File | Size (bytes) | Format | SHA-256 | Description |
| :--- | ---: | :--- | :--- | :--- |
| `msa_v3_final.docx` | 2944 | OOXML DOCX | `fde66b7c4c3f749328953ec5dd10a31b27058a5cd1613347f720125a24a75d79` | Baseline agreement authored by `Alex Mercer (Counsel)`. |
| `msa_v3_modified.docx` | 3067 | OOXML DOCX | `cc2b47fef37df0f6735e0cb0ff5ac9dc6280252a82aa8c1cef3c8d44b420b426` | Modified agreement authored by `Jordan Vance (Counterparty)` with unresolved tracked changes. |
| `page_digital.png` | 203924 | PNG 1240x1754 | `37a23793b3b36f7cd95658db41f616e2d04eb23ec3fa819d0f01b1df7c0f0e70` | Clean digital baseline sheet matching `msa_v3_final.docx`, including blank checkbox and unsigned horizontal lines. |
| `page_scan_skewed.png` | 613229 | PNG 1240x1754 | `1954f6d385356051d042904939fa228ac86c28f58816498c84eb1e9b539e8443` | Synthetic scanned return rotated `+2.4` degrees with paper tint, radial shadow vignette, blue handwritten signature ink, date, and crimson circular `APPROVED` wet-ink stamp. |

## Intentional Deltas (`final` -> `modified` / `digital` -> `scan_skewed`)

| Category | Location | Before | After |
| :--- | :--- | :--- | :--- |
| `date` | Section 1 paragraph | `March 15, 2026` | `June 30, 2026` |
| `currency` | Section 2 paragraph & table row 1 | `$14,500.00` | `$12,500.00` |
| `payment_term` | Section 2 paragraph & table row 3 | `thirty (30) days` | `ninety (90) days` |
| `percentage` | Section 2 paragraph & table row 2 | `3.5%` | `7.5%` |
| `negation_flip` | Section 3 paragraph (tracked `<w:del>`/`<w:ins>` in DOCX) | `Client shall retain` | `Client shall not retain` |
| `signature_stamp` | Section 4 (PNG pair only) | Blank horizontal signature line | Blue handwritten signature, `June 30, 2026`, and crimson circular `APPROVED` wet-ink stamp |

Both DOCX packages share identical `word/header1.xml` and `word/footer1.xml` members so structural diff checks can assert `header_footer_identical == true`. All ZIP entries carry fixed timestamps (`2026-01-01 00:00:00`).
