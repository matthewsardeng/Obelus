import { useCallback, useEffect, useRef, useState } from 'react';
import {
  decodeImageFile,
  ObelusWorkspace,
  renderPdfDocument,
  type ComparisonSession,
  type SamplePreset,
} from '@obelus/ui';
import { webWasmBridge } from './bridge/webWasmBridge';

const SAMPLE_PRESETS: SamplePreset[] = [
  {
    id: 'msa-docx',
    label: 'MSA v3 DOCX Diff',
    description: 'Pure-Rust OOXML comparison with tracked changes and fee table deltas.',
    defaultMode: 'docx',
  },
  {
    id: 'msa-visual',
    label: 'Digital vs Scan PNG',
    description: 'Client-side raster diff, Curtain overlay, and heatmap PNG.',
    defaultMode: 'side-by-side',
  },
];

function isDocx(name: string): boolean {
  return name.toLowerCase().endsWith('.docx');
}

function isPdf(name: string): boolean {
  return name.toLowerCase().endsWith('.pdf');
}

export function App() {
  const [session, setSession] = useState<ComparisonSession | null>(null);
  const [loading, setLoading] = useState(true);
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
    return () => {
      abortRef.current?.abort();
      activeSessionRef.current?.dispose?.();
    };
  }, []);

  const runDocxBytes = useCallback(
    async (nameA: string, bytesA: Uint8Array, nameB: string, bytesB: Uint8Array, runId: number) => {
      const report = await webWasmBridge.compareDocx(nameA, bytesA, nameB, bytesB);
      if (runId !== runIdRef.current) {
        return;
      }
      replaceSession({ report, pagesA: [], pagesB: [] });
    },
    [replaceSession],
  );

  const runImageBytes = useCallback(
    async (
      nameA: string,
      bytesA: Uint8Array,
      mimeA: string,
      nameB: string,
      bytesB: Uint8Array,
      mimeB: string,
      runId: number,
    ) => {
      const [imgA, imgB] = await Promise.all([
        decodeImageFile(bytesA, mimeA),
        decodeImageFile(bytesB, mimeB),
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
        webWasmBridge.digestBytes(nameA, bytesA, 1),
        webWasmBridge.digestBytes(nameB, bytesB, 1),
      ]);
      const pageDelta =
        imgA.page.rgba && imgB.page.rgba
          ? await webWasmBridge.diffRasterRgba(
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
          pages: pageDelta ? [pageDelta] : [],
          findings: [],
          docx: null,
        },
        pagesA: [imgA.page],
        pagesB: [imgB.page],
        dispose,
      });
    },
    [replaceSession],
  );

  const runPdfBytes = useCallback(
    async (
      nameA: string,
      bytesA: Uint8Array,
      nameB: string,
      bytesB: Uint8Array,
      signal: AbortSignal,
      runId: number,
    ) => {
      const [pdfA, pdfB] = await Promise.all([
        renderPdfDocument(bytesA, 1.4, signal),
        renderPdfDocument(bytesB, 1.4, signal),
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
        webWasmBridge.digestBytes(nameA, bytesA, pdfA.pageCount),
        webWasmBridge.digestBytes(nameB, bytesB, pdfB.pageCount),
      ]);
      const report = await webWasmBridge.compareWordBoxes({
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
        const raster = await webWasmBridge.diffRasterRgba(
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
      replaceSession({
        report,
        pagesA: pdfA.pages,
        pagesB: pdfB.pages,
        dispose,
      });
    },
    [replaceSession],
  );

  const loadSample = useCallback(
    async (sampleId: string) => {
      abortRef.current?.abort();
      const controller = new AbortController();
      abortRef.current = controller;
      const runId = runIdRef.current + 1;
      runIdRef.current = runId;

      setLoading(true);
      setError(null);
      try {
        if (sampleId === 'msa-docx') {
          const [resA, resB] = await Promise.all([
            fetch('./samples/msa_v3_final.docx', { signal: controller.signal }),
            fetch('./samples/msa_v3_modified.docx', { signal: controller.signal }),
          ]);
          const [bufA, bufB] = await Promise.all([resA.arrayBuffer(), resB.arrayBuffer()]);
          await runDocxBytes(
            'msa_v3_final.docx',
            new Uint8Array(bufA),
            'msa_v3_modified.docx',
            new Uint8Array(bufB),
            runId,
          );
        } else {
          const [resA, resB] = await Promise.all([
            fetch('./samples/page_digital.png', { signal: controller.signal }),
            fetch('./samples/page_scan_skewed.png', { signal: controller.signal }),
          ]);
          const [bufA, bufB] = await Promise.all([resA.arrayBuffer(), resB.arrayBuffer()]);
          await runImageBytes(
            'page_digital.png',
            new Uint8Array(bufA),
            'image/png',
            'page_scan_skewed.png',
            new Uint8Array(bufB),
            'image/png',
            runId,
          );
        }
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
    [runDocxBytes, runImageBytes],
  );

  const compareFiles = useCallback(
    async (fileA: File, fileB: File) => {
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
          await runDocxBytes(fileA.name, bytesA, fileB.name, bytesB, runId);
        } else if (isPdf(fileA.name) && isPdf(fileB.name)) {
          await runPdfBytes(fileA.name, bytesA, fileB.name, bytesB, controller.signal, runId);
        } else {
          await runImageBytes(
            fileA.name,
            bytesA,
            fileA.type || 'image/png',
            fileB.name,
            bytesB,
            fileB.type || 'image/png',
            runId,
          );
        }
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
    [runDocxBytes, runImageBytes, runPdfBytes],
  );

  useEffect(() => {
    void loadSample('msa-docx');
  }, [loadSample]);

  return (
    <ObelusWorkspace
      bridge={webWasmBridge}
      session={session}
      loading={loading}
      error={error}
      initialMode="docx"
      samples={SAMPLE_PRESETS}
      onLoadSample={loadSample}
      onCompareFiles={compareFiles}
    />
  );
}
