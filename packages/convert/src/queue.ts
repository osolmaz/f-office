import { detectDeviceProfile } from "./device.js";
import {
  checkBrowserSupport,
  classifyFileHeader,
  classifyRuntimeError,
} from "./errors.js";
import { allocateUniqueOutputPath } from "./filenames.js";
import { savePdfsToDirectory } from "./folder-save.js";
import { COMMON_PRELOAD_FAMILIES, createFontCache } from "./fonts.js";
import { ConversionWorkerPool, DEFAULT_TIMEOUT_MS } from "./pool.js";
import type {
  BatchConverter,
  BatchConverterOptions,
  BatchSummary,
  ConversionError,
  ConversionInput,
  ConversionItem,
  ConverterSnapshot,
  FolderSaveResult,
  FontCache,
  ZipBuildOptions,
} from "./types.js";
import { buildPdfZipBlob, createPdfZipStream } from "./zip.js";

interface InternalEntry {
  item: ConversionItem;
  file: Blob;
  abortController: AbortController | null;
}

function summarize(items: readonly ConversionItem[]): BatchSummary {
  let queued = 0;
  let active = 0;
  let done = 0;
  let failed = 0;
  let cancelled = 0;
  let downloadable = 0;

  for (const item of items) {
    switch (item.stage) {
      case "queued":
        queued += 1;
        break;
      case "reading":
      case "fonts":
      case "laying-out":
      case "writing":
        active += 1;
        break;
      case "done":
        done += 1;
        if (item.pdfBlob !== null) {
          downloadable += 1;
        }
        break;
      case "failed":
        failed += 1;
        break;
      case "cancelled":
        cancelled += 1;
        break;
    }
  }

  return {
    total: items.length,
    queued,
    active,
    done,
    failed,
    cancelled,
    downloadable,
  };
}

function extractWebkitRelativePath(file: Blob): string | null {
  if (!(file instanceof File)) {
    return null;
  }
  const rel = (file as File & { webkitRelativePath?: unknown })
    .webkitRelativePath;
  return typeof rel === "string" && rel.length > 0 ? rel : null;
}

function normalizeInput(input: File | ConversionInput): {
  file: Blob;
  name: string;
  relativePath: string | null;
} {
  if ("file" in input) {
    const file = input.file;
    const inferredName =
      input.name ??
      (file instanceof File && file.name ? file.name : "document.docx");
    const rel =
      input.relativePath !== undefined
        ? input.relativePath
        : extractWebkitRelativePath(file);
    return { file, name: inferredName, relativePath: rel };
  }

  return {
    file: input,
    name: input.name || "document.docx",
    relativePath: extractWebkitRelativePath(input),
  };
}

/**
 * Creates a framework-agnostic batch Word-to-PDF converter managing an ordered queue,
 * device-aware Web Worker pool, persistent Cache Storage font cache, cancellation,
 * memory cleanup, streaming ZIP export, and Chromium folder save.
 *
 * Compatible with React 19 `useSyncExternalStore(converter.subscribe, converter.getSnapshot)`,
 * Zustand, or vanilla DOM listeners.
 */
export function createBatchConverter(
  options: BatchConverterOptions = {},
): BatchConverter {
  const device = detectDeviceProfile(undefined, options.limits);
  const nowFn = options.now ?? Date.now;
  const poolSize = Math.max(1, options.poolSize ?? device.poolSize);
  const timeoutMs = options.timeoutMs ?? DEFAULT_TIMEOUT_MS;
  const target = options.target ?? "word-win";
  const limits = options.limits ?? device.limits;
  const recycleAboveBytes =
    options.recycleAboveBytes ?? device.recycleAboveBytes;
  const recycleAfterEveryFile =
    options.recycleAfterEveryFile ?? device.recycleAfterEveryFile;

  const fontCache: FontCache | null =
    options.fontCache !== undefined
      ? options.fontCache
      : createFontCache({
          ...(options.fontBaseUrl !== undefined
            ? { baseUrl: options.fontBaseUrl }
            : {}),
          ...(options.fontCacheName !== undefined
            ? { cacheName: options.fontCacheName }
            : {}),
          ...(options.verifyFontSha256 !== undefined
            ? { verifySha256: options.verifyFontSha256 }
            : {}),
        });

  const listeners = new Set<() => void>();
  const entries: InternalEntry[] = [];
  const entryMap = new Map<string, InternalEntry>();
  const usedPathsLower = new Set<string>();
  let nextSeq = 1;
  let engineReady = false;
  let disposed = false;

  let cachedSnapshot: ConverterSnapshot = {
    items: [],
    summary: summarize([]),
    poolSize,
    engineReady,
  };

  const emit = (): void => {
    const items = entries.map((e) => e.item);
    cachedSnapshot = {
      items,
      summary: summarize(items),
      poolSize,
      engineReady,
    };
    for (const listener of listeners) {
      listener();
    }
  };

  const pool = new ConversionWorkerPool({
    poolSize,
    target,
    limits,
    timeoutMs,
    recycleAboveBytes,
    recycleAfterEveryFile,
    ...(options.wasmSource !== undefined
      ? { wasmSource: options.wasmSource }
      : {}),
    fontCache,
    ...(options.spawnWorker !== undefined
      ? { spawnWorker: options.spawnWorker }
      : {}),
    onEngineReady: () => {
      if (!engineReady) {
        engineReady = true;
        emit();
      }
    },
  });

  const updateItem = (
    id: string,
    patch: Partial<ConversionItem>,
  ): ConversionItem | null => {
    const entry = entryMap.get(id);
    if (!entry) {
      return null;
    }
    const nextProgress =
      patch.progress !== undefined
        ? Math.max(entry.item.progress, Math.min(1, patch.progress))
        : entry.item.progress;
    entry.item = {
      ...entry.item,
      ...patch,
      progress:
        patch.stage === "queued"
          ? 0
          : patch.stage === "done"
            ? 1
            : nextProgress,
    };
    emit();
    return entry.item;
  };

  const failItem = (id: string, error: ConversionError): void => {
    const entry = entryMap.get(id);
    if (!entry) {
      return;
    }
    const finishedAt = nowFn();
    const durationMs =
      entry.item.startedAt !== null
        ? Math.max(0, finishedAt - entry.item.startedAt)
        : 0;
    entry.abortController = null;
    updateItem(id, {
      stage: error.kind === "cancelled" ? "cancelled" : "failed",
      error,
      pdfBlob: null,
      finishedAt,
      durationMs,
    });
  };

  const startConversion = (entry: InternalEntry): void => {
    if (disposed) {
      return;
    }
    const id = entry.item.id;
    const controller = new AbortController();
    entry.abortController = controller;

    void (async () => {
      const startedAt = nowFn();
      updateItem(id, {
        stage: "reading",
        progress: 0.05,
        error: null,
        startedAt,
        finishedAt: null,
        durationMs: null,
      });

      const isStale = (): boolean =>
        controller.signal.aborted || !entryMap.has(id);

      const supportError = options.spawnWorker ? null : checkBrowserSupport();
      if (supportError) {
        failItem(id, supportError);
        return;
      }

      if (isStale()) {
        return;
      }

      const headerError = await classifyFileHeader(
        entry.file,
        entry.item.inputName,
      );
      if (isStale()) {
        return;
      }
      if (headerError) {
        failItem(id, headerError);
        return;
      }

      try {
        const result = await pool.convertFile(
          entry.file,
          entry.item.inputName,
          controller.signal,
          (progressUpdate) => {
            if (!isStale()) {
              updateItem(id, {
                stage: progressUpdate.stage,
                progress: progressUpdate.progress,
                ...(progressUpdate.pageCount !== undefined
                  ? { pageCount: progressUpdate.pageCount }
                  : {}),
              });
            }
          },
        );

        if (isStale()) {
          return;
        }

        const finishedAt = nowFn();
        entry.abortController = null;
        updateItem(id, {
          stage: "done",
          progress: 1,
          pageCount: result.pageCount,
          outputBytes: result.outputBytes,
          pdfBlob: result.pdfBlob,
          warnings: result.warnings,
          hasFontSubstitution: result.hasFontSubstitution,
          error: null,
          finishedAt,
          durationMs: Math.max(0, finishedAt - startedAt),
        });
      } catch (err: unknown) {
        if (!entryMap.has(id)) {
          return;
        }
        const classified = classifyRuntimeError(err, entry.item.inputName);
        failItem(id, classified);
      }
    })();
  };

  return {
    subscribe(listener) {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },

    getSnapshot() {
      return cachedSnapshot;
    },

    addFiles(inputs) {
      if (disposed) {
        return [];
      }
      const added: InternalEntry[] = [];
      for (const raw of inputs) {
        const { file, name, relativePath } = normalizeInput(raw);
        const { outputName, outputPath } = allocateUniqueOutputPath(
          name,
          relativePath,
          usedPathsLower,
        );
        const id = `conv-${nextSeq++}`;
        const item: ConversionItem = {
          id,
          inputName: name,
          relativePath,
          outputName,
          outputPath,
          inputBytes: file.size,
          stage: "queued",
          progress: 0,
          pageCount: null,
          outputBytes: null,
          pdfBlob: null,
          warnings: [],
          hasFontSubstitution: false,
          error: null,
          startedAt: null,
          finishedAt: null,
          durationMs: null,
        };
        const entry: InternalEntry = {
          item,
          file,
          abortController: null,
        };
        entries.push(entry);
        entryMap.set(id, entry);
        added.push(entry);
      }

      if (added.length > 0) {
        emit();
        for (const entry of added) {
          startConversion(entry);
        }
      }

      return added.map((e) => e.item);
    },

    retry(id) {
      const entry = entryMap.get(id);
      if (!entry || disposed) {
        return false;
      }
      if (entry.item.stage !== "failed" && entry.item.stage !== "cancelled") {
        return false;
      }
      if (entry.item.error && !entry.item.error.retryable) {
        return false;
      }
      updateItem(id, {
        stage: "queued",
        progress: 0,
        error: null,
        pdfBlob: null,
        pageCount: null,
        outputBytes: null,
        warnings: [],
        hasFontSubstitution: false,
        startedAt: null,
        finishedAt: null,
        durationMs: null,
      });
      startConversion(entry);
      return true;
    },

    cancel(id) {
      const entry = entryMap.get(id);
      if (!entry) {
        return;
      }
      if (
        entry.item.stage === "done" ||
        entry.item.stage === "failed" ||
        entry.item.stage === "cancelled"
      ) {
        return;
      }
      entry.abortController?.abort();
      entry.abortController = null;
      failItem(id, {
        kind: "cancelled",
        message: "Conversion was cancelled.",
        retryable: true,
      });
    },

    remove(id) {
      const entry = entryMap.get(id);
      if (!entry) {
        return;
      }
      entry.abortController?.abort();
      entry.abortController = null;
      entryMap.delete(id);
      usedPathsLower.delete(entry.item.outputPath.toLowerCase());
      const index = entries.indexOf(entry);
      if (index >= 0) {
        entries.splice(index, 1);
      }
      // Explicitly drop references to Blob memory.
      entry.item = { ...entry.item, pdfBlob: null };
      emit();
    },

    clear() {
      for (const entry of entries) {
        entry.abortController?.abort();
        entry.abortController = null;
        entry.item = { ...entry.item, pdfBlob: null };
      }
      entries.length = 0;
      entryMap.clear();
      usedPathsLower.clear();
      emit();
    },

    async prewarm(prewarmOpts?: { force?: boolean }) {
      if (disposed) {
        return;
      }
      if (!prewarmOpts?.force && device.saveData) {
        return;
      }
      const preload =
        options.preloadCommonFonts !== false && fontCache !== null
          ? fontCache
              .preloadCommon(COMMON_PRELOAD_FAMILIES, prewarmOpts)
              .catch(() => [])
          : Promise.resolve([]);
      const faces = await preload;
      await pool.prewarm(faces);
    },

    buildZip(zipOptions?: ZipBuildOptions) {
      return buildPdfZipBlob(cachedSnapshot.items, zipOptions);
    },

    streamZip(zipOptions?: ZipBuildOptions) {
      return createPdfZipStream(cachedSnapshot.items, zipOptions);
    },

    saveToDirectory(
      dirHandle: FileSystemDirectoryHandle,
    ): Promise<FolderSaveResult> {
      return savePdfsToDirectory(dirHandle, cachedSnapshot.items);
    },

    async dispose() {
      disposed = true;
      for (const entry of entries) {
        entry.abortController?.abort();
        entry.abortController = null;
        entry.item = { ...entry.item, pdfBlob: null };
      }
      entries.length = 0;
      entryMap.clear();
      usedPathsLower.clear();
      await pool.dispose();
      emit();
    },
  };
}
