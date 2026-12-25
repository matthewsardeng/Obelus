import { fireEvent, render, screen } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import type { ObelusBridge } from '../bridge/types';
import { ObelusWorkspace, type ComparisonSession } from '../components/ObelusWorkspace';

const MOCK_BRIDGE: ObelusBridge = {
  runtime: 'web-wasm',
  capabilities: {
    scanDeskew: false,
    tesseractOcr: false,
    signatureDetection: false,
    nativePdfDossier: false,
  },
  digestBytes: vi.fn(),
  compareWordBoxes: vi.fn(),
  compareDocx: vi.fn(),
  diffRasterRgba: vi.fn(),
  exportAuditDossier: vi.fn(async () => ({
    filename: 'dossier.html',
    mimeType: 'text/html',
    bytes: new TextEncoder().encode('<html></html>'),
  })),
};

const MOCK_SESSION: ComparisonSession = {
  pagesA: [],
  pagesB: [],
  report: {
    schema_version: 1,
    file_a: {
      name: 'msa_v3_final.docx',
      sha256: 'fde66b7c4c3f749328953ec5dd10a31b27058a5cd1613347f720125a24a75d79',
      byte_len: 2944,
      page_count: 3,
    },
    file_b: {
      name: 'msa_v3_modified.docx',
      sha256: 'cc2b47fef37df0f6735e0cb0ff5ac9dc6280252a82aa8c1cef3c8d44b420b426',
      byte_len: 3067,
      page_count: 3,
    },
    pages: [],
    findings: [
      {
        id: 'f-001',
        kind: 'currency',
        page: 1,
        section: '2. Fees',
        before: '$14,500.00',
        after: '$12,500.00',
        note: 'Currency amount changed',
        box_a: null,
        box_b: null,
      },
      {
        id: 'f-002',
        kind: 'negation_flip',
        page: 1,
        section: '3. IP',
        before: 'shall retain',
        after: 'shall not retain',
        note: 'Obligation changed',
        box_a: null,
        box_b: null,
      },
    ],
    docx: {
      author_a: 'Alex Mercer (Counsel)',
      author_b: 'Jordan Vance (Counterparty)',
      unresolved_tracked_changes: 2,
      header_footer_identical: true,
      sections: [
        {
          heading: '2. Fees and Payment Schedule',
          index: 1,
          before: 'Client pays $14,500.00.',
          after: 'Client pays $12,500.00.',
          table_deltas: [
            {
              table_index: 0,
              row: 1,
              col: 1,
              before: '$14,500.00',
              after: '$12,500.00',
            },
          ],
        },
      ],
    },
  },
};

describe('ObelusWorkspace', () => {
  it('switches modes, filters Radar tabs, toggles theme, and restores focus on Escape', () => {
    render(<ObelusWorkspace bridge={MOCK_BRIDGE} session={MOCK_SESSION} />);

    expect(screen.getByTestId('docx-diff-view')).toBeTruthy();

    const themeBtn = screen.getByRole('button', { name: /switch to dark theme/i });
    fireEvent.click(themeBtn);
    expect(document.documentElement.getAttribute('data-theme')).toBe('dark');

    const radarBtn = screen.getByRole('button', { name: /radar/i });
    fireEvent.click(radarBtn);
    expect(screen.getByTestId('radar-popover')).toBeTruthy();

    fireEvent.click(screen.getByRole('tab', { name: /negations 1/i }));
    expect(screen.getByText('shall not retain')).toBeTruthy();

    fireEvent.keyDown(window, { key: 'Escape' });
    expect(screen.queryByTestId('radar-popover')).toBeNull();
    expect(document.activeElement).toBe(radarBtn);

    const exportBtn = screen.getByRole('button', { name: /^export$/i });
    fireEvent.click(exportBtn);
    expect(screen.getByTestId('dossier-modal')).toBeTruthy();
    expect(
      screen.getByText(/fde66b7c4c3f749328953ec5dd10a31b27058a5cd1613347f720125a24a75d79/),
    ).toBeTruthy();

    fireEvent.keyDown(window, { key: 'Escape' });
    expect(screen.queryByTestId('dossier-modal')).toBeNull();
    expect(document.activeElement).toBe(exportBtn);

    fireEvent.click(screen.getByRole('button', { name: 'Curtain' }));
    expect(screen.getByText(/Curtain overlay requires page images/i)).toBeTruthy();
  });
});
