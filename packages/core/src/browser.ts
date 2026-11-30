import wasmInit from "./wasm/f_office_wasm.js";
import { initWithDefaultLoader } from "./core.js";
import type { WasmInitSource } from "./types.js";

export {
  createBlobSource,
  createMemorySource,
  createOpfsSource,
  Document,
  Drawing,
  loadFontsFor,
  PageImage,
  Renderer,
  Session,
  wasmMemoryBytes,
  type ByteSource,
  type FontFetcher,
  type FontNeed,
  type LimitProfile,
  type OpenOptions,
  type OpfsSyncAccessHandle,
  type OutlineEntry,
  type PageRect,
  type PageSizePoints,
  type PdfChunkCallback,
  type PixelRegion,
  type RenderedPageData,
  type SearchMatch,
  type SearchOptions,
  type SearchRange,
  type TargetId,
  type TextRun,
  type WasmInitSource,
} from "./core.js";

/**
 * Initializes the F-Office WebAssembly module in browsers and Web Workers. Safe to call multiple
 * times; subsequent calls resolve immediately once initialized.
 */
export function init(source?: WasmInitSource): Promise<void> {
  return initWithDefaultLoader(
    (wasmUrl) => wasmInit({ module_or_path: wasmUrl }),
    source,
  );
}
