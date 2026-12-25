import type {
  AuditDossierInput,
  CriticalFinding,
  DiffReport,
  FileDigest,
  PageDelta,
  WordBoxCompareRequest,
} from '../contracts';
import type { DossierExportArtifact, ObelusBridge, RasterInput } from './types';

/** Typed IPC invocation signature matching Tauri v2 `core.invoke`. */
export type TauriInvokeFn = <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

/** Native desktop extension over {@link ObelusBridge} exposing `obelus-pro` commands. */
export interface TauriObelusBridge extends ObelusBridge {
  openFileDialog(options?: { title?: string; multiple?: boolean }): Promise<string[]>;
  registerDroppedPaths(paths: string[]): Promise<string[]>;
  compareFilesNative(pathA: string, pathB: string): Promise<DiffReport>;
  detectSignaturesAndStamps(
    page: number,
    pathA: string,
    pathB: string,
  ): Promise<CriticalFinding[]>;
  exportAuditDossierToPath(input: AuditDossierInput, outputPath?: string): Promise<Uint8Array>;
}

interface TauriInternalsWindow {
  __TAURI_INTERNALS__?: {
    invoke?: TauriInvokeFn;
  };
}

/** Returns whether the current WebView exposes Tauri v2 IPC internals. */
export function isTauriRuntime(): boolean {
  if (typeof window === 'undefined') {
    return false;
  }
  return typeof (window as TauriInternalsWindow).__TAURI_INTERNALS__?.invoke === 'function';
}

function resolveInvoke(invokeOverride?: TauriInvokeFn): TauriInvokeFn {
  if (invokeOverride) {
    return invokeOverride;
  }
  const fn =
    typeof window !== 'undefined'
      ? (window as TauriInternalsWindow).__TAURI_INTERNALS__?.invoke
      : undefined;
  if (!fn) {
    throw new Error('Tauri IPC runtime is unavailable in this environment.');
  }
  return fn;
}

/**
 * Constructs a typed {@link TauriObelusBridge} targeting `apps/desktop/src-tauri`
 * native commands. Accepts an optional `invokeOverride` for unit testing.
 */
export function createTauriBridge(invokeOverride?: TauriInvokeFn): TauriObelusBridge {
  const call: TauriInvokeFn = (cmd, args) => resolveInvoke(invokeOverride)(cmd, args);

  return {
    runtime: 'desktop-tauri',
    capabilities: {
      scanDeskew: true,
      tesseractOcr: true,
      signatureDetection: true,
      nativePdfDossier: true,
    },

    async digestBytes(name: string, bytes: Uint8Array, pageCount: number): Promise<FileDigest> {
      return call<FileDigest>('digest_bytes_native', {
        name,
        bytes: Array.from(bytes),
        pageCount,
      });
    },

    async compareWordBoxes(request: WordBoxCompareRequest): Promise<DiffReport> {
      return call<DiffReport>('compare_word_boxes_native', { request });
    },

    async compareDocx(
      nameA: string,
      bytesA: Uint8Array,
      nameB: string,
      bytesB: Uint8Array,
    ): Promise<DiffReport> {
      return call<DiffReport>('compare_docx_bytes_native', {
        nameA,
        bytesA: Array.from(bytesA),
        nameB,
        bytesB: Array.from(bytesB),
      });
    },

    async diffRasterRgba(
      page: number,
      frameA: RasterInput,
      frameB: RasterInput,
    ): Promise<PageDelta> {
      return call<PageDelta>('diff_raster_rgba_native', {
        page,
        widthA: frameA.width,
        heightA: frameA.height,
        rgbaA: Array.from(frameA.rgba),
        widthB: frameB.width,
        heightB: frameB.height,
        rgbaB: Array.from(frameB.rgba),
      });
    },

    async exportAuditDossier(input: AuditDossierInput): Promise<DossierExportArtifact> {
      const pdfBytes = await call<number[]>('export_audit_dossier_pdf', {
        input,
        outputPath: null,
      });
      return {
        filename: `${input.dossier_id.toLowerCase()}.pdf`,
        mimeType: 'application/pdf',
        bytes: new Uint8Array(pdfBytes),
      };
    },

    async openFileDialog(options?: { title?: string; multiple?: boolean }): Promise<string[]> {
      return call<string[]>('open_file_dialog', {
        title: options?.title ?? 'Select documents to compare',
        multiple: options?.multiple ?? true,
      });
    },

    async registerDroppedPaths(paths: string[]): Promise<string[]> {
      return call<string[]>('register_dropped_paths', { paths });
    },

    async compareFilesNative(pathA: string, pathB: string): Promise<DiffReport> {
      return call<DiffReport>('compare_files_native', { pathA, pathB });
    },

    async detectSignaturesAndStamps(
      page: number,
      pathA: string,
      pathB: string,
    ): Promise<CriticalFinding[]> {
      return call<CriticalFinding[]>('detect_signatures_and_stamps', { page, pathA, pathB });
    },

    async exportAuditDossierToPath(
      input: AuditDossierInput,
      outputPath?: string,
    ): Promise<Uint8Array> {
      const pdfBytes = await call<number[]>('export_audit_dossier_pdf', {
        input,
        outputPath: outputPath ?? null,
      });
      return new Uint8Array(pdfBytes);
    },
  };
}
