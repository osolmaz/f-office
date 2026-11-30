/**
 * Built-in Microsoft Word rendering targets.
 *
 * `"word-win"` (Microsoft Word for Windows) is the default and only stable target in v0.1.
 * Preview targets (`"word-mac"`, `"word-web"`) require building `f-office-wasm` with
 * `--features preview-targets`.
 */
export type TargetId = "word-win" | (string & {});

/** Resource limit preset when opening a DOCX file. */
export type LimitProfile = "default" | "mobile";

/** Options when opening a DOCX file. */
export interface OpenOptions {
  /** Word target whose layout to reproduce. Defaults to `"word-win"`. */
  target?: TargetId;
  /**
   * Local clock timestamp (`YYYY-MM-DDTHH:MM:SSZ`) for `DATE` and `TIME` fields.
   * When omitted, fields show the cached result stored in the DOCX file.
   */
  now?: string;
  /**
   * Resource limits preset (`"default"` or `"mobile"`). Use `"mobile"` on phones and
   * memory-constrained browser tabs to fail gracefully before exhausting tab memory.
   */
  limits?: LimitProfile;
}

/** A rectangular pixel tile on a rasterized page, in whole pixels at the requested DPI. */
export interface PixelRegion {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** A font family requested by a document and the ordered fallback families tried for it. */
export interface FontNeed {
  /** Requested family name, or `null` when the text names no family. */
  family: string | null;
  /** Families tried by the target, in priority order. */
  tried: string[];
}

/** A heading entry in the document outline. */
export interface OutlineEntry {
  /** Heading depth from 0 (top level) to 8. */
  level: number;
  /** Single-line heading text. */
  text: string;
  /** Zero-based page index where the heading starts. */
  page: number;
  /** Stable body paragraph address (for example `"p12"`). */
  address: string;
}

/** Dimensions of a page in typographic points (1/72 inch). */
export interface PageSizePoints {
  width: number;
  height: number;
}

/** An upright text run on a page, in points from the top-left corner. */
export interface TextRun {
  text: string;
  size: number;
  left: number;
  top: number;
  width: number;
  height: number;
  baseline: number;
  glyphLefts: Float64Array;
  glyphWidths: Float64Array;
  glyphEnds: Uint32Array;
}

/** An axis-aligned rectangle on a page in typographic points (1/72 inch) from top-left. */
export interface PageRect {
  left: number;
  top: number;
  width: number;
  height: number;
}

/** Options for whole-document text search over the compact text map. */
export interface SearchOptions {
  /** Match exact character case when `true`. Defaults to `false`. */
  caseSensitive?: boolean;
  /** Require word boundaries around each match when `true`. Defaults to `false`. */
  wholeWord?: boolean;
  /** Optional cap on the number of returned matches. */
  maxResults?: number;
}

/** Logical UTF-16 character range of a search match within its paragraph. */
export interface SearchRange {
  /** Zero-based paragraph index within the matched story. */
  paragraph: number;
  /** Start offset in UTF-16 code units within the paragraph text. */
  start: number;
  /** Exclusive end offset in UTF-16 code units within the paragraph text. */
  end: number;
  /** Stable paragraph address when present (for example `"p12"`). */
  address?: string;
}

/** One search match returned by `Document.search()` / `WorkerRendererClient.search()`. */
export interface SearchMatch {
  /** Zero-based page index where the match starts. */
  page: number;
  /** Highlight rectangles on `page` in typographic points (1/72 inch). */
  rects: PageRect[];
  /** Paragraph index, UTF-16 offsets, and optional stable address. */
  range: SearchRange;
  /** Short surrounding context excerpt from the matched paragraph. */
  snippet: string;
}

/**
 * Async callback that fetches font file bytes (`.ttf`, `.otf`, `.ttc`, `.otc`, or full-table
 * `.woff2`) for a family.
 */
export type FontFetcher = (
  family: string,
) => Promise<Uint8Array[] | Uint8Array | null | undefined>;

/** Optional source override passed to `init()`. */
export type WasmInitSource =
  | URL
  | string
  | Request
  | Response
  | BufferSource
  | WebAssembly.Module;

/** Plain RGBA page image returned by the Web Worker client. */
export interface RenderedPageData {
  width: number;
  height: number;
  pixels: Uint8ClampedArray;
  warnings: string[];
}

/**
 * Synchronous random-access byte source for opening DOCX archives without copying the full file
 * into WebAssembly linear memory (for example, backed by `FileReaderSync` over `Blob.slice()` or
 * an OPFS `FileSystemSyncAccessHandle` in a Web Worker).
 */
export interface ByteSource {
  /** Total archive size in bytes. */
  readonly byteLength: number;
  /** Reads up to `length` bytes starting at `offset` (returns an empty array at EOF). */
  readAt(offset: number, length: number): Uint8Array;
}

/** Callback invoked with each streamed chunk of PDF bytes by `Document.writePdfTo()`. */
export type PdfChunkCallback = (chunk: Uint8Array) => void;
