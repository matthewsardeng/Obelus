import { describe, expect, it, vi } from 'vitest';
import type { AuditDossierInput } from '../../contracts';
import { createTauriBridge, isTauriRuntime, type TauriInvokeFn } from '../tauriBridge';

const SAMPLE_DOSSIER: AuditDossierInput = {
  dossier_id: 'OBL-2026-0099',
  generated_at: '2026-12-25T10:50:00Z',
  proof_crops: [],
  report: {
    schema_version: 1,
    file_a: { name: 'a.png', sha256: 'aaa', byte_len: 10, page_count: 1 },
    file_b: { name: 'b.png', sha256: 'bbb', byte_len: 12, page_count: 1 },
    pages: [],
    findings: [],
    docx: null,
  },
};

describe('tauriBridge', () => {
  it('detects whether window.__TAURI_INTERNALS__.invoke is available', () => {
    expect(isTauriRuntime()).toBe(false);
    const w = window as unknown as { __TAURI_INTERNALS__?: { invoke?: TauriInvokeFn } };
    w.__TAURI_INTERNALS__ = { invoke: vi.fn() };
    expect(isTauriRuntime()).toBe(true);
    delete w.__TAURI_INTERNALS__;
  });

  it('maps core and pro methods to exact typed Tauri IPC commands', async () => {
    const invoke = vi.fn(async (cmd: string) => {
      if (cmd === 'export_audit_dossier_pdf') {
        return [0x25, 0x50, 0x44, 0x46];
      }
      if (cmd === 'open_file_dialog') {
        return ['/tmp/a.docx', '/tmp/b.docx'];
      }
      return { ok: true };
    }) as unknown as TauriInvokeFn;

    const bridge = createTauriBridge(invoke);
    expect(bridge.runtime).toBe('desktop-tauri');
    expect(bridge.capabilities).toEqual({
      scanDeskew: true,
      tesseractOcr: true,
      signatureDetection: true,
      nativePdfDossier: true,
    });

    await bridge.digestBytes('a.png', new Uint8Array([1, 2, 3]), 1);
    expect(invoke).toHaveBeenCalledWith('digest_bytes_native', {
      name: 'a.png',
      bytes: [1, 2, 3],
      pageCount: 1,
    });

    await bridge.compareDocx('a.docx', new Uint8Array([4]), 'b.docx', new Uint8Array([5]));
    expect(invoke).toHaveBeenCalledWith('compare_docx_bytes_native', {
      nameA: 'a.docx',
      bytesA: [4],
      nameB: 'b.docx',
      bytesB: [5],
    });

    await bridge.diffRasterRgba(
      1,
      { width: 2, height: 1, rgba: new Uint8Array([0, 0, 0, 255]) },
      { width: 2, height: 1, rgba: new Uint8Array([255, 255, 255, 255]) },
    );
    expect(invoke).toHaveBeenCalledWith('diff_raster_rgba_native', {
      page: 1,
      widthA: 2,
      heightA: 1,
      rgbaA: [0, 0, 0, 255],
      widthB: 2,
      heightB: 1,
      rgbaB: [255, 255, 255, 255],
    });

    await bridge.compareFilesNative('/tmp/a.docx', '/tmp/b.docx');
    expect(invoke).toHaveBeenCalledWith('compare_files_native', {
      pathA: '/tmp/a.docx',
      pathB: '/tmp/b.docx',
    });

    await bridge.detectSignaturesAndStamps(1, '/tmp/a.png', '/tmp/b.png');
    expect(invoke).toHaveBeenCalledWith('detect_signatures_and_stamps', {
      page: 1,
      pathA: '/tmp/a.png',
      pathB: '/tmp/b.png',
    });

    const selected = await bridge.openFileDialog();
    expect(selected).toEqual(['/tmp/a.docx', '/tmp/b.docx']);

    const artifact = await bridge.exportAuditDossier(SAMPLE_DOSSIER);
    expect(artifact.filename).toBe('obl-2026-0099.pdf');
    expect(artifact.mimeType).toBe('application/pdf');
    expect(Array.from(artifact.bytes)).toEqual([0x25, 0x50, 0x44, 0x46]);
  });
});
