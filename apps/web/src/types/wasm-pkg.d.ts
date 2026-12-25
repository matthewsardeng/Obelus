declare module '*pkg/obelus_core.js' {
  export default function init(
    input?: RequestInfo | URL | Response | BufferSource | WebAssembly.Module,
  ): Promise<unknown>;
  export function digest_bytes_json(name: string, bytes: Uint8Array, page_count: number): string;
  export function compare_word_boxes_json(request_json: string): string;
  export function compare_docx_bytes(
    name_a: string,
    bytes_a: Uint8Array,
    name_b: string,
    bytes_b: Uint8Array,
  ): string;
  export function diff_raster_rgba_json(
    page: number,
    width_a: number,
    height_a: number,
    rgba_a: Uint8Array,
    width_b: number,
    height_b: number,
    rgba_b: Uint8Array,
  ): string;
}
