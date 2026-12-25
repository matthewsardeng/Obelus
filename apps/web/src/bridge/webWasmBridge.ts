import {
  buildAuditDossierHtml,
  type AuditDossierInput,
  type DiffReport,
  type DossierExportArtifact,
  type FileDigest,
  type ObelusBridge,
  type PageDelta,
  type RasterInput,
  type WordBoxCompareRequest,
} from '@obelus/ui';
import initWasm, {
  compare_docx_bytes,
  compare_word_boxes_json,
  diff_raster_rgba_json,
  digest_bytes_json,
} from '../../pkg/obelus_core.js';

let wasmReadyPromise: Promise<void> | null = null;

async function ensureWasmReady(): Promise<void> {
  if (!wasmReadyPromise) {
    wasmReadyPromise = initWasm()
      .then(() => undefined)
      .catch((err: unknown) => {
        wasmReadyPromise = null;
        throw err;
      });
  }
  await wasmReadyPromise;
}

/** Zero-upload browser adapter backed directly by `obelus-core` WASM exports. */
export const webWasmBridge: ObelusBridge = {
  runtime: 'web-wasm',
  capabilities: {
    scanDeskew: false,
    tesseractOcr: false,
    signatureDetection: false,
    nativePdfDossier: false,
  },

  async digestBytes(name: string, bytes: Uint8Array, pageCount: number): Promise<FileDigest> {
    await ensureWasmReady();
    return JSON.parse(digest_bytes_json(name, bytes, pageCount)) as FileDigest;
  },

  async compareWordBoxes(request: WordBoxCompareRequest): Promise<DiffReport> {
    await ensureWasmReady();
    return JSON.parse(compare_word_boxes_json(JSON.stringify(request))) as DiffReport;
  },

  async compareDocx(
    nameA: string,
    bytesA: Uint8Array,
    nameB: string,
    bytesB: Uint8Array,
  ): Promise<DiffReport> {
    await ensureWasmReady();
    return JSON.parse(compare_docx_bytes(nameA, bytesA, nameB, bytesB)) as DiffReport;
  },

  async diffRasterRgba(page: number, frameA: RasterInput, frameB: RasterInput): Promise<PageDelta> {
    await ensureWasmReady();
    return JSON.parse(
      diff_raster_rgba_json(
        page,
        frameA.width,
        frameA.height,
        frameA.rgba,
        frameB.width,
        frameB.height,
        frameB.rgba,
      ),
    ) as PageDelta;
  },

  async exportAuditDossier(input: AuditDossierInput): Promise<DossierExportArtifact> {
    const html = buildAuditDossierHtml(input);
    return {
      filename: `${input.dossier_id.toLowerCase()}.html`,
      mimeType: 'text/html;charset=utf-8',
      bytes: new TextEncoder().encode(html),
    };
  },
};
