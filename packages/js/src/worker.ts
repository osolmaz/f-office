import { Document, init, Renderer, wasmMemoryBytes } from "./index.js";
import type {
  FontNeed,
  OpenOptions,
  OutlineEntry,
  PageSizePoints,
  PixelRegion,
  RenderedPageData,
  TargetId,
  TextRun,
  WasmInitSource,
} from "./types.js";

type WorkerPayload =
  | { op: "init"; source?: WasmInitSource }
  | { op: "addFont"; data: Uint8Array }
  | { op: "addArtPictures"; data: Uint8Array }
  | { op: "fontsNeeded"; docx: Uint8Array; target?: TargetId }
  | { op: "targets" }
  | { op: "openDocx"; docx: Uint8Array; options?: OpenOptions }
  | { op: "closeDocx"; docId: number }
  | { op: "renderPage"; docId: number; page: number; dpi: number }
  | {
      op: "renderRegion";
      docId: number;
      page: number;
      region: PixelRegion;
      dpi: number;
    }
  | { op: "writePdf"; docId: number }
  | { op: "textRuns"; docId: number; page: number }
  | { op: "memoryBytes" }
  | { op: "dispose" };

type WorkerRequest = WorkerPayload & { id: number };

type WorkerResponse =
  | { id: number; ok: true; value: unknown }
  | { id: number; ok: false; error: string };

/** Metadata returned when a document is opened inside the worker. */
export interface WorkerDocumentInfo {
  id: number;
  pageCount: number;
  pageSizes: PageSizePoints[];
  outline: OutlineEntry[];
  warnings: string[];
  fontNeeds: FontNeed[];
}

/** Async client communicating with an F-Office Web Worker. */
export interface WorkerRendererClient {
  init(source?: WasmInitSource): Promise<void>;
  targets(): Promise<TargetId[]>;
  fontsNeeded(docx: Uint8Array, target?: TargetId): Promise<FontNeed[]>;
  addFont(data: Uint8Array): Promise<number>;
  addArtPictures(data: Uint8Array): Promise<number>;
  openDocx(docx: Uint8Array, options?: OpenOptions): Promise<WorkerDocumentInfo>;
  renderPage(docId: number, page: number, dpi: number): Promise<RenderedPageData>;
  renderRegion(
    docId: number,
    page: number,
    region: PixelRegion,
    dpi: number,
  ): Promise<RenderedPageData>;
  writePdf(docId: number): Promise<Uint8Array>;
  textRuns(docId: number, page: number): Promise<TextRun[]>;
  memoryBytes(): Promise<number>;
  closeDocx(docId: number): Promise<void>;
  dispose(): Promise<void>;
}

/** Options for automatic Web Worker memory reclamation on mobile/constrained browsers. */
export interface RecyclableWorkerOptions {
  /**
   * Reclaim WebAssembly linear memory by recycling the Worker whenever the last open document
   * is closed and WASM linear memory has grown past this threshold (bytes).
   * Defaults to `128 * 1024 * 1024` (128 MiB).
   */
  recycleAboveBytes?: number;
  /** Optional hook invoked after a worker recycle to re-register fonts on the fresh worker. */
  onRecycled?: (client: WorkerRendererClient) => Promise<void>;
}

/** Wraps a dedicated Web Worker running `@f-office/wasm/worker` in a typed async API. */
export function createWorkerRenderer(worker: Worker): WorkerRendererClient {
  let nextId = 1;
  const pending = new Map<
    number,
    { resolve: (value: unknown) => void; reject: (err: Error) => void }
  >();

  worker.addEventListener("message", (event: MessageEvent<WorkerResponse>) => {
    const msg = event.data;
    const entry = pending.get(msg.id);
    if (!entry) {
      return;
    }
    pending.delete(msg.id);
    if (msg.ok) {
      entry.resolve(msg.value);
    } else {
      entry.reject(new Error(msg.error));
    }
  });

  const call = <T>(
    payload: WorkerPayload,
    transfer?: Transferable[],
  ): Promise<T> => {
    const id = nextId++;
    return new Promise<T>((resolve, reject) => {
      pending.set(id, {
        resolve: (value) => resolve(value as T),
        reject,
      });
      const message = { id, ...payload } as WorkerRequest;
      if (transfer && transfer.length > 0) {
        worker.postMessage(message, transfer);
      } else {
        worker.postMessage(message);
      }
    });
  };

  return {
    init: (source) =>
      call<void>(source === undefined ? { op: "init" } : { op: "init", source }),
    targets: () => call<TargetId[]>({ op: "targets" }),
    fontsNeeded: (docx, target) =>
      call<FontNeed[]>(
        target === undefined
          ? { op: "fontsNeeded", docx }
          : { op: "fontsNeeded", docx, target },
      ),
    addFont: (data) => call<number>({ op: "addFont", data }),
    addArtPictures: (data) => call<number>({ op: "addArtPictures", data }),
    openDocx: (docx, options) =>
      call<WorkerDocumentInfo>(
        options === undefined
          ? { op: "openDocx", docx }
          : { op: "openDocx", docx, options },
      ),
    renderPage: (docId, page, dpi) =>
      call<RenderedPageData>({ op: "renderPage", docId, page, dpi }),
    renderRegion: (docId, page, region, dpi) =>
      call<RenderedPageData>({ op: "renderRegion", docId, page, region, dpi }),
    writePdf: (docId) => call<Uint8Array>({ op: "writePdf", docId }),
    textRuns: (docId, page) => call<TextRun[]>({ op: "textRuns", docId, page }),
    memoryBytes: () => call<number>({ op: "memoryBytes" }),
    closeDocx: (docId) => call<void>({ op: "closeDocx", docId }),
    dispose: () => call<void>({ op: "dispose" }),
  };
}

/**
 * Wraps a worker factory (`() => new Worker(...)`) so that WebAssembly linear memory—which
 * can grow but never shrink—is transparently returned to the OS by recycling the worker when
 * all open documents are closed and memory exceeds `recycleAboveBytes` (default 128 MiB).
 */
export function createRecyclableWorkerRenderer(
  spawnWorker: () => Worker,
  options: RecyclableWorkerOptions = {},
): WorkerRendererClient {
  const recycleAboveBytes = options.recycleAboveBytes ?? 128 * 1024 * 1024;
  let worker = spawnWorker();
  let inner = createWorkerRenderer(worker);
  let lastInitSource: WasmInitSource | undefined;
  let initialized = false;
  const openDocs = new Set<number>();

  const recycleIfNeeded = async (): Promise<void> => {
    if (openDocs.size > 0 || !initialized) {
      return;
    }
    const bytes = await inner.memoryBytes();
    if (bytes <= recycleAboveBytes) {
      return;
    }
    worker.terminate();
    worker = spawnWorker();
    inner = createWorkerRenderer(worker);
    await inner.init(lastInitSource);
    if (options.onRecycled) {
      await options.onRecycled(inner);
    }
  };

  return {
    init: async (source) => {
      lastInitSource = source;
      initialized = true;
      await inner.init(source);
    },
    targets: () => inner.targets(),
    fontsNeeded: (docx, target) => inner.fontsNeeded(docx, target),
    addFont: (data) => inner.addFont(data),
    addArtPictures: (data) => inner.addArtPictures(data),
    openDocx: async (docx, openOpts) => {
      const info = await inner.openDocx(docx, openOpts);
      openDocs.add(info.id);
      return info;
    },
    renderPage: (docId, page, dpi) => inner.renderPage(docId, page, dpi),
    renderRegion: (docId, page, region, dpi) =>
      inner.renderRegion(docId, page, region, dpi),
    writePdf: (docId) => inner.writePdf(docId),
    textRuns: (docId, page) => inner.textRuns(docId, page),
    memoryBytes: () => inner.memoryBytes(),
    closeDocx: async (docId) => {
      openDocs.delete(docId);
      await inner.closeDocx(docId);
      await recycleIfNeeded();
    },
    dispose: async () => {
      openDocs.clear();
      await inner.dispose();
      worker.terminate();
    },
  };
}

// Worker-side entrypoint when loaded directly as a module Web Worker.
if (
  typeof self !== "undefined" &&
  typeof (self as unknown as DedicatedWorkerGlobalScope).postMessage === "function" &&
  typeof window === "undefined"
) {
  const scope = self as unknown as DedicatedWorkerGlobalScope;
  let renderer: Renderer | null = null;
  let nextDocId = 1;
  const docs = new Map<number, Document>();

  const requireRenderer = (): Renderer => {
    if (renderer === null) {
      renderer = new Renderer();
    }
    return renderer;
  };

  const requireDoc = (docId: number): Document => {
    const doc = docs.get(docId);
    if (!doc) {
      throw new Error(`document ${docId} is not open`);
    }
    return doc;
  };

  scope.addEventListener("message", async (event: MessageEvent<WorkerRequest>) => {
    const req = event.data;
    try {
      let value: unknown;
      let transfer: Transferable[] = [];
      switch (req.op) {
        case "init":
          await init(req.source);
          requireRenderer();
          value = undefined;
          break;
        case "targets":
          value = Renderer.targets();
          break;
        case "fontsNeeded":
          value = Renderer.fontsNeeded(req.docx, req.target);
          break;
        case "addFont":
          value = requireRenderer().addFont(req.data);
          break;
        case "addArtPictures":
          value = requireRenderer().addArtPictures(req.data);
          break;
        case "openDocx": {
          const doc = requireRenderer().openDocx(req.docx, req.options);
          const id = nextDocId++;
          docs.set(id, doc);
          value = {
            id,
            pageCount: doc.pageCount(),
            pageSizes: doc.pageSizes(),
            outline: doc.outline(),
            warnings: doc.warnings(),
            fontNeeds: doc.fontNeeds(),
          } satisfies WorkerDocumentInfo;
          break;
        }
        case "renderPage": {
          const page = requireDoc(req.docId).renderPage(req.page, req.dpi);
          try {
            const pixels = page.pixels;
            value = {
              width: page.width,
              height: page.height,
              pixels,
              warnings: page.warnings(),
            } satisfies RenderedPageData;
            transfer = [pixels.buffer];
          } finally {
            page.free();
          }
          break;
        }
        case "renderRegion": {
          const page = requireDoc(req.docId).renderRegion(
            req.page,
            req.region,
            req.dpi,
          );
          try {
            const pixels = page.pixels;
            value = {
              width: page.width,
              height: page.height,
              pixels,
              warnings: page.warnings(),
            } satisfies RenderedPageData;
            transfer = [pixels.buffer];
          } finally {
            page.free();
          }
          break;
        }
        case "memoryBytes":
          value = wasmMemoryBytes();
          break;
        case "writePdf": {
          const pdf = requireDoc(req.docId).writePdf();
          value = pdf;
          transfer = [pdf.buffer];
          break;
        }
        case "textRuns":
          value = requireDoc(req.docId).textRuns(req.page);
          break;
        case "closeDocx": {
          const doc = docs.get(req.docId);
          if (doc) {
            docs.delete(req.docId);
            doc.free();
          }
          value = undefined;
          break;
        }
        case "dispose":
          for (const doc of docs.values()) {
            doc.free();
          }
          docs.clear();
          if (renderer) {
            renderer.free();
            renderer = null;
          }
          value = undefined;
          break;
      }
      scope.postMessage({ id: req.id, ok: true, value } satisfies WorkerResponse, transfer);
    } catch (err) {
      const error = err instanceof Error ? err.message : String(err);
      scope.postMessage({ id: req.id, ok: false, error } satisfies WorkerResponse);
    }
  });
}
