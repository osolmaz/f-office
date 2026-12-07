import wasmInit, {
  applyEdits as rawApplyEdits,
  Document as RawDocument,
  Drawing,
  PageImage as RawPageImage,
  redline as rawRedline,
  Renderer as RawRenderer,
  Session,
  type FontNeed as RawFontNeed,
  type OutlineEntry as RawOutlineEntry,
  type SearchMatch as RawSearchMatch,
  type TextRun as RawTextRun,
} from "./wasm/f_office_wasm.js";

export { Drawing, Session };
import type {
  ApplyEditsOptions,
  ByteSource,
  CommentInfo,
  CommentPayload,
  EditListEnvelope,
  EditOperation,
  EditResult,
  FontFetcher,
  FontNeed,
  LimitProfile,
  MarkupMode,
  OpenOptions,
  OutlineEntry,
  PageRect,
  PageSizePoints,
  PdfChunkCallback,
  PixelRegion,
  Revision,
  RevisionBox,
  RevisionKind,
  SearchMatch,
  SearchOptions,
  SearchRange,
  TargetId,
  TextRun,
  TrackChangesOptions,
  WasmInitSource,
} from "./types.js";

export type {
  ApplyEditsOptions,
  ByteSource,
  CommentInfo,
  CommentPayload,
  EditListEnvelope,
  EditOperation,
  EditResult,
  FontFetcher,
  FontNeed,
  LimitProfile,
  MarkupMode,
  OpenOptions,
  OutlineEntry,
  PageRect,
  PageSizePoints,
  PdfChunkCallback,
  PixelRegion,
  RenderedPageData,
  Revision,
  RevisionBox,
  RevisionKind,
  SearchMatch,
  SearchOptions,
  SearchRange,
  TargetId,
  TextRun,
  TrackChangesOptions,
  WasmInitSource,
} from "./types.js";

export {
  createBlobSource,
  createMemorySource,
  createOpfsSource,
  type OpfsSyncAccessHandle,
} from "./source.js";

const DEFAULT_TARGET: TargetId = "word-win";

let initPromise: Promise<void> | null = null;
let wasmMemory: WebAssembly.Memory | null = null;

/**
 * Returns the current byte length of the WebAssembly linear memory buffer, or `0` before
 * `init()` completes. Useful for monitoring peak memory on mobile browsers.
 */
export function wasmMemoryBytes(): number {
  return wasmMemory ? wasmMemory.buffer.byteLength : 0;
}

/** @internal Shared initializer parameterized by the runtime-specific default WASM loader. */
export function initWithDefaultLoader(
  loadDefault: (wasmUrl: URL) => Promise<{ memory: WebAssembly.Memory }>,
  source?: WasmInitSource,
): Promise<void> {
  if (initPromise !== null && source === undefined) {
    return initPromise;
  }
  const pending = (async () => {
    if (source !== undefined) {
      const output = await wasmInit({ module_or_path: source });
      wasmMemory = output.memory;
      return;
    }
    const wasmUrl = new URL("./wasm/f_office_wasm_bg.wasm", import.meta.url);
    const output = await loadDefault(wasmUrl);
    wasmMemory = output.memory;
  })();
  if (source === undefined) {
    initPromise = pending;
  }
  return pending;
}

function unwrapFontNeeds(raw: RawFontNeed[]): FontNeed[] {
  const out: FontNeed[] = [];
  for (const item of raw) {
    try {
      out.push({
        family: item.family ?? null,
        tried: item.tried,
      });
    } finally {
      item.free();
    }
  }
  return out;
}

function unwrapOutline(raw: RawOutlineEntry[]): OutlineEntry[] {
  const out: OutlineEntry[] = [];
  for (const item of raw) {
    try {
      out.push({
        level: item.level,
        text: item.text,
        page: item.page,
        address: item.address,
      });
    } finally {
      item.free();
    }
  }
  return out;
}

function unwrapTextRuns(raw: RawTextRun[]): TextRun[] {
  const out: TextRun[] = [];
  for (const item of raw) {
    try {
      out.push({
        text: item.text,
        size: item.size,
        left: item.left,
        top: item.top,
        width: item.width,
        height: item.height,
        baseline: item.baseline,
        glyphLefts: item.glyphLefts,
        glyphWidths: item.glyphWidths,
        glyphEnds: item.glyphEnds,
      });
    } finally {
      item.free();
    }
  }
  return out;
}

function unwrapSearchMatches(raw: RawSearchMatch[]): SearchMatch[] {
  const out: SearchMatch[] = [];
  for (const item of raw) {
    try {
      const flat = item.rects;
      const rects: PageRect[] = [];
      for (let i = 0; i + 3 < flat.length; i += 4) {
        rects.push({
          left: flat[i]!,
          top: flat[i + 1]!,
          width: flat[i + 2]!,
          height: flat[i + 3]!,
        });
      }
      const range: SearchRange = {
        paragraph: item.paragraph,
        start: item.start,
        end: item.end,
      };
      const address = item.address;
      if (address !== undefined) {
        range.address = address;
      }
      out.push({
        page: item.page,
        rects,
        range,
        snippet: item.snippet,
      });
    } finally {
      item.free();
    }
  }
  return out;
}

/** A rendered page image (RGBA bytes, dimensions, and drawing warnings). */
export class PageImage implements Disposable {
  readonly #raw: RawPageImage;
  #cachedPixels: Uint8ClampedArray | null = null;

  constructor(raw: RawPageImage) {
    this.#raw = raw;
  }

  /** Width in pixels. */
  get width(): number {
    return this.#raw.width;
  }

  /** Height in pixels. */
  get height(): number {
    return this.#raw.height;
  }

  /** Distinct warnings produced while drawing this page. */
  warnings(): string[] {
    return this.#raw.warnings();
  }

  /**
   * RGBA pixels copied out of WebAssembly memory, cached on first read so repeated
   * accesses do not copy the buffer again.
   */
  get pixels(): Uint8ClampedArray {
    let cached = this.#cachedPixels;
    if (cached === null) {
      cached = this.#raw.pixels;
      this.#cachedPixels = cached;
    }
    return cached;
  }

  /** Builds a browser `ImageData` backed by this page's RGBA pixels. */
  toImageData(): ImageData {
    const data = new Uint8ClampedArray(this.pixels);
    return new ImageData(data, this.width, this.height);
  }

  /** Releases WebAssembly memory held by this page image. */
  free(): void {
    this.#raw.free();
  }

  [Symbol.dispose](): void {
    this.free();
  }
}

/** A laid-out DOCX document. Page indices are zero-based. */
export class Document implements Disposable {
  readonly #raw: RawDocument;

  constructor(raw: RawDocument) {
    this.#raw = raw;
  }

  /** Distinct layout warnings (such as substituted fonts or missing pictures). */
  warnings(): string[] {
    return this.#raw.warnings();
  }

  /**
   * Fonts looked up during layout that were missing from the renderer, including
   * glyph-fallback families discovered after primary fonts were loaded.
   */
  fontNeeds(): FontNeed[] {
    return unwrapFontNeeds(this.#raw.fontNeeds());
  }

  /** Number of laid-out pages. */
  pageCount(): number {
    return this.#raw.pageCount();
  }

  /** Width in pixels of page `index` when rendered at `dpi`. */
  pageWidth(index: number, dpi: number): number {
    return this.#raw.pageWidth(index, dpi);
  }

  /** Height in pixels of page `index` when rendered at `dpi`. */
  pageHeight(index: number, dpi: number): number {
    return this.#raw.pageHeight(index, dpi);
  }

  /** Width and height in points of every page in order. */
  pageSizes(): PageSizePoints[] {
    const flat = this.#raw.pageSizes();
    const out: PageSizePoints[] = [];
    for (let i = 0; i + 1 < flat.length; i += 2) {
      out.push({ width: flat[i]!, height: flat[i + 1]! });
    }
    return out;
  }

  /** Upright text runs of page `index` in painting order. */
  textRuns(index: number): TextRun[] {
    return unwrapTextRuns(this.#raw.textRuns(index));
  }

  /** Document headings in reading order. */
  outline(): OutlineEntry[] {
    return unwrapOutline(this.#raw.outline());
  }

  /** Tracked revisions collected from the document, with visible page boxes in points. */
  revisions(): Revision[] {
    return JSON.parse(this.#raw.revisions()) as Revision[];
  }

  /** Threaded comments collected from the document, with resolved state and anchor page boxes. */
  comments(): CommentInfo[] {
    return JSON.parse(this.#raw.comments()) as CommentInfo[];
  }

  /**
   * Searches all stories of the document over the compact text map without rendering offscreen
   * pages, returning lightweight `{ page, rects, range, snippet }` matches.
   */
  search(query: string, options?: SearchOptions): SearchMatch[] {
    return unwrapSearchMatches(
      this.#raw.search(
        query,
        options?.caseSensitive,
        options?.wholeWord,
        options?.maxResults,
      ),
    );
  }

  /** Renders page `index` at `dpi` pixels per inch on a white background. */
  renderPage(index: number, dpi: number): PageImage {
    return new PageImage(this.#raw.renderPage(index, dpi));
  }

  /**
   * Renders only the rectangular pixel tile `region` of page `index` at `dpi` pixels per inch.
   * Ideal for mobile viewports and high-zoom viewing with constant memory.
   */
  renderRegion(index: number, region: PixelRegion, dpi: number): PageImage {
    return new PageImage(
      this.#raw.renderRegion(
        index,
        region.x,
        region.y,
        region.width,
        region.height,
        dpi,
      ),
    );
  }

  /** Writes all pages to a PDF file with fonts subset and embedded. */
  writePdf(): Uint8Array {
    return this.#raw.writePdf();
  }

  /** Exports all laid-out pages to a PDF respecting the active `markupMode`. */
  exportPdf(): Uint8Array {
    return this.#raw.exportPdf();
  }

  /**
   * Streams all pages as PDF 1.7 chunks into `onChunk` without allocating the full PDF in
   * WebAssembly linear memory. Returns distinct PDF warnings.
   */
  writePdfTo(onChunk: PdfChunkCallback): string[] {
    return this.#raw.writePdfTo(onChunk);
  }

  /** Releases WebAssembly memory held by this document. */
  free(): void {
    this.#raw.free();
  }

  [Symbol.dispose](): void {
    this.free();
  }
}

/** Holds loaded fonts and opens DOCX documents into laid-out pages. */
export class Renderer implements Disposable {
  readonly #raw: RawRenderer;

  constructor() {
    this.#raw = new RawRenderer();
  }

  /** Returns the supported Word target IDs. */
  static targets(): TargetId[] {
    return RawRenderer.targets() as TargetId[];
  }

  /**
   * Lists fonts requested by a DOCX file before any font is added.
   * Defaults to `"word-win"`.
   */
  static fontsNeeded(
    docx: Uint8Array,
    target: TargetId = DEFAULT_TARGET,
  ): FontNeed[] {
    return unwrapFontNeeds(RawRenderer.fontsNeeded(docx, target));
  }

  /**
   * Lists fonts requested by a DOCX file read lazily from a random-access `ByteSource` without
   * copying the archive into WebAssembly linear memory.
   */
  static fontsNeededSource(
    source: ByteSource,
    target: TargetId = DEFAULT_TARGET,
  ): FontNeed[] {
    return unwrapFontNeeds(
      RawRenderer.fontsNeededSource(
        source.byteLength,
        (offset: number, length: number) => source.readAt(offset, length),
        target,
      ),
    );
  }

  /**
   * Adds all faces from an OpenType font or collection (`.ttf`, `.otf`, `.ttc`, `.otc`) or a
   * WOFF2 webfont (`.woff2`). Full-table WOFF2 preserves exact Word layout metrics; web-subsetted
   * WOFF2 may omit glyphs or OpenType tables.
   */
  addFont(data: Uint8Array): number {
    return this.#raw.addFont(data);
  }

  /** Adds art page border pictures. */
  addArtPictures(data: Uint8Array): number {
    return this.#raw.addArtPictures(data);
  }

  /** Lays out a DOCX file with the fonts currently added to this renderer. */
  openDocx(docx: Uint8Array, options?: OpenOptions): Document {
    const target = options?.target ?? DEFAULT_TARGET;
    const now = options?.now;
    const markupMode = options?.markupMode;
    const raw =
      options?.limits === "mobile"
        ? this.#raw.openDocxMobile(docx, target, now, markupMode)
        : this.#raw.openDocx(docx, target, now, markupMode);
    return new Document(raw);
  }

  /**
   * Lays out a DOCX file read lazily from a random-access `ByteSource` (such as
   * `createBlobSource(file)` or `createOpfsSource(handle)` inside a Web Worker) without copying
   * the full archive into WebAssembly linear memory.
   */
  openDocxSource(source: ByteSource, options?: OpenOptions): Document {
    const target = options?.target ?? DEFAULT_TARGET;
    const now = options?.now;
    const mobile = options?.limits === "mobile";
    const markupMode = options?.markupMode;
    const raw = this.#raw.openDocxSource(
      source.byteLength,
      (offset: number, length: number) => source.readAt(offset, length),
      target,
      now,
      mobile,
      markupMode,
    );
    return new Document(raw);
  }

  /** Releases WebAssembly memory held by this renderer. */
  free(): void {
    this.#raw.free();
  }

  [Symbol.dispose](): void {
    this.free();
  }
}

/**
 * Discovers the fonts requested by `docx` (including glyph-fallback families),
 * fetches each missing family once via `fetchFont`, and registers them on `renderer`.
 */
export async function loadFontsFor(
  renderer: Renderer,
  docx: Uint8Array,
  fetchFont: FontFetcher,
  options?: OpenOptions,
): Promise<string[]> {
  const target = options?.target ?? DEFAULT_TARGET;
  const attempted = new Set<string>();
  const added: string[] = [];

  const fetchNeeds = async (needs: FontNeed[]): Promise<number> => {
    let addedHere = 0;
    for (const need of needs) {
      for (const family of need.tried) {
        const key = family.toLowerCase();
        if (attempted.has(key)) {
          continue;
        }
        attempted.add(key);
        const result = await fetchFont(family);
        if (!result) {
          continue;
        }
        const files = Array.isArray(result) ? result : [result];
        let loaded = false;
        for (const bytes of files) {
          if (bytes.byteLength > 0) {
            renderer.addFont(bytes);
            loaded = true;
          }
        }
        if (loaded) {
          added.push(family);
          addedHere += 1;
          break;
        }
      }
    }
    return addedHere;
  };

  await fetchNeeds(Renderer.fontsNeeded(docx, target));

  // Second pass catches fallback fonts requested for glyphs absent from the primary fonts.
  for (let pass = 0; pass < 3; pass += 1) {
    const doc = renderer.openDocx(docx, options);
    let remaining: FontNeed[];
    try {
      remaining = doc.fontNeeds();
    } finally {
      doc.free();
    }
    if (remaining.length === 0) {
      break;
    }
    const newlyAdded = await fetchNeeds(remaining);
    if (newlyAdded === 0) {
      break;
    }
  }

  return added;
}

/**
 * Applies an atomic list of edit operations (direct, tracked changes, accept/reject, or comment
 * thread operations) to a DOCX archive and returns the updated DOCX bytes and warnings.
 */
export function applyEdits(
  docx: Uint8Array,
  edits: EditOperation[] | EditListEnvelope,
  options?: ApplyEditsOptions,
): EditResult {
  const editsJson = JSON.stringify(edits);
  const trackJson =
    options?.trackChanges === undefined
      ? undefined
      : JSON.stringify(options.trackChanges);
  const raw = rawApplyEdits(docx, editsJson, options?.author, trackJson);
  try {
    return {
      docx: raw.takeDocx(),
      warnings: raw.warnings(),
    };
  } finally {
    raw.free();
  }
}

/**
 * Computes a deterministic tracked-change redline DOCX from `originalDocx` to `revisedDocx`,
 * preserving untouched OPC parts byte-for-byte.
 */
export function redline(
  originalDocx: Uint8Array,
  revisedDocx: Uint8Array,
  options: TrackChangesOptions,
): EditResult {
  const raw = rawRedline(
    originalDocx,
    revisedDocx,
    options.author,
    options.date,
    options.enableInSettings,
  );
  try {
    return {
      docx: raw.takeDocx(),
      warnings: raw.warnings(),
    };
  } finally {
    raw.free();
  }
}
