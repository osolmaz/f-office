import type {
  FontFetcher,
  LimitProfile,
  OpenOptions,
  OutlineEntry,
  PageSizePoints,
  TargetId,
  WasmInitSource,
} from "@f-office/wasm";

/** Input accepted by `DocxViewer.open()`. */
export type ViewerSource =
  | Uint8Array
  | ArrayBuffer
  | Blob
  | { readonly opfsPath: string };

/** Zoom setting: an explicit scale factor (`1.0` = 96 CSS px/in) or an automatic fit mode. */
export type ZoomSetting = number | "fit-width" | "fit-page";

/** Configuration options for `createDocxViewer()`. */
export interface ViewerOptions {
  /**
   * Factory creating a dedicated Web Worker running `@f-office/wasm/worker`.
   * Defaults to `() => new Worker(new URL("@f-office/wasm/worker", import.meta.url), { type: "module" })`.
   */
  workerFactory?: () => Worker;
  /** Optional WebAssembly module/URL override forwarded to `@f-office/wasm`'s `init()`. */
  wasmSource?: WasmInitSource;
  /**
   * Async font fetcher for on-demand font loading (for example `createFontFetcher()` from
   * `@compatifont/fonts`). If omitted, the viewer attempts to use `@compatifont/fonts` if
   * installed.
   */
  fontFetcher?: FontFetcher;
  /** Default Word rendering target (defaults to `"word-win"`). */
  target?: TargetId;
  /** Resource limits preset (`"default"` or `"mobile"`). Defaults to `"default"`. */
  limits?: LimitProfile;
  /** Tile width and height in device pixels. Defaults to `512`. */
  tileSize?: number;
  /** Maximum number of rendered tile bitmaps retained in the LRU cache. Defaults to `48`. */
  maxCachedTiles?: number;
  /**
   * Recycle the Web Worker when all documents are closed and WebAssembly linear memory exceeds
   * this threshold in bytes. Defaults to `128 * 1024 * 1024` (128 MiB).
   */
  recycleAboveBytes?: number;
  /** Vertical gap between pages in CSS pixels. Defaults to `16`. */
  pageGap?: number;
  /** Outer padding around the page stack in CSS pixels. Defaults to `16`. */
  padding?: number;
  /** Extra vertical viewport margin in CSS pixels to pre-render ahead of scroll. Defaults to `320`. */
  overscanPx?: number;
  /** Initial zoom factor or fit mode. Defaults to `"fit-width"`. */
  zoom?: ZoomSetting;
  /** Minimum allowed zoom factor. Defaults to `0.25`. */
  minZoom?: number;
  /** Maximum allowed zoom factor. Defaults to `4.0`. */
  maxZoom?: number;
  /** Whether to mount a transparent selectable text layer over each page. Defaults to `true`. */
  textLayer?: boolean;
  /** Background color behind the pages. Defaults to `"#e5e7eb"`. */
  background?: string;
  /** Invoked when the primary visible page changes during scroll or navigation. */
  onPageChange?: (page: number, pageCount: number) => void;
  /** Invoked after a document finishes loading and laying out. */
  onLoad?: (info: LoadedDocumentInfo) => void;
  /** Invoked when background tile rendering or loading reports an error. */
  onError?: (error: Error) => void;
}

/** Summary returned when a DOCX document finishes opening in the viewer. */
export interface LoadedDocumentInfo {
  pageCount: number;
  pageSizes: PageSizePoints[];
  outline: OutlineEntry[];
  warnings: string[];
  loadedFonts: string[];
}

/** Interactive DOCX viewer controller bound to a host `HTMLElement`. */
export interface DocxViewer {
  /** Opens and renders a DOCX from bytes, `File`/`Blob`, or an OPFS path. */
  open(source: ViewerSource, options?: OpenOptions): Promise<LoadedDocumentInfo>;
  /** Closes the currently open document (recycling the worker if above memory threshold). */
  close(): Promise<void>;
  /** Sets the zoom factor or fit mode (`"fit-width"` / `"fit-page"`). */
  setZoom(zoom: ZoomSetting): void;
  /** Returns the current effective numeric zoom scale (`1.0` = 96 DPI). */
  getZoom(): number;
  /** Scrolls smoothly or immediately to the zero-based `page` index. */
  goToPage(page: number, behavior?: ScrollBehavior): void;
  /** Returns the zero-based index of the currently centered/top visible page. */
  getCurrentPage(): number;
  /** Returns the number of pages in the currently open document (`0` if none). */
  getPageCount(): number;
  /** Returns the document's heading outline. */
  getOutline(): OutlineEntry[];
  /** Streams the open document to a PDF `Blob` without allocating a contiguous WASM buffer. */
  exportPdf(): Promise<Blob>;
  /** Releases DOM listeners, tile canvases, document handles, and the Web Worker. */
  destroy(): Promise<void>;
  [Symbol.asyncDispose](): Promise<void>;
}
