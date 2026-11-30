import type { OpenOptions, OutlineEntry, PageSizePoints } from "@f-office/wasm";
import {
  createRecyclableWorkerRenderer,
  type WorkerDocumentInfo,
  type WorkerRendererClient,
} from "@f-office/wasm/worker";
import {
  FontCache,
  openWithOnDemandFonts,
  resolveDefaultFontFetcher,
} from "./fonts.js";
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
  DocxViewer,
  LoadedDocumentInfo,
  ViewerOptions,
  ViewerSource,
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
  readonly textLayer: HTMLDivElement | null;
  textLoadedForZoom: number | null;
}

/**
 * Mounts an interactive DOCX viewer inside `container` with virtualized scrolling, HiDPI tiled
 * viewport rendering, zoom/fit modes, selectable text layer, on-demand font loading, and automatic
 * Web Worker memory recycling.
 */
export function createDocxViewer(
  container: HTMLElement,
  options: ViewerOptions = {},
): DocxViewer {
  const tileSize = options.tileSize ?? DEFAULT_TILE_SIZE;
  const maxCachedTiles = options.maxCachedTiles ?? DEFAULT_MAX_TILES;
  const recycleAboveBytes = options.recycleAboveBytes ?? DEFAULT_RECYCLE_BYTES;
  const pageGap = options.pageGap ?? DEFAULT_PAGE_GAP;
  const padding = options.padding ?? DEFAULT_PADDING;
  const overscanPx = options.overscanPx ?? DEFAULT_OVERSCAN_PX;
  const minZoom = options.minZoom ?? DEFAULT_MIN_ZOOM;
  const maxZoom = options.maxZoom ?? DEFAULT_MAX_ZOOM;
  const enableTextLayer = options.textLayer ?? true;
  const background = options.background ?? "#e5e7eb";

  const doc = container.ownerDocument;
  const scroller = doc.createElement("div");
  scroller.style.position = "relative";
  scroller.style.width = "100%";
  scroller.style.height = "100%";
  scroller.style.overflow = "auto";
  scroller.style.background = background;
  scroller.style.boxSizing = "border-box";

  const stage = doc.createElement("div");
  stage.style.position = "relative";
  stage.style.margin = "0 auto";
  scroller.appendChild(stage);
  container.replaceChildren(scroller);

  const fontCache = new FontCache();
  let client: WorkerRendererClient | null = null;
  let clientInitPromise: Promise<WorkerRendererClient> | null = null;
  let activeDocId: number | null = null;
  let pageSizes: PageSizePoints[] = [];
  let outline: OutlineEntry[] = [];
  let zoomSetting: ZoomSetting = options.zoom ?? "fit-width";
  let effectiveZoom = typeof zoomSetting === "number" ? zoomSetting : 1.0;
  let layout: DocumentLayout = {
    pages: [],
    totalHeight: 0,
    totalWidth: 0,
    zoom: effectiveZoom,
  };
  let currentPage = 0;
  let renderGeneration = 0;
  let scheduledFrame: number | null = null;
  let destroyed = false;

  const pageSlots = new Map<number, PageSlot>();
  const inflightTiles = new Set<string>();
  const tileCache = new LruTileCache<MountedTile>(maxCachedTiles, (_key, tile) => {
    tile.canvas.width = 0;
    tile.canvas.height = 0;
    tile.canvas.remove();
  });

  const defaultWorkerFactory = (): Worker =>
    new Worker(new URL("@f-office/wasm/worker", import.meta.url), {
      type: "module",
    });

  const ensureClient = (): Promise<WorkerRendererClient> => {
    if (clientInitPromise !== null) {
      return clientInitPromise;
    }
    const factory = options.workerFactory ?? defaultWorkerFactory;
    const recyclable = createRecyclableWorkerRenderer(factory, {
      recycleAboveBytes,
      onRecycled: async (fresh) => {
        await fontCache.replayInto(fresh);
      },
    });
    client = recyclable;
    clientInitPromise = recyclable.init(options.wasmSource).then(() => recyclable);
    return clientInitPromise;
  };

  const reportError = (err: unknown): void => {
    if (options.onError) {
      options.onError(err instanceof Error ? err : new Error(String(err)));
    }
  };

  const clearSlotsAndTiles = (): void => {
    renderGeneration += 1;
    inflightTiles.clear();
    tileCache.clear();
    for (const slot of pageSlots.values()) {
      slot.root.remove();
    }
    pageSlots.clear();
  };

  const resolveZoom = (): number => {
    if (typeof zoomSetting === "number") {
      return Math.min(maxZoom, Math.max(minZoom, zoomSetting));
    }
    const first = pageSizes[0];
    if (!first) {
      return 1.0;
    }
    const vw = scroller.clientWidth || container.clientWidth || 800;
    const vh = scroller.clientHeight || container.clientHeight || 600;
    return computeFitZoom(
      first,
      vw,
      vh,
      zoomSetting,
      padding,
      minZoom,
      maxZoom,
    );
  };

  const ensurePageSlot = (box: PageBox): PageSlot => {
    let slot = pageSlots.get(box.index);
    if (!slot) {
      const root = doc.createElement("div");
      root.dataset.page = String(box.index);
      root.style.position = "absolute";
      root.style.background = "#ffffff";
      root.style.boxShadow = "0 1px 4px rgba(0, 0, 0, 0.14)";
      root.style.overflow = "hidden";

      const tilesLayer = doc.createElement("div");
      tilesLayer.style.position = "absolute";
      tilesLayer.style.inset = "0";
      root.appendChild(tilesLayer);

      let textLayer: HTMLDivElement | null = null;
      if (enableTextLayer) {
        textLayer = doc.createElement("div");
        textLayer.style.position = "absolute";
        textLayer.style.inset = "0";
        textLayer.style.overflow = "hidden";
        root.appendChild(textLayer);
      }

      stage.appendChild(root);
      slot = { root, tilesLayer, textLayer, textLoadedForZoom: null };
      pageSlots.set(box.index, slot);
    }
    slot.root.style.left = `${box.left}px`;
    slot.root.style.top = `${box.top}px`;
    slot.root.style.width = `${box.width}px`;
    slot.root.style.height = `${box.height}px`;
    return slot;
  };

  const renderTile = async (
    docId: number,
    gen: number,
    slot: PageSlot,
    tile: TileDescriptor,
  ): Promise<void> => {
    if (inflightTiles.has(tile.key) || tileCache.has(tile.key)) {
      return;
    }
    inflightTiles.add(tile.key);
    try {
      const worker = await ensureClient();
      const rendered = await worker.renderRegion(
        docId,
        tile.page,
        tile.region,
        tile.dpi,
      );
      if (destroyed || gen !== renderGeneration || activeDocId !== docId) {
        return;
      }
      const canvas = doc.createElement("canvas");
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
      tileCache.set(tile.key, { canvas, page: tile.page });
    } catch (err) {
      if (!destroyed && gen === renderGeneration) {
        reportError(err);
      }
    } finally {
      inflightTiles.delete(tile.key);
    }
  };

  const populateTextLayer = async (
    docId: number,
    gen: number,
    box: PageBox,
    slot: PageSlot,
  ): Promise<void> => {
    if (!slot.textLayer || slot.textLoadedForZoom === layout.zoom) {
      return;
    }
    slot.textLoadedForZoom = layout.zoom;
    try {
      const worker = await ensureClient();
      const runs = await worker.textRuns(docId, box.index);
      if (destroyed || gen !== renderGeneration || activeDocId !== docId) {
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
      if (!destroyed && gen === renderGeneration) {
        reportError(err);
      }
    }
  };

  const updateViewport = (): void => {
    if (destroyed || activeDocId === null || layout.pages.length === 0) {
      return;
    }
    const docId = activeDocId;
    const gen = renderGeneration;
    const scrollTop = scroller.scrollTop;
    const scrollLeft = scroller.scrollLeft;
    const vw = scroller.clientWidth || container.clientWidth || 800;
    const vh = scroller.clientHeight || container.clientHeight || 600;
    const dpr =
      typeof window !== "undefined" && window.devicePixelRatio > 0
        ? Math.min(3, window.devicePixelRatio)
        : 1;

    const nextPage = computeCurrentPage(layout, scrollTop, vh);
    if (nextPage !== currentPage) {
      currentPage = nextPage;
      options.onPageChange?.(currentPage, layout.pages.length);
    }

    const visible = computeVisiblePages(layout, scrollTop, vh, overscanPx);
    if (!visible) {
      return;
    }

    // Unmount page slots far outside the overscan window.
    for (const [pageIdx, slot] of pageSlots) {
      if (pageIdx < visible.first || pageIdx > visible.last) {
        slot.root.remove();
        pageSlots.delete(pageIdx);
      }
    }

    const viewTop = scrollTop - overscanPx;
    const viewBottom = scrollTop + vh + overscanPx;
    const viewLeft = scrollLeft - tileSize;
    const viewRight = scrollLeft + vw + tileSize;

    for (let i = visible.first; i <= visible.last; i += 1) {
      const box = layout.pages[i]!;
      const slot = ensurePageSlot(box);
      const tiles = computeVisibleTiles(
        box,
        layout.zoom,
        dpr,
        tileSize,
        viewTop,
        viewBottom,
        viewLeft,
        viewRight,
      );
      for (const tile of tiles) {
        if (tileCache.get(tile.key) === undefined) {
          void renderTile(docId, gen, slot, tile);
        }
      }
      if (enableTextLayer) {
        void populateTextLayer(docId, gen, box, slot);
      }
    }
  };

  const scheduleUpdate = (): void => {
    if (destroyed || scheduledFrame !== null) {
      return;
    }
    if (typeof requestAnimationFrame === "function") {
      scheduledFrame = requestAnimationFrame(() => {
        scheduledFrame = null;
        updateViewport();
      });
    } else {
      updateViewport();
    }
  };

  const rebuildLayout = (preserveScrollRatio: boolean): void => {
    const prevHeight = layout.totalHeight;
    const scrollRatio =
      preserveScrollRatio && prevHeight > 0
        ? scroller.scrollTop / prevHeight
        : 0;
    effectiveZoom = resolveZoom();
    const vw = scroller.clientWidth || container.clientWidth || 800;
    layout = computePageLayout(
      pageSizes,
      effectiveZoom,
      pageGap,
      padding,
      vw,
    );
    stage.style.width = `${layout.totalWidth}px`;
    stage.style.height = `${layout.totalHeight}px`;
    clearSlotsAndTiles();
    if (preserveScrollRatio && layout.totalHeight > 0) {
      scroller.scrollTop = scrollRatio * layout.totalHeight;
    }
    scheduleUpdate();
  };

  const onScroll = (): void => {
    scheduleUpdate();
  };
  scroller.addEventListener("scroll", onScroll, { passive: true });

  let resizeObserver: ResizeObserver | null = null;
  if (typeof ResizeObserver === "function") {
    resizeObserver = new ResizeObserver(() => {
      if (zoomSetting === "fit-width" || zoomSetting === "fit-page") {
        rebuildLayout(true);
      } else {
        scheduleUpdate();
      }
    });
    resizeObserver.observe(scroller);
  }

  const closeCurrent = async (): Promise<void> => {
    clearSlotsAndTiles();
    pageSizes = [];
    outline = [];
    currentPage = 0;
    layout = { pages: [], totalHeight: 0, totalWidth: 0, zoom: effectiveZoom };
    stage.style.height = "0px";
    if (activeDocId !== null && client !== null) {
      const id = activeDocId;
      activeDocId = null;
      await client.closeDocx(id);
    }
  };

  const viewer: DocxViewer = {
    async open(
      source: ViewerSource,
      openOptions?: OpenOptions,
    ): Promise<LoadedDocumentInfo> {
      if (destroyed) {
        throw new Error("viewer has been destroyed");
      }
      await closeCurrent();
      const worker = await ensureClient();
      const fetcher = await resolveDefaultFontFetcher(options.fontFetcher);
      const mergedOptions: OpenOptions = {};
      const target = openOptions?.target ?? options.target;
      const limits = openOptions?.limits ?? options.limits;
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
          fontCache,
          fetcher,
          mergedOptions,
        );

      if (destroyed) {
        await worker.closeDocx(info.id);
        throw new Error("viewer was destroyed while opening document");
      }

      activeDocId = info.id;
      pageSizes = info.pageSizes;
      outline = info.outline;
      currentPage = 0;
      scroller.scrollTop = 0;
      scroller.scrollLeft = 0;
      rebuildLayout(false);

      const loaded: LoadedDocumentInfo = {
        pageCount: info.pageCount,
        pageSizes: info.pageSizes,
        outline: info.outline,
        warnings: info.warnings,
        loadedFonts: fontCache.loadedFamilies(),
      };
      options.onLoad?.(loaded);
      options.onPageChange?.(0, info.pageCount);
      return loaded;
    },

    async close(): Promise<void> {
      await closeCurrent();
    },

    setZoom(zoom: ZoomSetting): void {
      zoomSetting = zoom;
      if (pageSizes.length > 0) {
        rebuildLayout(true);
      } else if (typeof zoom === "number") {
        effectiveZoom = Math.min(maxZoom, Math.max(minZoom, zoom));
      }
    },

    getZoom(): number {
      return effectiveZoom;
    },

    goToPage(page: number, behavior: ScrollBehavior = "auto"): void {
      const clamped = Math.max(0, Math.min(layout.pages.length - 1, Math.floor(page)));
      const box = layout.pages[clamped];
      if (!box) {
        return;
      }
      scroller.scrollTo({
        top: Math.max(0, box.top - padding),
        behavior,
      });
    },

    getCurrentPage(): number {
      return currentPage;
    },

    getPageCount(): number {
      return pageSizes.length;
    },

    getOutline(): OutlineEntry[] {
      return [...outline];
    },

    async exportPdf(): Promise<Blob> {
      if (activeDocId === null) {
        throw new Error("no document is open");
      }
      const worker = await ensureClient();
      return worker.writePdfBlob(activeDocId);
    },

    async destroy(): Promise<void> {
      if (destroyed) {
        return;
      }
      destroyed = true;
      if (scheduledFrame !== null && typeof cancelAnimationFrame === "function") {
        cancelAnimationFrame(scheduledFrame);
        scheduledFrame = null;
      }
      scroller.removeEventListener("scroll", onScroll);
      resizeObserver?.disconnect();
      resizeObserver = null;
      clearSlotsAndTiles();
      scroller.remove();
      if (client !== null) {
        const current = client;
        client = null;
        clientInitPromise = null;
        activeDocId = null;
        await current.dispose();
      }
    },

    async [Symbol.asyncDispose](): Promise<void> {
      await viewer.destroy();
    },
  };

  return viewer;
}
