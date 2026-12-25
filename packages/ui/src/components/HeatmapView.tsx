import { useEffect, useState } from 'react';
import type { RenderedPage } from '../bridge/types';
import type { PageDelta } from '../contracts';

export interface HeatmapViewProps {
  pageA: RenderedPage | null;
  pageDelta: PageDelta | null;
  zoomPct: number;
}

/** Pixel-delta heatmap overlay compositing the PNG emitted by `obelus-core`. */
export function HeatmapView({ pageA, pageDelta, zoomPct }: HeatmapViewProps) {
  const [heatmapUrl, setHeatmapUrl] = useState<string | null>(null);
  const [showBoxes, setShowBoxes] = useState(true);

  useEffect(() => {
    const bytes = pageDelta?.heatmap_png;
    if (!bytes || bytes.length === 0) {
      setHeatmapUrl(null);
      return;
    }
    const blob = new Blob([new Uint8Array(bytes)], { type: 'image/png' });
    const url = URL.createObjectURL(blob);
    setHeatmapUrl(url);
    return () => {
      URL.revokeObjectURL(url);
    };
  }, [pageDelta?.heatmap_png]);

  if (!pageA && !heatmapUrl) {
    return (
      <div className="obelus-empty">
        <h2>Heatmap requires a rasterized page pair</h2>
        <p>Load a PDF or PNG pair to compute pixel-level removal and insertion masks.</p>
      </div>
    );
  }

  const w = pageA?.width ?? 1240;
  const h = pageA?.height ?? 1754;
  const scaleFactor = Math.max(0.5, Math.min(1.5, zoomPct / 100));

  return (
    <div
      className="obelus-heatmap-wrap"
      style={{ maxWidth: `${Math.round(680 * scaleFactor)}px` }}
      data-testid="heatmap-view"
    >
      <div className="obelus-heatmap-bar">
        <div className="obelus-legend">
          <span className="obelus-legend-item">
            <span className="obelus-swatch obelus-swatch--del" aria-hidden="true" />
            Removed ink ({pageDelta?.removed_boxes.length ?? 0})
          </span>
          <span className="obelus-legend-item">
            <span className="obelus-swatch obelus-swatch--add" aria-hidden="true" />
            Added ink ({pageDelta?.added_boxes.length ?? 0})
          </span>
        </div>
        <button
          type="button"
          className="obelus-btn"
          onClick={() => setShowBoxes((v) => !v)}
          aria-pressed={showBoxes}
        >
          {showBoxes ? 'Hide region boxes' : 'Show region boxes'}
        </button>
      </div>

      <div className="obelus-heatmap-stage">
        {pageA ? (
          <img
            src={pageA.imageUrl}
            alt="Baseline document sheet beneath heatmap"
            className="obelus-heatmap-base"
            width={w}
            height={h}
          />
        ) : null}
        {heatmapUrl ? (
          <img
            src={heatmapUrl}
            alt="Pixel delta heatmap overlay"
            className="obelus-heatmap-layer"
            width={w}
            height={h}
          />
        ) : null}
        {showBoxes && pageDelta ? (
          <div className="obelus-box-overlay" aria-hidden="true">
            {pageDelta.removed_boxes.slice(0, 60).map((rect, idx) => (
              <div
                key={`hm-r-${idx}`}
                className="obelus-bbox obelus-bbox--removed"
                style={{
                  left: `${(rect.x / Math.max(1, w)) * 100}%`,
                  top: `${(rect.y / Math.max(1, h)) * 100}%`,
                  width: `${Math.max(0.5, (rect.w / Math.max(1, w)) * 100)}%`,
                  height: `${Math.max(0.5, (rect.h / Math.max(1, h)) * 100)}%`,
                }}
              />
            ))}
            {pageDelta.added_boxes.slice(0, 60).map((rect, idx) => (
              <div
                key={`hm-a-${idx}`}
                className="obelus-bbox obelus-bbox--added"
                style={{
                  left: `${(rect.x / Math.max(1, w)) * 100}%`,
                  top: `${(rect.y / Math.max(1, h)) * 100}%`,
                  width: `${Math.max(0.5, (rect.w / Math.max(1, w)) * 100)}%`,
                  height: `${Math.max(0.5, (rect.h / Math.max(1, h)) * 100)}%`,
                }}
              />
            ))}
          </div>
        ) : null}
      </div>
    </div>
  );
}
