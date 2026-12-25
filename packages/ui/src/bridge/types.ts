import type {
  AuditDossierInput,
  DiffReport,
  FileDigest,
  PageDelta,
  WordBox,
  WordBoxCompareRequest,
} from '../contracts';

/** Raw 8-bit sRGB + alpha raster image buffer passed across the bridge. */
export interface RasterInput {
  width: number;
  height: number;
  rgba: Uint8Array;
}

/** Rendered page representation produced offline by `pdfjs-dist` or image decoding. */
export interface RenderedPage {
  page: number;
  width: number;
  height: number;
  imageUrl: string;
  rgba?: Uint8Array;
  words: WordBox[];
}

/** Exported dossier file returned by web or native desktop bridges. */
export interface DossierExportArtifact {
  filename: string;
  mimeType: string;
  bytes: Uint8Array;
}

/** Capabilities advertised by the active Obelus execution backend. */
export interface BridgeCapabilities {
  scanDeskew: boolean;
  tesseractOcr: boolean;
  signatureDetection: boolean;
  nativePdfDossier: boolean;
}

/**
 * Runtime abstraction separating shared UI views from Web WASM (`apps/web`)
 * and native Tauri v2 IPC (`apps/desktop`).
 */
export interface ObelusBridge {
  readonly runtime: 'web-wasm' | 'desktop-tauri';
  readonly capabilities: BridgeCapabilities;
  digestBytes(name: string, bytes: Uint8Array, pageCount: number): Promise<FileDigest>;
  compareWordBoxes(request: WordBoxCompareRequest): Promise<DiffReport>;
  compareDocx(
    nameA: string,
    bytesA: Uint8Array,
    nameB: string,
    bytesB: Uint8Array,
  ): Promise<DiffReport>;
  diffRasterRgba(page: number, frameA: RasterInput, frameB: RasterInput): Promise<PageDelta>;
  exportAuditDossier(input: AuditDossierInput): Promise<DossierExportArtifact>;
}

export {
  createTauriBridge,
  isTauriRuntime,
  type TauriInvokeFn,
  type TauriObelusBridge,
} from './tauriBridge';
