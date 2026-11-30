import type {
  FontFetcher,
  LimitProfile,
  OpenOptions,
  OutlineEntry,
  PageRect,
  PageSizePoints,
  SearchMatch,
  SearchOptions,
  TargetId,
  WasmInitSource,
} from "@f-office/core";

export type { PageRect, SearchMatch, SearchOptions };

/** A highlight overlay item rendered lazily on its target page. */
export interface HighlightItem {
  /** Optional caller-defined identifier (for example match index or note ID). */
  id?: string;
  /** Zero-based page index where the highlight is rendered. */
  page: number;
  /** Highlight rectangles in typographic points (1/72 inch) from the page's top-left corner. */
  rects: readonly PageRect[];
  /** Semantic category (`"search"`, `"active"`, `"note"`, `"comment"`, `"selection"`, or custom). */
  kind?: string;
  /** Optional CSS background color override. */
  color?: string;
}

/** Placement and animation options for `FOfficeDocs.scrollTo()`. */
export interface ScrollToOptions {
  /** Scroll animation behavior (`"auto"` | `"smooth"` | `"instant"`). Defaults to `"auto"`. */
  behavior?: ScrollBehavior;
  /** Vertical placement within the viewport (`"center"` | `"nearest"` | `"start"`). Defaults to `"center"`. */
  block?: "center" | "nearest" | "start";
}

/** Input accepted by `FOfficeDocs.open()`. */
export type DocsSource =
  | Uint8Array
  | ArrayBuffer
  | Blob
  | { readonly opfsPath: string };

/** Zoom setting: an explicit scale factor (`1.0` = 96 CSS px/in) or an automatic fit mode. */
export type ZoomSetting = number | "fit-width" | "fit-page";

/** Configuration options for `new FOfficeDocs()` / `createFOfficeDocs()`. */
export interface DocsOptions {
  /**
   * Whether the document is opened in read-only mode.
   * Defaults to `true`. Interactive editing is planned as an additive capability; setting
   * `readOnly: false` is accepted today without breaking API compatibility.
   */
  readOnly?: boolean;
  /**
   * Factory creating a dedicated Web Worker running `@f-office/core/worker`.
   * Defaults to `() => new Worker(new URL("@f-office/core/worker", import.meta.url), { type: "module" })`.
   */
  workerFactory?: () => Worker;
  /** Optional WebAssembly module/URL override forwarded to `@f-office/core`'s `init()`. */
  wasmSource?: WasmInitSource;
  /**
   * Async font fetcher for on-demand font loading (for example `createFontFetcher()` from
   * `@compatifont/fonts`). If omitted, `FOfficeDocs` attempts to use `@compatifont/fonts` if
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

/** Summary returned when a DOCX document finishes opening in `FOfficeDocs`. */
export interface LoadedDocumentInfo {
  pageCount: number;
  pageSizes: PageSizePoints[];
  outline: OutlineEntry[];
  warnings: string[];
  loadedFonts: string[];
}
