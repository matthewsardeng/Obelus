import * as pdfjsLib from 'pdfjs-dist';
import pdfWorkerUrl from 'pdfjs-dist/build/pdf.worker.min.mjs?url';
import type { RenderedPage } from '../bridge/types';
import type { WordBox } from '../contracts';

pdfjsLib.GlobalWorkerOptions.workerSrc = pdfWorkerUrl;

/** Disposable set of rendered PDF pages with extracted text boxes and RGBA buffers. */
export interface RenderedPdfResult {
  pageCount: number;
  pages: RenderedPage[];
  dispose: () => void;
}

/** Disposable rendered image result extracted locally via canvas. */
export interface RenderedImageResult {
  page: RenderedPage;
  dispose: () => void;
}

interface TextItemLike {
  str?: string;
  transform?: number[];
  width?: number;
  height?: number;
}

/**
 * Renders a PDF offline via `pdfjs-dist` using the bundled local worker asset.
 * Always call `dispose()` on file switch or unmount to release canvas and object URLs.
 */
export async function renderPdfDocument(
  bytes: Uint8Array,
  scale = 1.5,
  signal?: AbortSignal,
): Promise<RenderedPdfResult> {
  const objectUrls: string[] = [];
  const loadingTask = pdfjsLib.getDocument({
    data: bytes.slice(),
    disableFontFace: false,
    useSystemFonts: true,
  });

  const abortListener = () => {
    void loadingTask.destroy();
  };
  signal?.addEventListener('abort', abortListener, { once: true });

  let pdfDoc: pdfjsLib.PDFDocumentProxy | null = null;
  const dispose = () => {
    signal?.removeEventListener('abort', abortListener);
    for (const url of objectUrls) {
      URL.revokeObjectURL(url);
    }
    objectUrls.length = 0;
    if (pdfDoc) {
      const target = pdfDoc;
      pdfDoc = null;
      void target.destroy();
    }
  };

  try {
    pdfDoc = await loadingTask.promise;
    const pages: RenderedPage[] = [];

    for (let pageNumber = 1; pageNumber <= pdfDoc.numPages; pageNumber += 1) {
      if (signal?.aborted) {
        throw new DOMException('PDF rendering aborted', 'AbortError');
      }

      const page = await pdfDoc.getPage(pageNumber);
      const viewport = page.getViewport({ scale });
      const canvas = document.createElement('canvas');
      canvas.width = Math.max(1, Math.ceil(viewport.width));
      canvas.height = Math.max(1, Math.ceil(viewport.height));

      const ctx = canvas.getContext('2d', { willReadFrequently: true });
      if (!ctx) {
        throw new Error('Canvas 2D context unavailable for PDF rendering');
      }

      await page.render({ canvas, canvasContext: ctx, viewport }).promise;
      const imageData = ctx.getImageData(0, 0, canvas.width, canvas.height);

      const blob = await new Promise<Blob>((resolve, reject) => {
        canvas.toBlob((result) => {
          if (result) {
            resolve(result);
          } else {
            reject(new Error('Failed to encode rendered PDF page'));
          }
        }, 'image/png');
      });

      const imageUrl = URL.createObjectURL(blob);
      objectUrls.push(imageUrl);

      const textContent = await page.getTextContent();
      const words: WordBox[] = [];
      for (const item of textContent.items as TextItemLike[]) {
        const text = (item.str ?? '').trim();
        if (!text || !item.transform) {
          continue;
        }
        const tx = pdfjsLib.Util.transform(viewport.transform, item.transform);
        const h = Math.max(8, Math.hypot(tx[2], tx[3]) || (item.height ?? 12) * scale);
        const w = Math.max(4, (item.width ?? 0) * scale);
        const x = tx[4];
        const y = tx[5] - h;
        const parts = text.split(/\s+/);
        const avgW = w / Math.max(1, parts.length);
        parts.forEach((part, idx) => {
          words.push({
            text: part,
            page: pageNumber,
            x: x + idx * avgW,
            y,
            w: avgW,
            h,
            confidence: 1,
          });
        });
      }

      pages.push({
        page: pageNumber,
        width: canvas.width,
        height: canvas.height,
        imageUrl,
        rgba: new Uint8Array(imageData.data.buffer.slice(0)),
        words,
      });

      page.cleanup();
      canvas.width = 0;
      canvas.height = 0;
    }

    signal?.removeEventListener('abort', abortListener);
    return { pageCount: pdfDoc.numPages, pages, dispose };
  } catch (err) {
    dispose();
    throw err;
  }
}

/**
 * Decodes an image file (PNG, JPEG, WebP) entirely client-side to extract
 * dimensions, object URL, and raw RGBA pixels for `obelus-core`.
 */
export async function decodeImageFile(
  bytes: Uint8Array,
  mimeType = 'image/png',
): Promise<RenderedImageResult> {
  const safeCopy = new Uint8Array(bytes.byteLength);
  safeCopy.set(bytes);
  const blob = new Blob([safeCopy], { type: mimeType });
  const imageUrl = URL.createObjectURL(blob);

  const dispose = () => {
    URL.revokeObjectURL(imageUrl);
  };

  try {
    const img = await new Promise<HTMLImageElement>((resolve, reject) => {
      const el = new Image();
      el.onload = () => resolve(el);
      el.onerror = () => reject(new Error('Failed to decode image bytes'));
      el.src = imageUrl;
    });

    const width = Math.max(1, img.naturalWidth);
    const height = Math.max(1, img.naturalHeight);
    const canvas = document.createElement('canvas');
    canvas.width = width;
    canvas.height = height;
    const ctx = canvas.getContext('2d', { willReadFrequently: true });
    if (!ctx) {
      throw new Error('Canvas 2D context unavailable for image decoding');
    }
    ctx.drawImage(img, 0, 0, width, height);
    const imageData = ctx.getImageData(0, 0, width, height);
    canvas.width = 0;
    canvas.height = 0;

    return {
      page: {
        page: 1,
        width,
        height,
        imageUrl,
        rgba: new Uint8Array(imageData.data.buffer.slice(0)),
        words: [],
      },
      dispose,
    };
  } catch (err) {
    dispose();
    throw err;
  }
}
