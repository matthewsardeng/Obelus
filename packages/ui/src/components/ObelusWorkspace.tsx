import { useEffect, useMemo, useRef, useState } from 'react';
import type { ObelusBridge, RenderedPage } from '../bridge/types';
import type { AuditDossierInput, CriticalFinding, DiffReport } from '../contracts';
import { CurtainView } from './CurtainView';
import { DocxDiffView } from './DocxDiffView';
import { DossierPreviewModal } from './DossierPreviewModal';
import { HeatmapView } from './HeatmapView';
import {
  ChevronLeftIcon,
  ChevronRightIcon,
  CloseIcon,
  MoonIcon,
  SunIcon,
} from './Icons';
import { ObelusMark } from './ObelusMark';
import { RadarPopover } from './RadarPopover';
import { SideBySideView } from './SideBySideView';

/** Supported viewer modes exposed in the floating bottom dock. */
export type ViewMode = 'side-by-side' | 'curtain' | 'heatmap' | 'docx';

/** Available offline sample pairs surfaced by the host app. */
export interface SamplePreset {
  id: string;
  label: string;
  description: string;
  defaultMode: ViewMode;
}

/** Loaded comparison bundle rendered by {@link ObelusWorkspace}. */
export interface ComparisonSession {
  report: DiffReport;
  pagesA: RenderedPage[];
  pagesB: RenderedPage[];
  dispose?: () => void;
}

export interface ObelusWorkspaceProps {
  bridge: ObelusBridge;
  session: ComparisonSession | null;
  loading?: boolean;
  error?: string | null;
  initialMode?: ViewMode;
  samples?: readonly SamplePreset[];
  onLoadSample?: (sampleId: string) => void;
  onCompareFiles?: (fileA: File, fileB: File) => void;
}

const ZOOM_STEPS = [75, 90, 100, 115, 130];

/**
 * Shared Obelus comparison shell matching Direction A (`Airy Studio` light
 * and `Obsidian Desk` dark) across Web WASM and Desktop Tauri targets.
 */
export function ObelusWorkspace({
  bridge,
  session,
  loading = false,
  error = null,
  initialMode = 'side-by-side',
  samples = [],
  onLoadSample,
  onCompareFiles,
}: ObelusWorkspaceProps) {
  const [theme, setTheme] = useState<'light' | 'dark'>('light');
  const [mode, setMode] = useState<ViewMode>(initialMode);
  const [pageNumber, setPageNumber] = useState(1);
  const [zoomIdx, setZoomIdx] = useState(2);
  const [radarOpen, setRadarOpen] = useState(false);
  const [dossierOpen, setDossierOpen] = useState(false);
  const [loaderOpen, setLoaderOpen] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [dragActive, setDragActive] = useState(false);
  const [activeFindingId, setActiveFindingId] = useState<string | null>(null);
  const [reviewedIds, setReviewedIds] = useState<Set<string>>(() => new Set());
  const [selectedFileA, setSelectedFileA] = useState<File | null>(null);
  const [selectedFileB, setSelectedFileB] = useState<File | null>(null);

  const radarBtnRef = useRef<HTMLButtonElement | null>(null);
  const exportBtnRef = useRef<HTMLButtonElement | null>(null);
  const fileBtnRef = useRef<HTMLButtonElement | null>(null);

  useEffect(() => {
    document.documentElement.setAttribute('data-theme', theme);
  }, [theme]);

  useEffect(() => {
    if (!session) {
      return;
    }
    setPageNumber(1);
    setActiveFindingId(session.report.findings[0]?.id ?? null);
    setReviewedIds(new Set());
    if (session.report.docx && session.pagesA.length === 0) {
      setMode('docx');
    } else if (!session.report.docx && mode === 'docx') {
      setMode('side-by-side');
    }
    // Only reset mode when a new comparison report replaces the current session.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [session?.report]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        if (dossierOpen) {
          e.preventDefault();
          setDossierOpen(false);
          exportBtnRef.current?.focus();
          return;
        }
        if (loaderOpen) {
          e.preventDefault();
          setLoaderOpen(false);
          fileBtnRef.current?.focus();
          return;
        }
        if (radarOpen) {
          e.preventDefault();
          setRadarOpen(false);
          radarBtnRef.current?.focus();
        }
        return;
      }

      const target = e.target as HTMLElement | null;
      if (
        target &&
        (target.tagName === 'INPUT' ||
          target.tagName === 'TEXTAREA' ||
          target.tagName === 'SELECT' ||
          target.getAttribute('role') === 'slider')
      ) {
        return;
      }
      if (!session || dossierOpen || loaderOpen) {
        return;
      }
      const maxPages = Math.max(
        1,
        session.pagesA.length,
        session.pagesB.length,
        session.report.pages.length,
      );
      if (e.key === 'ArrowLeft') {
        setPageNumber((p) => Math.max(1, p - 1));
      } else if (e.key === 'ArrowRight') {
        setPageNumber((p) => Math.min(maxPages, p + 1));
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [dossierOpen, loaderOpen, radarOpen, session]);

  const pageCount = session
    ? Math.max(1, session.pagesA.length, session.pagesB.length, session.report.pages.length)
    : 1;
  const pageA = session?.pagesA.find((p) => p.page === pageNumber) ?? session?.pagesA[0] ?? null;
  const pageB = session?.pagesB.find((p) => p.page === pageNumber) ?? session?.pagesB[0] ?? null;
  const pageDelta =
    session?.report.pages.find((p) => p.page === pageNumber) ?? session?.report.pages[0] ?? null;
  const zoomPct = ZOOM_STEPS[zoomIdx] ?? 100;

  const dossierInput = useMemo<AuditDossierInput | null>(() => {
    if (!session) {
      return null;
    }
    return {
      report: session.report,
      generated_at: new Date().toISOString(),
      dossier_id: `OBL-${session.report.file_a.sha256.slice(0, 8).toUpperCase()}`,
      proof_crops: [],
    };
  }, [session]);

  const handleSelectFinding = (finding: CriticalFinding) => {
    setActiveFindingId(finding.id);
    setPageNumber(Math.max(1, Math.min(pageCount, finding.page)));
    setReviewedIds((prev) => {
      const next = new Set(prev);
      next.add(finding.id);
      return next;
    });
  };

  const handleSelectFindingById = (id: string) => {
    const found = session?.report.findings.find((f) => f.id === id);
    if (found) {
      handleSelectFinding(found);
    }
  };

  const handleDownloadDossier = async () => {
    if (!dossierInput) {
      return;
    }
    setExporting(true);
    try {
      const artifact = await bridge.exportAuditDossier(dossierInput);
      const copy = new Uint8Array(artifact.bytes.byteLength);
      copy.set(artifact.bytes);
      const blob = new Blob([copy], { type: artifact.mimeType });
      const url = URL.createObjectURL(blob);
      const anchor = document.createElement('a');
      anchor.href = url;
      anchor.download = artifact.filename;
      document.body.appendChild(anchor);
      anchor.click();
      anchor.remove();
      URL.revokeObjectURL(url);
    } finally {
      setExporting(false);
    }
  };

  const handleDrop = (e: React.DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    setDragActive(false);
    if (!onCompareFiles) {
      return;
    }
    const files = Array.from(e.dataTransfer.files);
    if (files.length >= 2) {
      onCompareFiles(files[0], files[1]);
    } else if (files.length === 1) {
      setSelectedFileA(files[0]);
      setLoaderOpen(true);
    }
  };

  const docxSample = samples.find((s) => s.defaultMode === 'docx');
  const findingCount = session?.report.findings.length ?? 0;

  return (
    <div
      className="obelus-shell"
      onDragOver={(e) => {
        if (onCompareFiles) {
          e.preventDefault();
          setDragActive(true);
        }
      }}
      onDragLeave={(e) => {
        if (e.currentTarget === e.target) {
          setDragActive(false);
        }
      }}
      onDrop={handleDrop}
    >
      <header className="obelus-topbar">
        <button
          type="button"
          className="obelus-brand-btn"
          onClick={() => setLoaderOpen(true)}
          aria-label="Obelus open documents"
        >
          <ObelusMark size={22} className="obelus-brand-mark" />
          <span>Obelus</span>
        </button>

        <div className="obelus-file-strip">
          <button
            ref={fileBtnRef}
            type="button"
            className="obelus-file-btn"
            onClick={() => setLoaderOpen(true)}
            title="Select documents to compare"
          >
            {session ? session.report.file_a.name : 'Select baseline'}
          </button>
          <span className="obelus-file-arrow" aria-hidden="true">
            -&gt;
          </span>
          <button
            type="button"
            className="obelus-file-btn"
            onClick={() => setLoaderOpen(true)}
            title="Select modified document"
          >
            {session ? session.report.file_b.name : 'Select returned'}
          </button>
          <span className="obelus-file-meta">
            {mode === 'docx' ? 'OOXML Diff' : `Page ${pageNumber} / ${pageCount}`}
          </span>
        </div>

        <div className="obelus-top-actions">
          <button
            ref={radarBtnRef}
            type="button"
            className={`obelus-top-btn ${radarOpen ? 'obelus-top-btn--active' : ''}`}
            aria-expanded={radarOpen}
            onClick={() => setRadarOpen((v) => !v)}
          >
            <span>Radar</span>
            <span className="obelus-top-count">{findingCount}</span>
          </button>
          <button
            ref={exportBtnRef}
            type="button"
            className="obelus-top-btn obelus-top-btn--outlined"
            disabled={!session}
            onClick={() => setDossierOpen(true)}
          >
            Export
          </button>
          <button
            type="button"
            className="obelus-icon-btn"
            aria-label={theme === 'light' ? 'Switch to dark theme' : 'Switch to light theme'}
            onClick={() => setTheme((t) => (t === 'light' ? 'dark' : 'light'))}
          >
            {theme === 'light' ? <MoonIcon size={16} /> : <SunIcon size={16} />}
          </button>
        </div>
      </header>

      <main className={`obelus-stage-frame ${radarOpen ? 'obelus-stage-frame--radar-open' : ''}`}>
        <div className="obelus-stage-content">
          {loading ? (
            <div className="obelus-loading">
              <h2>Comparing documents</h2>
              <p>Running deterministic local analysis.</p>
            </div>
          ) : error ? (
            <div className="obelus-error" role="alert">
              <h2>Comparison failed</h2>
              <p>{error}</p>
              <div className="obelus-btn-row">
                <button type="button" className="obelus-btn obelus-btn--primary" onClick={() => setLoaderOpen(true)}>
                  Choose files
                </button>
              </div>
            </div>
          ) : !session ? (
            <div className="obelus-empty">
              <h2>Drop two documents to compare</h2>
              <p>Supports PDF, PNG, JPEG, and DOCX pairs processed locally inside your browser.</p>
              <div className="obelus-btn-row">
                {samples.map((sample) => (
                  <button
                    key={sample.id}
                    type="button"
                    className="obelus-btn obelus-btn--primary"
                    onClick={() => {
                      setMode(sample.defaultMode);
                      onLoadSample?.(sample.id);
                    }}
                  >
                    {sample.label}
                  </button>
                ))}
                {onCompareFiles ? (
                  <button type="button" className="obelus-btn" onClick={() => setLoaderOpen(true)}>
                    Open local files
                  </button>
                ) : null}
              </div>
            </div>
          ) : mode === 'side-by-side' ? (
            <SideBySideView
              fileAName={session.report.file_a.name}
              fileBName={session.report.file_b.name}
              pageNumber={pageNumber}
              pageCount={pageCount}
              pageA={pageA}
              pageB={pageB}
              pageDelta={pageDelta}
              findings={session.report.findings}
              activeFindingId={activeFindingId}
              zoomPct={zoomPct}
              onSelectFinding={handleSelectFindingById}
            />
          ) : mode === 'curtain' ? (
            <CurtainView
              fileAName={session.report.file_a.name}
              fileBName={session.report.file_b.name}
              pageA={pageA}
              pageB={pageB}
              zoomPct={zoomPct}
            />
          ) : mode === 'heatmap' ? (
            <HeatmapView pageA={pageA} pageDelta={pageDelta} zoomPct={zoomPct} />
          ) : (
            <DocxDiffView
              report={session.report}
              onLoadDocxSample={
                docxSample && onLoadSample
                  ? () => {
                      setMode('docx');
                      onLoadSample(docxSample.id);
                    }
                  : undefined
              }
            />
          )}
        </div>
      </main>

      {dragActive ? (
        <div className="obelus-drop-banner">Drop two PDF, PNG, or DOCX files to compare</div>
      ) : null}

      <nav className="obelus-dock" aria-label="Comparison view modes">
        {(
          [
            ['side-by-side', 'Side-by-Side'],
            ['curtain', 'Curtain'],
            ['heatmap', 'Heatmap'],
            ['docx', 'DOCX'],
          ] as const
        ).map(([id, label]) => (
          <button
            key={id}
            type="button"
            className={`obelus-dock-btn ${mode === id ? 'obelus-dock-btn--active' : ''}`}
            aria-pressed={mode === id}
            onClick={() => setMode(id)}
          >
            {label}
          </button>
        ))}

        <span className="obelus-dock-sep" aria-hidden="true" />

        <div className="obelus-dock-pager">
          <button
            type="button"
            className="obelus-icon-btn"
            aria-label="Previous page"
            disabled={pageNumber <= 1}
            onClick={() => setPageNumber((p) => Math.max(1, p - 1))}
          >
            <ChevronLeftIcon size={14} />
          </button>
          <span>
            {pageNumber} / {pageCount}
          </span>
          <button
            type="button"
            className="obelus-icon-btn"
            aria-label="Next page"
            disabled={pageNumber >= pageCount}
            onClick={() => setPageNumber((p) => Math.min(pageCount, p + 1))}
          >
            <ChevronRightIcon size={14} />
          </button>
        </div>

        <button
          type="button"
          className="obelus-dock-btn obelus-dock-zoom"
          aria-label="Cycle zoom level"
          onClick={() => setZoomIdx((i) => (i + 1) % ZOOM_STEPS.length)}
        >
          {zoomPct}%
        </button>
      </nav>

      {radarOpen && session ? (
        <RadarPopover
          findings={session.report.findings}
          activeFindingId={activeFindingId}
          reviewedIds={reviewedIds}
          onSelectFinding={handleSelectFinding}
          onClose={() => {
            setRadarOpen(false);
            radarBtnRef.current?.focus();
          }}
          onExportDossier={() => setDossierOpen(true)}
        />
      ) : null}

      {dossierOpen && dossierInput ? (
        <DossierPreviewModal
          input={dossierInput}
          exporting={exporting}
          onDownload={handleDownloadDossier}
          onClose={() => {
            setDossierOpen(false);
            exportBtnRef.current?.focus();
          }}
        />
      ) : null}

      {loaderOpen ? (
        <div
          className="obelus-modal-backdrop"
          role="presentation"
          onClick={(e) => {
            if (e.target === e.currentTarget) {
              setLoaderOpen(false);
              fileBtnRef.current?.focus();
            }
          }}
        >
          <div className="obelus-modal" role="dialog" aria-modal="true" aria-labelledby="obelus-loader-title">
            <div className="obelus-modal-head">
              <h2 id="obelus-loader-title">Load Documents</h2>
              <button
                type="button"
                className="obelus-icon-btn"
                aria-label="Close document loader"
                onClick={() => {
                  setLoaderOpen(false);
                  fileBtnRef.current?.focus();
                }}
              >
                <CloseIcon size={16} />
              </button>
            </div>
            <div className="obelus-modal-body">
              <div className="obelus-loader-grid">
                {samples.length > 0 && onLoadSample ? (
                  <div className="obelus-sample-list">
                    {samples.map((sample) => (
                      <button
                        key={sample.id}
                        type="button"
                        className="obelus-file-slot"
                        style={{ textAlign: 'left', cursor: 'pointer' }}
                        onClick={() => {
                          setMode(sample.defaultMode);
                          onLoadSample(sample.id);
                          setLoaderOpen(false);
                        }}
                      >
                        <strong style={{ fontSize: '13px' }}>{sample.label}</strong>
                        <span style={{ fontSize: '12px', color: 'var(--ink-muted)' }}>
                          {sample.description}
                        </span>
                      </button>
                    ))}
                  </div>
                ) : null}

                {onCompareFiles ? (
                  <>
                    <div className="obelus-file-slot">
                      <label htmlFor="obelus-file-a">Original Document (PDF, PNG, DOCX)</label>
                      <input
                        id="obelus-file-a"
                        type="file"
                        accept=".pdf,.png,.jpg,.jpeg,.webp,.docx"
                        onChange={(e) => setSelectedFileA(e.target.files?.[0] ?? null)}
                      />
                    </div>
                    <div className="obelus-file-slot">
                      <label htmlFor="obelus-file-b">Returned Document (PDF, PNG, DOCX)</label>
                      <input
                        id="obelus-file-b"
                        type="file"
                        accept=".pdf,.png,.jpg,.jpeg,.webp,.docx"
                        onChange={(e) => setSelectedFileB(e.target.files?.[0] ?? null)}
                      />
                    </div>
                  </>
                ) : null}
              </div>
            </div>
            <div className="obelus-modal-foot">
              <button
                type="button"
                className="obelus-btn"
                onClick={() => {
                  setLoaderOpen(false);
                  fileBtnRef.current?.focus();
                }}
              >
                Cancel
              </button>
              {onCompareFiles ? (
                <button
                  type="button"
                  className="obelus-btn obelus-btn--primary"
                  disabled={!selectedFileA || !selectedFileB}
                  onClick={() => {
                    if (selectedFileA && selectedFileB) {
                      onCompareFiles(selectedFileA, selectedFileB);
                      setLoaderOpen(false);
                    }
                  }}
                >
                  Compare
                </button>
              ) : null}
            </div>
          </div>
        </div>
      ) : null}
    </div>
  );
}
