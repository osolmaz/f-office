import wasmInit from "./wasm/f_office_wasm.js";
import { initWithDefaultLoader } from "./core.js";
import type { WasmInitSource } from "./types.js";

export {
  applyEdits,
  createBlobSource,
  createMemorySource,
  createOpfsSource,
  Document,
  Drawing,
  loadFontsFor,
  PageImage,
  redline,
  Renderer,
  Session,
  wasmMemoryBytes,
  type ApplyEditsOptions,
  type ByteSource,
  type CommentInfo,
  type CommentPayload,
  type EditListEnvelope,
  type EditOperation,
  type EditResult,
  type FontFetcher,
  type FontNeed,
  type LimitProfile,
  type MarkupMode,
  type OpenOptions,
  type OpfsSyncAccessHandle,
  type OutlineEntry,
  type PageRect,
  type PageSizePoints,
  type PdfChunkCallback,
  type PixelRegion,
  type RenderedPageData,
  type Revision,
  type RevisionBox,
  type RevisionKind,
  type SearchMatch,
  type SearchOptions,
  type SearchRange,
  type TargetId,
  type TextRun,
  type TrackChangesOptions,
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
