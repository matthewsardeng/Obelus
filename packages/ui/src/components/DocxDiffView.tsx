import { useState } from 'react';
import type { DiffReport } from '../contracts';
import { diffWords } from '../utils/diffText';

export interface DocxDiffViewProps {
  report: DiffReport;
  onLoadDocxSample?: () => void;
}

/** Pure-Rust OOXML structural DOCX comparison view matching Storyboard Frame 04. */
export function DocxDiffView({ report, onLoadDocxSample }: DocxDiffViewProps) {
  const docx = report.docx;
  const [selectedIdx, setSelectedIdx] = useState(-1);

  if (!docx) {
    return (
      <div className="obelus-empty" data-testid="docx-empty-view">
        <h2>No DOCX structure loaded</h2>
        <p>Drop a pair of `.docx` files to inspect OOXML sections, tables, tracked changes, and author metadata offline.</p>
        {onLoadDocxSample ? (
          <div className="obelus-btn-row">
            <button type="button" className="obelus-btn obelus-btn--primary" onClick={onLoadDocxSample}>
              Load sample DOCX pair
            </button>
          </div>
        ) : null}
      </div>
    );
  }

  const totalTableDeltas = docx.sections.reduce((acc, s) => acc + s.table_deltas.length, 0);
  const totalSectionDeltas = docx.sections.length;
  const visibleSections =
    selectedIdx === -1
      ? docx.sections
      : docx.sections[selectedIdx]
        ? [docx.sections[selectedIdx]]
        : docx.sections;

  return (
    <div className="obelus-docx-layout" data-testid="docx-diff-view">
      <aside className="obelus-docx-outline" aria-label="Document outline">
        <div className="obelus-outline-heading">Structure</div>
        <button
          type="button"
          className={`obelus-outline-btn ${selectedIdx === -1 ? 'obelus-outline-btn--active' : ''}`}
          onClick={() => setSelectedIdx(-1)}
        >
          <span>All sections</span>
          <span className="obelus-outline-count obelus-outline-count--nonzero">
            {totalSectionDeltas}
          </span>
        </button>
        {docx.sections.map((section, idx) => {
          const count = section.table_deltas.length + (section.before !== section.after ? 1 : 0);
          return (
            <button
              key={`${section.index}-${section.heading}`}
              type="button"
              className={`obelus-outline-btn ${selectedIdx === idx ? 'obelus-outline-btn--active' : ''}`}
              onClick={() => setSelectedIdx(idx)}
            >
              <span>{section.heading}</span>
              <span
                className={`obelus-outline-count ${count > 0 ? 'obelus-outline-count--nonzero' : ''}`}
              >
                {count}
              </span>
            </button>
          );
        })}

        <div className="obelus-docx-meta">
          <div>
            <div className="obelus-meta-label">Author delta</div>
            <div className="obelus-meta-value" data-selectable="true">
              {docx.author_a ?? 'Unknown'} -&gt; {docx.author_b ?? 'Unknown'}
            </div>
          </div>
          <div>
            <div className="obelus-meta-label">Tracked changes</div>
            <div className="obelus-meta-value" data-selectable="true">
              {docx.unresolved_tracked_changes} unresolved
            </div>
          </div>
          <div>
            <div className="obelus-meta-label">Headers / Footers</div>
            <div className="obelus-meta-value">
              {docx.header_footer_identical ? 'Identical' : 'Modified'}
            </div>
          </div>
        </div>
      </aside>

      <section className="obelus-docx-panel">
        <div className="obelus-docx-header">
          <h2>Structural OOXML Comparison</h2>
          <span data-selectable="true">
            {totalSectionDeltas} section(s), {totalTableDeltas} cell(s) in word/document.xml
          </span>
        </div>

        {visibleSections.length === 0 ? (
          <p style={{ color: 'var(--ink-muted)', fontSize: '13px' }}>
            Both DOCX packages are structurally identical.
          </p>
        ) : (
          visibleSections.map((section) => {
            const tokens = diffWords(section.before, section.after);
            return (
              <div key={`${section.index}-${section.heading}`} className="obelus-docx-section">
                <div className="obelus-docx-sec-title">
                  <h3>{section.heading}</h3>
                  <span>
                    section[{section.index}] ({section.table_deltas.length} table delta(s))
                  </span>
                </div>

                {section.table_deltas.length > 0 ? (
                  <div className="obelus-docx-table-wrap">
                    <table className="obelus-docx-table">
                      <thead>
                        <tr>
                          <th>Table</th>
                          <th>Row / Col</th>
                          <th>Original</th>
                          <th>Modified</th>
                        </tr>
                      </thead>
                      <tbody>
                        {section.table_deltas.map((cell, cIdx) => (
                          <tr key={`${cell.table_index}-${cell.row}-${cell.col}-${cIdx}`}>
                            <td style={{ fontFamily: 'var(--font-mono)' }}>tbl[{cell.table_index}]</td>
                            <td style={{ fontFamily: 'var(--font-mono)' }}>
                              r{cell.row} c{cell.col}
                            </td>
                            <td data-selectable="true">
                              <span className="obelus-tok-del">{cell.before || '(empty)'}</span>
                            </td>
                            <td data-selectable="true">
                              <span className="obelus-tok-add">{cell.after || '(empty)'}</span>
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                ) : null}

                {section.before !== section.after ? (
                  <div className="obelus-docx-prose" data-selectable="true">
                    {tokens.map((tok, tIdx) => {
                      if (tok.type === 'removed') {
                        return (
                          <span key={tIdx}>
                            <span className="obelus-tok-del">{tok.text}</span>{' '}
                          </span>
                        );
                      }
                      if (tok.type === 'added') {
                        return (
                          <span key={tIdx}>
                            <span className="obelus-tok-add">{tok.text}</span>{' '}
                          </span>
                        );
                      }
                      return <span key={tIdx}>{tok.text} </span>;
                    })}
                  </div>
                ) : null}
              </div>
            );
          })
        )}

        <div className="obelus-docx-summary">
          <div>
            <div className="obelus-meta-label">Critical Findings</div>
            <div className="obelus-meta-value" data-selectable="true">
              {report.findings.length} flagged
            </div>
          </div>
          <div>
            <div className="obelus-meta-label">Tracked Changes</div>
            <div className="obelus-meta-value" data-selectable="true">
              {docx.unresolved_tracked_changes} unresolved
            </div>
          </div>
          <div>
            <div className="obelus-meta-label">Header / Footer XML</div>
            <div className="obelus-meta-value">
              {docx.header_footer_identical ? 'Identical' : 'Modified'}
            </div>
          </div>
        </div>
      </section>
    </div>
  );
}
