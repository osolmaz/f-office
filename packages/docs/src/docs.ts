import type {
  OpenOptions,
  OutlineEntry,
  PageRect,
  PageSizePoints,
  SearchMatch,
  SearchOptions,
} from "@f-office/core";
import {
  createRecyclableWorkerRenderer,
  type WorkerDocumentInfo,
  type WorkerRendererClient,
} from "@f-office/core/worker";
import {
  FontCache,
  openWithOnDemandFonts,
  resolveDefaultFontFetcher,
} from "./fonts.js";
import {
  computeScrollTarget,
  groupHighlightsByPage,
  mountHighlightsLayer,
} from "./highlights.js";
import {
  computeCurrentPage,
  computeFitZoom,
  computePageLayout,
  computeVisiblePages,
  computeVisibleTiles,
  type DocumentLayout,
  LruTileCache,
  type PageBox,
  type TileDescriptor,
} from "./layout.js";
import { mountTextLayer } from "./text-layer.js";
import type {
  DocsOptions,
  DocsSource,
  HighlightItem,
  LoadedDocumentInfo,
  ScrollToOptions,
  ZoomSetting,
} from "./types.js";

const DEFAULT_TILE_SIZE = 512;
const DEFAULT_MAX_TILES = 48;
const DEFAULT_RECYCLE_BYTES = 128 * 1024 * 1024;
const DEFAULT_PAGE_GAP = 16;
const DEFAULT_PADDING = 16;
const DEFAULT_OVERSCAN_PX = 320;
const DEFAULT_MIN_ZOOM = 0.25;
const DEFAULT_MAX_ZOOM = 4.0;

interface MountedTile {
  readonly canvas: HTMLCanvasElement;
  readonly page: number;
}

interface PageSlot {
  readonly root: HTMLDivElement;
  readonly tilesLayer: HTMLDivElement;
  readonly highlightsLayer: HTMLDivElement;
  readonly textLayer: HTMLDivElement | null;
  textLoadedForZoom: number | null;
}

/**
 * F-Office Docs controller bound to a host `HTMLElement` with virtualized scrolling, HiDPI tiled
 * viewport rendering, zoom/fit modes, selectable text layer, on-demand font loading, and automatic
 * Web Worker memory recycling.
 *
 * Defaults to `readOnly: true` while view-only so interactive editing lands additively without
 * breaking API changes.
 */
export class FOfficeDocs {
  readonly #container: HTMLElement;
  readonly #options: DocsOptions;
  readonly #doc: Document;
  readonly #scroller: HTMLDivElement;
  readonly #stage: HTMLDivElement;
  readonly #fontCache = new FontCache();
  readonly #pageSlots = new Map<number, PageSlot>();
  readonly #inflightTiles = new Set<string>();
  readonly #tileCache: LruTileCache<MountedTile>;
  readonly #tileSize: number;
  readonly #recycleAboveBytes: number;
  readonly #pageGap: number;
  readonly #padding: number;
  readonly #overscanPx: number;
  readonly #minZoom: number;
  readonly #maxZoom: number;
  readonly #enableTextLayer: boolean;
  readonly #onScroll: () => void;

  #readOnly: boolean;
  #client: WorkerRendererClient | null = null;
  #clientInitPromise: Promise<WorkerRendererClient> | null = null;
  #activeDocId: number | null = null;
  #pageSizes: PageSizePoints[] = [];
  #outline: OutlineEntry[] = [];
  #highlights: HighlightItem[] = [];
  #highlightsByPage = new Map<number, HighlightItem[]>();
  #zoomSetting: ZoomSetting;
  #effectiveZoom: number;
  #layout: DocumentLayout;
  #currentPage = 0;
  #renderGeneration = 0;
  #scheduledFrame: number | null = null;
  #resizeObserver: ResizeObserver | null = null;
  #destroyed = false;

  constructor(container: HTMLElement, options: DocsOptions = {}) {
    this.#container = container;
    this.#options = options;
    this.#readOnly = options.readOnly ?? true;
    this.#tileSize = options.tileSize ?? DEFAULT_TILE_SIZE;
    this.#recycleAboveBytes = options.recycleAboveBytes ?? DEFAULT_RECYCLE_BYTES;
    this.#pageGap = options.pageGap ?? DEFAULT_PAGE_GAP;
    this.#padding = options.padding ?? DEFAULT_PADDING;
    this.#overscanPx = options.overscanPx ?? DEFAULT_OVERSCAN_PX;
    this.#minZoom = options.minZoom ?? DEFAULT_MIN_ZOOM;
    this.#maxZoom = options.maxZoom ?? DEFAULT_MAX_ZOOM;
    this.#enableTextLayer = options.textLayer ?? true;
    this.#zoomSetting = options.zoom ?? "fit-width";
    this.#effectiveZoom = typeof this.#zoomSetting === "number" ? this.#zoomSetting : 1.0;
    this.#layout = {
      pages: [],
      totalHeight: 0,
      totalWidth: 0,
      zoom: this.#effectiveZoom,
    };

    const background = options.background ?? "#e5e7eb";
    const maxCachedTiles = options.maxCachedTiles ?? DEFAULT_MAX_TILES;

    this.#doc = container.ownerDocument;
    this.#scroller = this.#doc.createElement("div");
    this.#scroller.style.position = "relative";
    this.#scroller.style.width = "100%";
    this.#scroller.style.height = "100%";
    this.#scroller.style.overflow = "auto";
    this.#scroller.style.background = background;
    this.#scroller.style.boxSizing = "border-box";

    this.#stage = this.#doc.createElement("div");
    this.#stage.style.position = "relative";
    this.#stage.style.margin = "0 auto";
    this.#scroller.appendChild(this.#stage);
    this.#container.replaceChildren(this.#scroller);

    this.#tileCache = new LruTileCache<MountedTile>(maxCachedTiles, (_key, tile) => {
      tile.canvas.width = 0;
      tile.canvas.height = 0;
      tile.canvas.remove();
    });

    this.#onScroll = () => {
      this.#scheduleUpdate();
    };
    this.#scroller.addEventListener("scroll", this.#onScroll, { passive: true });

    if (typeof ResizeObserver === "function") {
      this.#resizeObserver = new ResizeObserver(() => {
        if (this.#zoomSetting === "fit-width" || this.#zoomSetting === "fit-page") {
          this.#rebuildLayout(true);
        } else {
          this.#scheduleUpdate();
        }
      });
      this.#resizeObserver.observe(this.#scroller);
    }
  }

  /** Whether this instance is currently in read-only mode (`true` by default). */
  isReadOnly(): boolean {
    return this.#readOnly;
  }

  /** Updates the read-only mode flag. */
  setReadOnly(readOnly: boolean): void {
    this.#readOnly = readOnly;
  }

  /** Opens and renders a DOCX from bytes, `File`/`Blob`, or an OPFS path. */
  async open(
    source: DocsSource,
    openOptions?: OpenOptions,
  ): Promise<LoadedDocumentInfo> {
    if (this.#destroyed) {
      throw new Error("FOfficeDocs instance has been destroyed");
    }
    await this.#closeCurrent();
    const worker = await this.#ensureClient();
    const fetcher = await resolveDefaultFontFetcher(this.#options.fontFetcher);
    const mergedOptions: OpenOptions = {};
    const target = openOptions?.target ?? this.#options.target;
    const limits = openOptions?.limits ?? this.#options.limits;
    if (target !== undefined) {
      mergedOptions.target = target;
    }
    if (limits !== undefined) {
      mergedOptions.limits = limits;
    }
    if (openOptions?.now !== undefined) {
      mergedOptions.now = openOptions.now;
    }

    const { info }: { info: WorkerDocumentInfo; newlyLoaded: string[] } =
      await openWithOnDemandFonts(
        worker,
        source,
        this.#fontCache,
        fetcher,
        mergedOptions,
      );

    if (this.#destroyed) {
      await worker.closeDocx(info.id);
      throw new Error("FOfficeDocs instance was destroyed while opening document");
    }

    this.#activeDocId = info.id;
    this.#pageSizes = info.pageSizes;
    this.#outline = info.outline;
    this.#currentPage = 0;
    this.#scroller.scrollTop = 0;
    this.#scroller.scrollLeft = 0;
    this.#rebuildLayout(false);

    const loaded: LoadedDocumentInfo = {
      pageCount: info.pageCount,
      pageSizes: info.pageSizes,
      outline: info.outline,
      warnings: info.warnings,
      loadedFonts: this.#fontCache.loadedFamilies(),
    };
    this.#options.onLoad?.(loaded);
    this.#options.onPageChange?.(0, info.pageCount);
    return loaded;
  }

  /** Closes the currently open document (recycling the worker if above memory threshold). */
  async close(): Promise<void> {
    await this.#closeCurrent();
  }

  /** Sets the zoom factor or fit mode (`"fit-width"` / `"fit-page"`). */
  setZoom(zoom: ZoomSetting): void {
    this.#zoomSetting = zoom;
    if (this.#pageSizes.length > 0) {
      this.#rebuildLayout(true);
    } else if (typeof zoom === "number") {
      this.#effectiveZoom = Math.min(this.#maxZoom, Math.max(this.#minZoom, zoom));
    }
  }

  /** Returns the current effective numeric zoom scale (`1.0` = 96 DPI). */
  getZoom(): number {
    return this.#effectiveZoom;
  }

  /** Scrolls smoothly or immediately to the zero-based `page` index. */
  goToPage(page: number, behavior: ScrollBehavior = "auto"): void {
    this.scrollTo(page, undefined, { behavior, block: "start" });
  }

  /**
   * Scrolls to `page`, optionally focusing a specific point-space rectangle `rect` (such as a
   * `SearchMatch.rects[0]` or annotation box).
   */
  scrollTo(page: number, rect?: PageRect, options?: ScrollToOptions): void {
    const clamped = Math.max(
      0,
      Math.min(this.#layout.pages.length - 1, Math.floor(page)),
    );
    const box = this.#layout.pages[clamped];
    if (!box) {
      return;
    }
    const vw = this.#scroller.clientWidth || this.#container.clientWidth || 800;
    const vh = this.#scroller.clientHeight || this.#container.clientHeight || 600;
    const target = computeScrollTarget(
      box,
      rect,
      {
        scrollTop: this.#scroller.scrollTop,
        scrollLeft: this.#scroller.scrollLeft,
        width: vw,
        height: vh,
      },
      this.#padding,
      options?.block ?? "center",
    );
    const scrollOpts: ScrollToOptions & { top: number; left?: number } = {
      top: target.top,
      behavior: options?.behavior ?? "auto",
    };
    if (target.left !== undefined) {
      scrollOpts.left = target.left;
    }
    this.#scroller.scrollTo(scrollOpts);
  }

  /**
   * Searches the entire open document in the Web Worker over the compact text map without
   * rasterizing offscreen pages.
   */
  async search(query: string, options?: SearchOptions): Promise<SearchMatch[]> {
    if (this.#activeDocId === null) {
      return [];
    }
    const worker = await this.#ensureClient();
    return worker.search(this.#activeDocId, query, options);
  }

  /**
   * Sets the active highlight overlay items. Mounted visible pages update immediately; offscreen
   * pages render their highlights lazily as they enter the viewport.
   */
  setHighlights(items: readonly HighlightItem[]): void {
    this.#highlights = [...items];
    this.#highlightsByPage = groupHighlightsByPage(this.#highlights);
    this.#refreshMountedHighlights();
  }

  /**
   * Removes all highlights, or only highlights matching `kind` when specified (for example
   * `clearHighlights("search")` preserves `"note"` / `"comment"` highlights).
   */
  clearHighlights(kind?: string): void {
    if (kind === undefined) {
      this.#highlights = [];
      this.#highlightsByPage.clear();
    } else {
      this.#highlights = this.#highlights.filter((item) => (item.kind ?? "search") !== kind);
      this.#highlightsByPage = groupHighlightsByPage(this.#highlights);
    }
    this.#refreshMountedHighlights();
  }

  /** Returns the zero-based index of the currently centered/top visible page. */
  getCurrentPage(): number {
    return this.#currentPage;
  }

  /** Returns the number of pages in the currently open document (`0` if none). */
  getPageCount(): number {
    return this.#pageSizes.length;
  }

  /** Returns the document's heading outline. */
  getOutline(): OutlineEntry[] {
    return [...this.#outline];
  }

  /** Streams the open document to a PDF `Blob` without allocating a contiguous WASM buffer. */
  async exportPdf(): Promise<Blob> {
    if (this.#activeDocId === null) {
      throw new Error("no document is open");
    }
    const worker = await this.#ensureClient();
    return worker.writePdfBlob(this.#activeDocId);
  }

  /** Releases DOM listeners, tile canvases, document handles, and the Web Worker. */
  async destroy(): Promise<void> {
    if (this.#destroyed) {
      return;
    }
    this.#destroyed = true;
    if (this.#scheduledFrame !== null && typeof cancelAnimationFrame === "function") {
      cancelAnimationFrame(this.#scheduledFrame);
      this.#scheduledFrame = null;
    }
    this.#scroller.removeEventListener("scroll", this.#onScroll);
    this.#resizeObserver?.disconnect();
    this.#resizeObserver = null;
    this.#clearSlotsAndTiles();
    this.#scroller.remove();
    if (this.#client !== null) {
      const current = this.#client;
      this.#client = null;
      this.#clientInitPromise = null;
      this.#activeDocId = null;
      await current.dispose();
    }
  }

  async [Symbol.asyncDispose](): Promise<void> {
    await this.destroy();
  }

  #ensureClient(): Promise<WorkerRendererClient> {
    if (this.#clientInitPromise !== null) {
      return this.#clientInitPromise;
    }
    const factory =
      this.#options.workerFactory ??
      (() =>
        new Worker(new URL("@f-office/core/worker", import.meta.url), {
          type: "module",
        }));
    const recyclable = createRecyclableWorkerRenderer(factory, {
      recycleAboveBytes: this.#recycleAboveBytes,
      onRecycled: async (fresh) => {
        await this.#fontCache.replayInto(fresh);
      },
    });
    this.#client = recyclable;
    this.#clientInitPromise = recyclable
      .init(this.#options.wasmSource)
      .then(() => recyclable);
    return this.#clientInitPromise;
  }

  #reportError(err: unknown): void {
    if (this.#options.onError) {
      this.#options.onError(err instanceof Error ? err : new Error(String(err)));
    }
  }

  #clearSlotsAndTiles(): void {
    this.#renderGeneration += 1;
    this.#inflightTiles.clear();
    this.#tileCache.clear();
    for (const slot of this.#pageSlots.values()) {
      slot.root.remove();
    }
    this.#pageSlots.clear();
  }

  #resolveZoom(): number {
    if (typeof this.#zoomSetting === "number") {
      return Math.min(this.#maxZoom, Math.max(this.#minZoom, this.#zoomSetting));
    }
    const first = this.#pageSizes[0];
    if (!first) {
      return 1.0;
    }
    const vw = this.#scroller.clientWidth || this.#container.clientWidth || 800;
    const vh = this.#scroller.clientHeight || this.#container.clientHeight || 600;
    return computeFitZoom(
      first,
      vw,
      vh,
      this.#zoomSetting,
      this.#padding,
      this.#minZoom,
      this.#maxZoom,
    );
  }

  #ensurePageSlot(box: PageBox): PageSlot {
    let slot = this.#pageSlots.get(box.index);
    if (!slot) {
      const root = this.#doc.createElement("div");
      root.dataset.page = String(box.index);
      root.style.position = "absolute";
      root.style.background = "#ffffff";
      root.style.boxShadow = "0 1px 4px rgba(0, 0, 0, 0.14)";
      root.style.overflow = "hidden";

      const tilesLayer = this.#doc.createElement("div");
      tilesLayer.style.position = "absolute";
      tilesLayer.style.inset = "0";
      root.appendChild(tilesLayer);

      const highlightsLayer = this.#doc.createElement("div");
      highlightsLayer.dataset.layer = "highlights";
      highlightsLayer.style.position = "absolute";
      highlightsLayer.style.inset = "0";
      highlightsLayer.style.pointerEvents = "none";
      highlightsLayer.style.overflow = "hidden";
      root.appendChild(highlightsLayer);

      let textLayer: HTMLDivElement | null = null;
      if (this.#enableTextLayer) {
        textLayer = this.#doc.createElement("div");
        textLayer.style.position = "absolute";
        textLayer.style.inset = "0";
        textLayer.style.overflow = "hidden";
        root.appendChild(textLayer);
      }

      this.#stage.appendChild(root);
      slot = { root, tilesLayer, highlightsLayer, textLayer, textLoadedForZoom: null };
      this.#pageSlots.set(box.index, slot);
      mountHighlightsLayer(
        slot.highlightsLayer,
        this.#highlightsByPage.get(box.index) ?? [],
        box,
      );
    }
    slot.root.style.left = `${box.left}px`;
    slot.root.style.top = `${box.top}px`;
    slot.root.style.width = `${box.width}px`;
    slot.root.style.height = `${box.height}px`;
    return slot;
  }

  #refreshMountedHighlights(): void {
    for (const [pageIdx, slot] of this.#pageSlots) {
      const box = this.#layout.pages[pageIdx];
      if (box) {
        mountHighlightsLayer(
          slot.highlightsLayer,
          this.#highlightsByPage.get(pageIdx) ?? [],
          box,
        );
      }
    }
  }

  async #renderTile(
    docId: number,
    gen: number,
    slot: PageSlot,
    tile: TileDescriptor,
  ): Promise<void> {
    if (this.#inflightTiles.has(tile.key) || this.#tileCache.has(tile.key)) {
      return;
    }
    this.#inflightTiles.add(tile.key);
    try {
      const worker = await this.#ensureClient();
      const rendered = await worker.renderRegion(
        docId,
        tile.page,
        tile.region,
        tile.dpi,
      );
      if (
        this.#destroyed ||
        gen !== this.#renderGeneration ||
        this.#activeDocId !== docId
      ) {
        return;
      }
      const canvas = this.#doc.createElement("canvas");
      canvas.width = rendered.width;
      canvas.height = rendered.height;
      canvas.style.position = "absolute";
      canvas.style.left = `${tile.cssLeft}px`;
      canvas.style.top = `${tile.cssTop}px`;
      canvas.style.width = `${tile.cssWidth}px`;
      canvas.style.height = `${tile.cssHeight}px`;
      canvas.style.display = "block";

      const ctx = canvas.getContext("2d");
      if (ctx) {
        const imgData = new ImageData(
          new Uint8ClampedArray(rendered.pixels),
          rendered.width,
          rendered.height,
        );
        ctx.putImageData(imgData, 0, 0);
      }
      slot.tilesLayer.appendChild(canvas);
      this.#tileCache.set(tile.key, { canvas, page: tile.page });
    } catch (err) {
      if (!this.#destroyed && gen === this.#renderGeneration) {
        this.#reportError(err);
      }
    } finally {
      this.#inflightTiles.delete(tile.key);
    }
  }

  async #populateTextLayer(
    docId: number,
    gen: number,
    box: PageBox,
    slot: PageSlot,
  ): Promise<void> {
    if (!slot.textLayer || slot.textLoadedForZoom === this.#layout.zoom) {
      return;
    }
    slot.textLoadedForZoom = this.#layout.zoom;
    try {
      const worker = await this.#ensureClient();
      const runs = await worker.textRuns(docId, box.index);
      if (
        this.#destroyed ||
        gen !== this.#renderGeneration ||
        this.#activeDocId !== docId
      ) {
        return;
      }
      mountTextLayer(
        slot.textLayer,
        runs,
        box.widthPt,
        box.heightPt,
        box.width,
        box.height,
      );
    } catch (err) {
      if (!this.#destroyed && gen === this.#renderGeneration) {
        this.#reportError(err);
      }
    }
  }

  #updateViewport(): void {
    if (
      this.#destroyed ||
      this.#activeDocId === null ||
      this.#layout.pages.length === 0
    ) {
      return;
    }
    const docId = this.#activeDocId;
    const gen = this.#renderGeneration;
    const scrollTop = this.#scroller.scrollTop;
    const scrollLeft = this.#scroller.scrollLeft;
    const vw = this.#scroller.clientWidth || this.#container.clientWidth || 800;
    const vh = this.#scroller.clientHeight || this.#container.clientHeight || 600;
    const dpr =
      typeof window !== "undefined" && window.devicePixelRatio > 0
        ? Math.min(3, window.devicePixelRatio)
        : 1;

    const nextPage = computeCurrentPage(this.#layout, scrollTop, vh);
    if (nextPage !== this.#currentPage) {
      this.#currentPage = nextPage;
      this.#options.onPageChange?.(this.#currentPage, this.#layout.pages.length);
    }

    const visible = computeVisiblePages(this.#layout, scrollTop, vh, this.#overscanPx);
    if (!visible) {
      return;
    }

    for (const [pageIdx, slot] of this.#pageSlots) {
      if (pageIdx < visible.first || pageIdx > visible.last) {
        slot.root.remove();
        this.#pageSlots.delete(pageIdx);
      }
    }

    const viewTop = scrollTop - this.#overscanPx;
    const viewBottom = scrollTop + vh + this.#overscanPx;
    const viewLeft = scrollLeft - this.#tileSize;
    const viewRight = scrollLeft + vw + this.#tileSize;

    for (let i = visible.first; i <= visible.last; i += 1) {
      const box = this.#layout.pages[i]!;
      const slot = this.#ensurePageSlot(box);
      const tiles = computeVisibleTiles(
        box,
        this.#layout.zoom,
        dpr,
        this.#tileSize,
        viewTop,
        viewBottom,
        viewLeft,
        viewRight,
      );
      for (const tile of tiles) {
        if (this.#tileCache.get(tile.key) === undefined) {
          void this.#renderTile(docId, gen, slot, tile);
        }
      }
      if (this.#enableTextLayer) {
        void this.#populateTextLayer(docId, gen, box, slot);
      }
    }
  }

  #scheduleUpdate(): void {
    if (this.#destroyed || this.#scheduledFrame !== null) {
      return;
    }
    if (typeof requestAnimationFrame === "function") {
      this.#scheduledFrame = requestAnimationFrame(() => {
        this.#scheduledFrame = null;
        this.#updateViewport();
      });
    } else {
      this.#updateViewport();
    }
  }

  #rebuildLayout(preserveScrollRatio: boolean): void {
    const prevHeight = this.#layout.totalHeight;
    const scrollRatio =
      preserveScrollRatio && prevHeight > 0
        ? this.#scroller.scrollTop / prevHeight
        : 0;
    this.#effectiveZoom = this.#resolveZoom();
    const vw = this.#scroller.clientWidth || this.#container.clientWidth || 800;
    this.#layout = computePageLayout(
      this.#pageSizes,
      this.#effectiveZoom,
      this.#pageGap,
      this.#padding,
      vw,
    );
    this.#stage.style.width = `${this.#layout.totalWidth}px`;
    this.#stage.style.height = `${this.#layout.totalHeight}px`;
    this.#clearSlotsAndTiles();
    if (preserveScrollRatio && this.#layout.totalHeight > 0) {
      this.#scroller.scrollTop = scrollRatio * this.#layout.totalHeight;
    }
    this.#scheduleUpdate();
  }

  async #closeCurrent(): Promise<void> {
    this.#clearSlotsAndTiles();
    this.#pageSizes = [];
    this.#outline = [];
    this.#highlights = [];
    this.#highlightsByPage.clear();
    this.#currentPage = 0;
    this.#layout = {
      pages: [],
      totalHeight: 0,
      totalWidth: 0,
      zoom: this.#effectiveZoom,
    };
    this.#stage.style.height = "0px";
    if (this.#activeDocId !== null && this.#client !== null) {
      const id = this.#activeDocId;
      this.#activeDocId = null;
      await this.#client.closeDocx(id);
    }
  }
}

/** Factory helper that constructs and mounts a new `FOfficeDocs` instance inside `container`. */
export function createFOfficeDocs(
  container: HTMLElement,
  options: DocsOptions = {},
): FOfficeDocs {
  return new FOfficeDocs(container, options);
}
