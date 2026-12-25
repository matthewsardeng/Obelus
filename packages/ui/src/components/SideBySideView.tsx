import type { RenderedPage } from '../bridge/types';
import type { CriticalFinding, PageDelta, Rect } from '../contracts';

export interface SideBySideViewProps {
  fileAName: string;
  fileBName: string;
  pageNumber: number;
  pageCount: number;
  pageA: RenderedPage | null;
  pageB: RenderedPage | null;
  pageDelta: PageDelta | null;
  findings: readonly CriticalFinding[];
  activeFindingId: string | null;
  zoomPct: number;
  onSelectFinding: (id: string) => void;
}

function boxStyle(rect: Rect, width: number, height: number) {
  return {
    left: `${(rect.x / Math.max(1, width)) * 100}%`,
    top: `${(rect.y / Math.max(1, height)) * 100}%`,
    width: `${Math.max(0.5, (rect.w / Math.max(1, width)) * 100)}%`,
    height: `${Math.max(0.5, (rect.h / Math.max(1, height)) * 100)}%`,
  };
}

/** Side-by-side aligned sheet comparison with subtle gutter connector ticks. */
export function SideBySideView({
  fileAName,
  fileBName,
  pageNumber,
  pageCount,
  pageA,
  pageB,
  pageDelta,
  findings,
  activeFindingId,
  zoomPct,
  onSelectFinding,
}: SideBySideViewProps) {
  const pageFindings = findings.filter((f) => f.page === pageNumber);
  const wA = pageA?.width ?? 1240;
  const hA = pageA?.height ?? 1754;
  const wB = pageB?.width ?? 1240;
  const hB = pageB?.height ?? 1754;
  const scaleFactor = Math.max(0.5, Math.min(1.5, zoomPct / 100));

  const connectorYs = pageFindings
    .map((f, idx) => {
      const box = f.box_a ?? f.box_b;
      if (box) {
        const refH = f.box_a ? hA : hB;
        return {
          id: f.id,
          pct: Math.max(5, Math.min(95, ((box.y + box.h / 2) / Math.max(1, refH)) * 100)),
          isMark: f.kind === 'signature_stamp',
        };
      }
      return {
        id: f.id,
        pct: Math.max(12, Math.min(88, ((idx + 1) / (pageFindings.length + 1)) * 100)),
        isMark: f.kind === 'signature_stamp',
      };
    });

  return (
    <div
      className="obelus-sbs-grid"
      style={{ maxWidth: `${Math.round(1180 * scaleFactor)}px` }}
      data-testid="side-by-side-view"
    >
      <div className="obelus-sheet-col">
        <div className="obelus-sheet-header">
          <span data-selectable="true">{fileAName}</span>
          <span>
            Page {pageNumber} of {Math.max(1, pageCount)}
          </span>
        </div>
        <div className="obelus-sheet-card">
          {pageA ? (
            <>
              <img
                src={pageA.imageUrl}
                alt={`Original page ${pageNumber} of ${fileAName}`}
                className="obelus-sheet-img"
                width={wA}
                height={hA}
              />
              <div className="obelus-box-overlay">
                {pageFindings.map((f) =>
                  f.box_a ? (
                    <button
                      key={f.id}
                      type="button"
                      className={`obelus-bbox ${f.kind === 'signature_stamp' ? 'obelus-bbox--mark' : 'obelus-bbox--removed'} ${activeFindingId === f.id ? 'obelus-bbox--active' : ''}`}
                      style={boxStyle(f.box_a, wA, hA)}
                      aria-label={`Highlight ${f.before} to ${f.after}`}
                      onClick={() => onSelectFinding(f.id)}
                    />
                  ) : null,
                )}
                {pageFindings.length === 0 &&
                pageDelta &&
                pageDelta.removed_boxes.length <= 24
                  ? pageDelta.removed_boxes.map((rect, idx) => (
                      <div
                        key={`rem-${idx}`}
                        className="obelus-bbox obelus-bbox--removed"
                        style={boxStyle(rect, wA, hA)}
                        aria-hidden="true"
                      />
                    ))
                  : null}
              </div>
            </>
          ) : (
            <div className="obelus-sheet-fallback">
              <h3>{fileAName}</h3>
              <p>Load a PDF or PNG pair to inspect rendered pages side-by-side, or switch to DOCX mode for OOXML comparison.</p>
            </div>
          )}
        </div>
      </div>

      <div className="obelus-gutter" aria-hidden="true">
        <svg viewBox="0 0 44 100" preserveAspectRatio="none">
          {connectorYs.map((item) => {
            const stroke = item.isMark ? '#D97706' : activeFindingId === item.id ? '#0B7A6E' : '#14B8A6';
            return (
              <g key={item.id}>
                <line
                  x1="0"
                  y1={item.pct}
                  x2="44"
                  y2={item.pct}
                  stroke={stroke}
                  strokeWidth={activeFindingId === item.id ? '1.6' : '1'}
                  strokeDasharray={item.isMark ? '2 2' : undefined}
                  vectorEffect="non-scaling-stroke"
                />
                <circle cx="0" cy={item.pct} r="1.4" fill={stroke} />
                <circle cx="44" cy={item.pct} r="1.4" fill={stroke} />
              </g>
            );
          })}
        </svg>
      </div>

      <div className="obelus-sheet-col">
        <div className="obelus-sheet-header">
          <span data-selectable="true">{fileBName}</span>
          <span>
            {pageDelta && pageDelta.deskew_deg !== 0
              ? `Deskew ${pageDelta.deskew_deg.toFixed(1)} deg`
              : `Page ${pageNumber} of ${Math.max(1, pageCount)}`}
          </span>
        </div>
        <div className="obelus-sheet-card obelus-sheet-card--scan">
          {pageB ? (
            <>
              <img
                src={pageB.imageUrl}
                alt={`Returned page ${pageNumber} of ${fileBName}`}
                className="obelus-sheet-img"
                width={wB}
                height={hB}
              />
              <div className="obelus-box-overlay">
                {pageFindings.map((f) =>
                  f.box_b ? (
                    <button
                      key={f.id}
                      type="button"
                      className={`obelus-bbox ${f.kind === 'signature_stamp' ? 'obelus-bbox--mark' : 'obelus-bbox--added'} ${activeFindingId === f.id ? 'obelus-bbox--active' : ''}`}
                      style={boxStyle(f.box_b, wB, hB)}
                      aria-label={`Highlight ${f.before} to ${f.after}`}
                      onClick={() => onSelectFinding(f.id)}
                    />
                  ) : null,
                )}
                {pageFindings.length === 0 &&
                pageDelta &&
                pageDelta.added_boxes.length <= 24 &&
                !(
                  pageDelta.added_boxes.length === 1 &&
                  pageDelta.added_boxes[0].w >= wB * 0.9 &&
                  pageDelta.added_boxes[0].h >= hB * 0.9
                )
                  ? pageDelta.added_boxes.map((rect, idx) => (
                      <div
                        key={`add-${idx}`}
                        className="obelus-bbox obelus-bbox--added"
                        style={boxStyle(rect, wB, hB)}
                        aria-hidden="true"
                      />
                    ))
                  : null}
              </div>
            </>
          ) : (
            <div className="obelus-sheet-fallback">
              <h3>{fileBName}</h3>
              <p>No visual raster layer available for this file pair.</p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
