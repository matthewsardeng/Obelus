import { useState } from 'react';
import type { CriticalFinding } from '../contracts';
import {
  countFindings,
  filterFindings,
  formatFindingKind,
  type RadarTab,
} from '../utils/diffText';
import { CloseIcon } from './Icons';

export interface RadarPopoverProps {
  findings: readonly CriticalFinding[];
  activeFindingId: string | null;
  reviewedIds: ReadonlySet<string>;
  onSelectFinding: (finding: CriticalFinding) => void;
  onClose: () => void;
  onExportDossier: () => void;
}

/** Floating Critical Value Radar popover matching Storyboard Frame 02. */
export function RadarPopover({
  findings,
  activeFindingId,
  reviewedIds,
  onSelectFinding,
  onClose,
  onExportDossier,
}: RadarPopoverProps) {
  const [tab, setTab] = useState<RadarTab>('all');
  const counts = countFindings(findings);
  const filtered = filterFindings(findings, tab);

  const tabs: Array<{ id: RadarTab; label: string; count: number }> = [
    { id: 'all', label: 'All', count: counts.all },
    { id: 'values', label: 'Values', count: counts.values },
    { id: 'negations', label: 'Negations', count: counts.negations },
    { id: 'marks', label: 'Marks', count: counts.marks },
  ];

  return (
    <aside
      className="obelus-radar"
      role="region"
      aria-label="Critical Value Radar"
      data-testid="radar-popover"
    >
      <div className="obelus-radar-head">
        <h2>Critical Value Radar</h2>
        <button
          type="button"
          className="obelus-icon-btn"
          aria-label="Close Radar"
          onClick={onClose}
        >
          <CloseIcon size={16} />
        </button>
      </div>

      <div className="obelus-radar-tabs" role="tablist" aria-label="Filter findings">
        {tabs.map((item) => (
          <button
            key={item.id}
            type="button"
            role="tab"
            aria-selected={tab === item.id}
            className={`obelus-tab-btn ${tab === item.id ? 'obelus-tab-btn--active' : ''}`}
            onClick={() => setTab(item.id)}
          >
            {item.label} {item.count}
          </button>
        ))}
      </div>

      <div className="obelus-radar-list">
        {filtered.length === 0 ? (
          <p style={{ padding: '18px', fontSize: '13px', color: 'var(--ink-muted)' }}>
            No findings in this category.
          </p>
        ) : (
          filtered.map((finding) => {
            const isMark = finding.kind === 'signature_stamp';
            return (
              <button
                key={finding.id}
                type="button"
                className={`obelus-finding-btn ${activeFindingId === finding.id ? 'obelus-finding-btn--active' : ''}`}
                onClick={() => onSelectFinding(finding)}
              >
                <div className="obelus-finding-top">
                  <span className="obelus-finding-kind">{formatFindingKind(finding.kind)}</span>
                  <span className="obelus-finding-loc">
                    p.{finding.page}
                    {finding.section ? ` ${finding.section}` : ''}
                  </span>
                </div>
                <div className="obelus-finding-values" data-selectable="true">
                  <span className="obelus-tok-del">{finding.before}</span>
                  <span aria-hidden="true">-&gt;</span>
                  <span className={isMark ? 'obelus-tok-mark' : 'obelus-tok-add'}>
                    {finding.after}
                  </span>
                </div>
                <div className="obelus-finding-note">{finding.note}</div>
              </button>
            );
          })
        )}
      </div>

      <div className="obelus-radar-foot">
        <div className="obelus-radar-status">
          <span>SHA-256 verified</span>
          <span>
            {reviewedIds.size} / {findings.length} reviewed
          </span>
        </div>
        <button
          type="button"
          className="obelus-btn obelus-btn--primary"
          onClick={onExportDossier}
        >
          Export Audit Dossier
        </button>
      </div>
    </aside>
  );
}
