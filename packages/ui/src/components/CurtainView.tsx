import { useRef, useState } from 'react';
import type { RenderedPage } from '../bridge/types';
import { DragArrowsIcon } from './Icons';

export interface CurtainViewProps {
  fileAName: string;
  fileBName: string;
  pageA: RenderedPage | null;
  pageB: RenderedPage | null;
  zoomPct: number;
}

/** Pixel-registered split-divider comparison view with drag and keyboard support. */
export function CurtainView({
  fileAName,
  fileBName,
  pageA,
  pageB,
  zoomPct,
}: CurtainViewProps) {
  const [splitPct, setSplitPct] = useState(49);
  const stageRef = useRef<HTMLDivElement | null>(null);
  const draggingRef = useRef(false);

  const width = pageA?.width ?? pageB?.width ?? 1240;
  const height = pageA?.height ?? pageB?.height ?? 1754;
  const aspectRatio = `${width} / ${height}`;
  const scaleFactor = Math.max(0.5, Math.min(1.5, zoomPct / 100));

  const updateFromClientX = (clientX: number) => {
    const el = stageRef.current;
    if (!el) {
      return;
    }
    const rect = el.getBoundingClientRect();
    if (rect.width <= 0) {
      return;
    }
    const pct = ((clientX - rect.left) / rect.width) * 100;
    setSplitPct(Math.max(0, Math.min(100, Math.round(pct * 10) / 10)));
  };

  if (!pageA && !pageB) {
    return (
      <div className="obelus-empty">
        <h2>Curtain overlay requires page images</h2>
        <p>Load a PDF or PNG pair to drag the split divider across both sheets.</p>
      </div>
    );
  }

  return (
    <div
      className="obelus-curtain-wrap"
      style={{ maxWidth: `${Math.round(640 * scaleFactor)}px` }}
      data-testid="curtain-view"
    >
      <div
        ref={stageRef}
        className="obelus-curtain-stage"
        style={{ aspectRatio }}
        onPointerMove={(e) => {
          if (draggingRef.current) {
            updateFromClientX(e.clientX);
          }
        }}
        onPointerUp={() => {
          draggingRef.current = false;
        }}
        onPointerCancel={() => {
          draggingRef.current = false;
        }}
      >
        {pageB ? (
          <div className="obelus-curtain-layer">
            <img src={pageB.imageUrl} alt={`Returned ${fileBName}`} width={width} height={height} />
          </div>
        ) : null}

        {pageA ? (
          <div
            className="obelus-curtain-layer"
            style={{ clipPath: `inset(0 ${100 - splitPct}% 0 0)` }}
          >
            <img src={pageA.imageUrl} alt={`Original ${fileAName}`} width={width} height={height} />
          </div>
        ) : null}

        <span className="obelus-curtain-label obelus-curtain-label--left">Original</span>
        <span className="obelus-curtain-label obelus-curtain-label--right">Returned</span>

        <div
          className="obelus-curtain-divider"
          style={{ left: `${splitPct}%` }}
          role="slider"
          tabIndex={0}
          aria-label="Curtain comparison divider"
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={Math.round(splitPct)}
          onPointerDown={(e) => {
            draggingRef.current = true;
            e.currentTarget.setPointerCapture?.(e.pointerId);
            updateFromClientX(e.clientX);
          }}
          onKeyDown={(e) => {
            if (e.key === 'ArrowLeft') {
              e.preventDefault();
              e.stopPropagation();
              setSplitPct((v) => Math.max(0, v - (e.shiftKey ? 10 : 2)));
            } else if (e.key === 'ArrowRight') {
              e.preventDefault();
              e.stopPropagation();
              setSplitPct((v) => Math.min(100, v + (e.shiftKey ? 10 : 2)));
            } else if (e.key === 'Home') {
              e.preventDefault();
              setSplitPct(0);
            } else if (e.key === 'End') {
              e.preventDefault();
              setSplitPct(100);
            }
          }}
        >
          <span className="obelus-curtain-handle" aria-hidden="true">
            <DragArrowsIcon size={14} />
          </span>
        </div>
      </div>
    </div>
  );
}
