import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  createTauriBridge,
  decodeImageFile,
  isTauriRuntime,
  ObelusWorkspace,
  renderPdfDocument,
  type ComparisonSession,
} from '@obelus/ui';

function isDocx(name: string): boolean {
  return name.toLowerCase().endsWith('.docx');
}

function isPdf(name: string): boolean {
  return name.toLowerCase().endsWith('.pdf');
}

export function App() {
  const bridge = useMemo(() => createTauriBridge(), []);
  const [session, setSession] = useState<ComparisonSession | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const runIdRef = useRef(0);
  const abortRef = useRef<AbortController | null>(null);
  const activeSessionRef = useRef<ComparisonSession | null>(null);

  const replaceSession = useCallback((next: ComparisonSession | null) => {
    activeSessionRef.current?.dispose?.();
    activeSessionRef.current = next;
    setSession(next);
  }, []);

  useEffect(() => {
    const cancelActive = () => {
      abortRef.current?.abort();
      activeSessionRef.current?.dispose?.();
      activeSessionRef.current = null;
    };

    const preventZoom = (e: WheelEvent) => {
      if (e.ctrlKey || e.metaKey) {
        e.preventDefault();
      }
    };

    const guardContextMenu = (e: MouseEvent) => {
      const target = e.target as HTMLElement | null;
      const selectable = target?.closest('input, textarea, [data-selectable="true"]');
      if (!selectable) {
        e.preventDefault();
      }
    };

    window.addEventListener('beforeunload', cancelActive);
    window.addEventListener('wheel', preventZoom, { passive: false });
    window.addEventListener('contextmenu', guardContextMenu);

    return () => {
      window.removeEventListener('beforeunload', cancelActive);
      window.removeEventListener('wheel', preventZoom);
      window.removeEventListener('contextmenu', guardContextMenu);
      cancelActive();
    };
  }, []);

  const compareFiles = useCallback(
    async (fileA: File, fileB: File) => {
      if (!isTauriRuntime()) {
        setError('Tauri desktop runtime is not active. Launch via Obelus Desktop.');
        return;
      }

      abortRef.current?.abort();
      const controller = new AbortController();
      abortRef.current = controller;
      const runId = runIdRef.current + 1;
      runIdRef.current = runId;

      setLoading(true);
      setError(null);
      try {
        const [bufA, bufB] = await Promise.all([fileA.arrayBuffer(), fileB.arrayBuffer()]);
        const bytesA = new Uint8Array(bufA);
        const bytesB = new Uint8Array(bufB);

        if (isDocx(fileA.name) && isDocx(fileB.name)) {
          const report = await bridge.compareDocx(fileA.name, bytesA, fileB.name, bytesB);
          if (runId !== runIdRef.current) {
            return;
          }
          replaceSession({ report, pagesA: [], pagesB: [] });
          return;
        }

        if (isPdf(fileA.name) && isPdf(fileB.name)) {
          const [pdfA, pdfB] = await Promise.all([
            renderPdfDocument(bytesA, 1.4, controller.signal),
            renderPdfDocument(bytesB, 1.4, controller.signal),
          ]);
          const dispose = () => {
            pdfA.dispose();
            pdfB.dispose();
          };
          if (runId !== runIdRef.current) {
            dispose();
            return;
          }
          const [digestA, digestB] = await Promise.all([
            bridge.digestBytes(fileA.name, bytesA, pdfA.pageCount),
            bridge.digestBytes(fileB.name, bytesB, pdfB.pageCount),
          ]);
          const report = await bridge.compareWordBoxes({
            file_a: digestA,
            file_b: digestB,
            boxes_a: pdfA.pages.flatMap((p) => p.words),
            boxes_b: pdfB.pages.flatMap((p) => p.words),
          });
          const sharedPages = Math.min(pdfA.pages.length, pdfB.pages.length);
          for (let i = 0; i < sharedPages; i += 1) {
            const pa = pdfA.pages[i];
            const pb = pdfB.pages[i];
            if (!pa.rgba || !pb.rgba) {
              continue;
            }
            const raster = await bridge.diffRasterRgba(
              pa.page,
              { width: pa.width, height: pa.height, rgba: pa.rgba },
              { width: pb.width, height: pb.height, rgba: pb.rgba },
            );
            const existing = report.pages.find((p) => p.page === pa.page);
            if (existing) {
              existing.heatmap_png = raster.heatmap_png;
              if (existing.change_count === 0 && raster.change_count > 0) {
                existing.change_count = raster.change_count;
                existing.removed_boxes = raster.removed_boxes;
                existing.added_boxes = raster.added_boxes;
              }
            } else {
              report.pages.push(raster);
            }
          }
          if (runId !== runIdRef.current) {
            dispose();
            return;
          }
          replaceSession({ report, pagesA: pdfA.pages, pagesB: pdfB.pages, dispose });
          return;
        }

        const [imgA, imgB] = await Promise.all([
          decodeImageFile(bytesA, fileA.type || 'image/png'),
          decodeImageFile(bytesB, fileB.type || 'image/png'),
        ]);
        const dispose = () => {
          imgA.dispose();
          imgB.dispose();
        };
        if (runId !== runIdRef.current) {
          dispose();
          return;
        }
        const [digestA, digestB] = await Promise.all([
          bridge.digestBytes(fileA.name, bytesA, 1),
          bridge.digestBytes(fileB.name, bytesB, 1),
        ]);
        const delta =
          imgA.page.rgba && imgB.page.rgba
            ? await bridge.diffRasterRgba(
                1,
                { width: imgA.page.width, height: imgA.page.height, rgba: imgA.page.rgba },
                { width: imgB.page.width, height: imgB.page.height, rgba: imgB.page.rgba },
              )
            : null;
        if (runId !== runIdRef.current) {
          dispose();
          return;
        }
        replaceSession({
          report: {
            schema_version: 1,
            file_a: digestA,
            file_b: digestB,
            pages: delta ? [delta] : [],
            findings: [],
            docx: null,
          },
          pagesA: [imgA.page],
          pagesB: [imgB.page],
          dispose,
        });
      } catch (err) {
        if ((err as Error).name !== 'AbortError' && runId === runIdRef.current) {
          setError(err instanceof Error ? err.message : String(err));
        }
      } finally {
        if (runId === runIdRef.current) {
          setLoading(false);
        }
      }
    },
    [bridge, replaceSession],
  );

  return (
    <ObelusWorkspace
      bridge={bridge}
      session={session}
      loading={loading}
      error={error}
      initialMode="side-by-side"
      onCompareFiles={compareFiles}
    />
  );
}
