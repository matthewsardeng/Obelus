import { describe, expect, it } from 'vitest';
import { SCHEMA_VERSION, type AuditDossierInput, type CriticalFinding } from '../contracts';
import { countFindings, diffWords, filterFindings, formatFindingKind, truncateSha } from '../utils/diffText';
import { buildAuditDossierHtml } from '../utils/dossierHtml';

const SAMPLE_FINDINGS: CriticalFinding[] = [
  {
    id: 'f-001',
    kind: 'currency',
    page: 2,
    section: '§4.1',
    before: '$14,500.00',
    after: '$12,500.00',
    note: 'Monthly retainer reduced',
    box_a: null,
    box_b: null,
  },
  {
    id: 'f-002',
    kind: 'payment_term',
    page: 2,
    section: '§4.2',
    before: 'thirty (30) days',
    after: 'ninety (90) days',
    note: 'Settlement window extended',
    box_a: null,
    box_b: null,
  },
  {
    id: 'f-003',
    kind: 'negation_flip',
    page: 2,
    section: '§5.2',
    before: 'shall retain',
    after: 'shall not retain',
    note: 'Obligation reversal',
    box_a: null,
    box_b: null,
  },
  {
    id: 'f-004',
    kind: 'signature_stamp',
    page: 2,
    section: '§8',
    before: 'Blank',
    after: 'Handwritten signature',
    note: 'Added ink mark',
    box_a: null,
    box_b: null,
  },
];

describe('contracts and diffText helpers', () => {
  it('keeps SCHEMA_VERSION locked at 1 and formats finding kinds cleanly', () => {
    expect(SCHEMA_VERSION).toBe(1);
    expect(formatFindingKind('currency')).toBe('Currency');
    expect(formatFindingKind('negation_flip')).toBe('Negation Flip');
    expect(formatFindingKind('signature_stamp')).toBe('Signature & Stamp');
  });

  it('counts and filters findings accurately by Radar underline tab', () => {
    expect(countFindings(SAMPLE_FINDINGS)).toEqual({
      all: 4,
      values: 2,
      negations: 1,
      marks: 1,
    });
    expect(filterFindings(SAMPLE_FINDINGS, 'all')).toHaveLength(4);
    expect(filterFindings(SAMPLE_FINDINGS, 'values').map((f) => f.id)).toEqual(['f-001', 'f-002']);
    expect(filterFindings(SAMPLE_FINDINGS, 'negations').map((f) => f.id)).toEqual(['f-003']);
    expect(filterFindings(SAMPLE_FINDINGS, 'marks').map((f) => f.id)).toEqual(['f-004']);
  });

  it('computes clean merged inline word diffs', () => {
    const tokens = diffWords(
      'Client shall retain exclusive ownership.',
      'Client shall not retain exclusive ownership.',
    );
    expect(tokens).toEqual([
      { type: 'equal', text: 'Client shall' },
      { type: 'added', text: 'not' },
      { type: 'equal', text: 'retain exclusive ownership.' },
    ]);
  });

  it('truncates long SHA-256 digests deterministically', () => {
    expect(truncateSha('fde66b7c4c3f749328953ec5dd10a31b27058a5cd1613347f720125a24a75d79')).toBe(
      'fde66b7c...24a75d79',
    );
  });

  it('escapes untrusted text and omits external URLs in audit dossier HTML', () => {
    const input: AuditDossierInput = {
      dossier_id: 'ID-<script>alert(1)</script>',
      generated_at: '2026-12-25T10:00:00Z',
      proof_crops: [],
      report: {
        schema_version: 1,
        file_a: { name: 'a.pdf', sha256: 'aaa111', byte_len: 10, page_count: 1 },
        file_b: { name: 'b.pdf', sha256: 'bbb222', byte_len: 20, page_count: 1 },
        pages: [],
        findings: [
          {
            ...SAMPLE_FINDINGS[0],
            before: '<img src=x onerror=alert(1)>',
            after: 'Tom & Jerry',
          },
        ],
        docx: null,
      },
    };
    const html = buildAuditDossierHtml(input);
    expect(html).not.toContain('<script>');
    expect(html).not.toContain('<img src=x');
    expect(html).toContain('&lt;script&gt;alert(1)&lt;/script&gt;');
    expect(html).toContain('Tom &amp; Jerry');
    expect(html).toContain('fill-rule="evenodd"');
    expect(html).not.toMatch(/(?:src|href)="https?:/i);
  });
});
