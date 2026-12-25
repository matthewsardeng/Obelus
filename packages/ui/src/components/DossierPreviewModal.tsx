import { useEffect, useRef } from 'react';
import type { AuditDossierInput } from '../contracts';
import { countFindings, formatFindingKind } from '../utils/diffText';
import { CloseIcon, DownloadIcon } from './Icons';
import { ObelusMark } from './ObelusMark';

export interface DossierPreviewModalProps {
  input: AuditDossierInput;
  exporting: boolean;
  onDownload: () => void;
  onClose: () => void;
}

/** Accessible A4 Audit Dossier preview and export dialog matching Storyboard Frame 03. */
export function DossierPreviewModal({
  input,
  exporting,
  onDownload,
  onClose,
}: DossierPreviewModalProps) {
  const closeBtnRef = useRef<HTMLButtonElement | null>(null);
  const { report } = input;
  const counts = countFindings(report.findings);
  const pagesCompared = Math.max(
    report.pages.length,
    report.file_a.page_count,
    report.file_b.page_count,
    1,
  );
  const dateShort = input.generated_at.split('T')[0] ?? input.generated_at;

  useEffect(() => {
    closeBtnRef.current?.focus();
  }, []);

  return (
    <div
      className="obelus-modal-backdrop"
      role="presentation"
      onClick={(e) => {
        if (e.target === e.currentTarget) {
          onClose();
        }
      }}
    >
      <div
        className="obelus-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="obelus-dossier-title"
        data-testid="dossier-modal"
        style={{ background: 'var(--panel)' }}
      >
        <div className="obelus-modal-head">
          <h2 id="obelus-dossier-title">Export Audit Dossier</h2>
          <button
            ref={closeBtnRef}
            type="button"
            className="obelus-icon-btn"
            aria-label="Close Export dialog"
            onClick={onClose}
          >
            <CloseIcon size={16} />
          </button>
        </div>

        <div className="obelus-modal-body">
          <div className="obelus-a4-preview">
            <div className="obelus-a4-head">
              <div className="obelus-a4-brand">
                <ObelusMark size={18} />
                <span>Obelus Verification Dossier</span>
              </div>
              <dl className="obelus-a4-meta">
                <dt>Document</dt>
                <dd data-selectable="true">{input.dossier_id}</dd>
                <dt>Date</dt>
                <dd>{dateShort}</dd>
                <dt>Pages</dt>
                <dd>{pagesCompared} compared</dd>
              </dl>
            </div>

            <div>
              <h3 className="obelus-a4-title">Document Delta &amp; Integrity Report</h3>
              <p style={{ margin: '4px 0 0', color: '#475569', fontSize: '11px' }}>
                Deterministic comparison of baseline document against returned copy.
              </p>
            </div>

            <div className="obelus-a4-stats">
              <div>
                <strong>{counts.all}</strong>
                <span>Critical</span>
              </div>
              <div>
                <strong>{counts.values}</strong>
                <span>Values</span>
              </div>
              <div>
                <strong>{counts.negations}</strong>
                <span>Negations</span>
              </div>
              <div>
                <strong>{counts.marks}</strong>
                <span>Marks</span>
              </div>
            </div>

            <div>
              <div className="obelus-a4-sec-title">
                <em>[1]</em> Critical Value Deltas
              </div>
              <table className="obelus-a4-table">
                <thead>
                  <tr>
                    <th>Loc</th>
                    <th>Category</th>
                    <th>Original</th>
                    <th>Returned</th>
                  </tr>
                </thead>
                <tbody>
                  {report.findings.length === 0 ? (
                    <tr>
                      <td colSpan={4} style={{ color: '#475569' }}>
                        No critical deltas detected.
                      </td>
                    </tr>
                  ) : (
                    report.findings.slice(0, 8).map((f) => (
                      <tr key={f.id}>
                        <td style={{ fontFamily: 'var(--font-mono)' }}>p.{f.page}</td>
                        <td>{formatFindingKind(f.kind)}</td>
                        <td data-selectable="true" style={{ color: '#991B1B', fontFamily: 'var(--font-mono)' }}>
                          {f.before}
                        </td>
                        <td data-selectable="true" style={{ color: '#166534', fontFamily: 'var(--font-mono)' }}>
                          {f.after}
                        </td>
                      </tr>
                    ))
                  )}
                </tbody>
              </table>
            </div>

            <div>
              <div className="obelus-a4-sec-title">
                <em>[2]</em> Source File Digests (SHA-256)
              </div>
              <div className="obelus-a4-digest" data-selectable="true">
                <div>
                  A {report.file_a.name} {report.file_a.sha256}
                </div>
                <div>
                  B {report.file_b.name} {report.file_b.sha256}
                </div>
              </div>
            </div>
          </div>
        </div>

        <div className="obelus-modal-foot">
          <button type="button" className="obelus-btn" onClick={onClose}>
            Cancel
          </button>
          <button
            type="button"
            className="obelus-btn obelus-btn--primary"
            disabled={exporting}
            onClick={onDownload}
          >
            <DownloadIcon size={14} />
            {exporting ? 'Exporting...' : 'Download A4 Report'}
          </button>
        </div>
      </div>
    </div>
  );
}
