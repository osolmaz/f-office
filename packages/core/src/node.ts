import { readFile } from "node:fs/promises";
import { initSync } from "./wasm/f_office_wasm.js";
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
 * Initializes the F-Office WebAssembly module in Node.js by reading the bundled `.wasm` binary
 * directly from disk when `source` is omitted.
 */
export function init(source?: WasmInitSource): Promise<void> {
  return initWithDefaultLoader(async (wasmUrl) => {
    const bytes = await readFile(wasmUrl);
    return initSync({ module: bytes });
  }, source);
}
