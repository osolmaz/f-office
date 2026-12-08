import type {
  FontNeed,
  LimitProfile,
  TargetId,
  WasmInitSource,
} from "@f-office/core";
import { z } from "zod";

/** Ordered lifecycle stages for one queued Word-to-PDF conversion item. */
export const CONVERSION_STAGES = [
  "queued",
  "reading",
  "fonts",
  "laying-out",
  "writing",
  "done",
  "failed",
  "cancelled",
] as const;

export type ConversionStage = (typeof CONVERSION_STAGES)[number];

/** Exhaustive list of typed failure classifications for localized UI error rendering. */
export const CONVERSION_ERROR_KINDS = [
  "old-doc",
  "password-protected",
  "unsupported-format",
  "damaged",
  "too-large",
  "out-of-memory",
  "timeout",
  "unsupported-browser",
  "cancelled",
  "unknown",
] as const;

/** Typed classification schema for conversion failures. */
export const conversionErrorKindSchema = z.enum(CONVERSION_ERROR_KINDS);

export type ConversionErrorKind = z.infer<typeof conversionErrorKindSchema>;

/** Structured, validated failure payload attached to a failed conversion item. */
export const conversionErrorSchema = z.object({
  kind: conversionErrorKindSchema,
  message: z.string().min(1),
  retryable: z.boolean(),
  detail: z.string().optional(),
});

export type ConversionError = z.infer<typeof conversionErrorSchema>;

/** Structured engine warning surfaced on a completed conversion row. */
export interface ConversionWarning {
  readonly code: "font-substituted" | "missing-glyph" | "other";
  readonly message: string;
}

/** Input accepted by `BatchConverter.addFiles()`. */
export interface ConversionInput {
  readonly file: File | Blob;
  /** File name override (defaults to `file.name` for `File`, or `"document.docx"` for `Blob`). */
  readonly name?: string;
  /** Optional relative folder path (e.g. `"Q4/reports/summary.docx"`) preserved in ZIP/folder export. */
  readonly relativePath?: string | null;
}

/** Snapshot of one document row in the batch conversion queue. */
export interface ConversionItem {
  readonly id: string;
  readonly inputName: string;
  readonly relativePath: string | null;
  /** Sanitized collision-free output filename (e.g. `"report (2).pdf"`). */
  readonly outputName: string;
  /** Sanitized collision-free relative output path inside ZIP/folder (e.g. `"Q4/report.pdf"`). */
  readonly outputPath: string;
  readonly inputBytes: number;
  readonly stage: ConversionStage;
  /** Monotonic progress fraction in `[0, 1]`. */
  readonly progress: number;
  readonly pageCount: number | null;
  readonly outputBytes: number | null;
  readonly pdfBlob: Blob | null;
  readonly warnings: readonly ConversionWarning[];
  readonly hasFontSubstitution: boolean;
  readonly error: ConversionError | null;
  readonly startedAt: number | null;
  readonly finishedAt: number | null;
  readonly durationMs: number | null;
}

/** Aggregate counts across all rows in the batch queue. */
export interface BatchSummary {
  readonly total: number;
  readonly queued: number;
  readonly active: number;
  readonly done: number;
  readonly failed: number;
  readonly cancelled: number;
  readonly downloadable: number;
}

/** Immutable snapshot returned by `BatchConverter.getSnapshot()`. */
export interface ConverterSnapshot {
  readonly items: readonly ConversionItem[];
  readonly summary: BatchSummary;
  readonly poolSize: number;
  readonly engineReady: boolean;
}

/** Device hardware profile used to pick worker concurrency and memory limits. */
export interface DeviceProfile {
  readonly isMobile: boolean;
  readonly hardwareConcurrency: number;
  readonly deviceMemoryGiB: number | null;
  readonly poolSize: number;
  readonly limits: LimitProfile;
  readonly recycleAboveBytes: number;
  readonly recycleAfterEveryFile: boolean;
  readonly saveData: boolean;
}

/** One resolved font face ready to register on an F-Office worker renderer. */
export interface CachedFontFace {
  readonly key: string;
  readonly family: string;
  readonly filename: string;
  readonly bytes: Uint8Array;
}

/** Persistent font cache interface consumed by the conversion worker pool. */
export interface FontCache {
  readonly baseUrl: string;
  readonly cacheName: string;
  resolveNeeds(needs: readonly FontNeed[]): Promise<CachedFontFace[]>;
  preloadCommon(
    families?: readonly string[],
    options?: { force?: boolean },
  ): Promise<CachedFontFace[]>;
  clear(): Promise<void>;
}

/** Options for `createFontCache()`. */
export interface FontCacheOptions {
  /** Base URL hosting `catalog.json` and `<slug>/files/<filename>`. Defaults to Compatifont CDN. */
  readonly baseUrl?: string;
  /** Versioned Cache Storage bucket name. Defaults to `"f-office-compatifont-v1"`. */
  readonly cacheName?: string;
  /** Verify SHA-256 checksums from `catalog.json` on network fetches. */
  readonly verifySha256?: boolean;
  /** Custom `fetch` implementation (for tests or custom headers). */
  readonly fetchImpl?: typeof fetch;
  /** Custom Cache Storage implementation (defaults to `globalThis.caches` when available). */
  readonly cacheStorage?: CacheStorage | null;
}

/** Options for building a ZIP archive from completed conversion items. */
export interface ZipBuildOptions {
  /** Override the ZIP filename returned alongside metadata helpers. */
  readonly filename?: string;
  /** Optional explicit timestamp for deterministic ZIP entry timestamps in tests. */
  readonly lastModified?: Date;
}

/** Result of writing converted PDFs directly into a chosen directory (Chromium File System Access). */
export interface FolderSaveResult {
  readonly written: number;
  readonly paths: readonly string[];
}

/** Options for `createBatchConverter()`. */
export interface BatchConverterOptions {
  /** Factory that spawns a fresh module Web Worker running `@f-office/core/worker`. */
  readonly spawnWorker?: () => Worker;
  /** Optional explicit WASM URL, bytes, or precompiled `WebAssembly.Module`. */
  readonly wasmSource?: WasmInitSource;
  /** Self-hosted or CDN base URL for Compatifont `catalog.json` + `.ttf` files. */
  readonly fontBaseUrl?: string;
  /** Versioned Cache Storage bucket name for fonts. */
  readonly fontCacheName?: string;
  /** Pre-built custom `FontCache` (overrides `fontBaseUrl`/`fontCacheName`). */
  readonly fontCache?: FontCache | null;
  /** Whether `prewarm()` also preloads common font families (Calibri, Arial, TNR, Cambria, Aptos). */
  readonly preloadCommonFonts?: boolean;
  /** Verify font SHA-256 digests on network fetch. */
  readonly verifyFontSha256?: boolean;
  /** Word layout target. Defaults to `"word-win"`. */
  readonly target?: TargetId;
  /** Resource limit profile. Defaults to `"mobile"` everywhere in v1 for safe 32-bit WASM headroom. */
  readonly limits?: LimitProfile;
  /** Override device-detected worker pool concurrency. */
  readonly poolSize?: number;
  /** Per-file conversion timeout in milliseconds. Defaults to `120_000` (120 s). */
  readonly timeoutMs?: number;
  /** Recycle a worker once WASM linear memory exceeds this byte count after closing a doc. */
  readonly recycleAboveBytes?: number;
  /** Force worker recycle after every single file (defaults to `true` on mobile devices). */
  readonly recycleAfterEveryFile?: boolean;
  /** Optional custom clock for deterministic tests. */
  readonly now?: () => number;
}

/** Observable batch Word-to-PDF converter controller. */
export interface BatchConverter {
  subscribe(listener: () => void): () => void;
  getSnapshot(): ConverterSnapshot;
  addFiles(inputs: Iterable<File | ConversionInput>): ConversionItem[];
  retry(id: string): boolean;
  cancel(id: string): void;
  remove(id: string): void;
  clear(): void;
  prewarm(options?: { force?: boolean }): Promise<void>;
  buildZip(options?: ZipBuildOptions): Promise<Blob>;
  streamZip(options?: ZipBuildOptions): ReadableStream<Uint8Array>;
  saveToDirectory(
    dirHandle: FileSystemDirectoryHandle,
  ): Promise<FolderSaveResult>;
  dispose(): Promise<void>;
}
