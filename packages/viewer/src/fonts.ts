import type { FontFetcher, FontNeed, OpenOptions, TargetId } from "@f-office/wasm";
import type { WorkerDocumentInfo, WorkerRendererClient } from "@f-office/wasm/worker";
import type { ViewerSource } from "./types.js";

/**
 * In-memory cache of fetched font files so repeated document opens skip network fetches and
 * recycled Web Workers can re-register every previously loaded font transparently.
 */
export class FontCache {
  readonly #byFamily = new Map<string, Uint8Array[]>();
  readonly #attempted = new Set<string>();
  readonly #loadedNames: string[] = [];

  /** Returns whether `family` has already been attempted (hit or miss). */
  hasAttempted(family: string): boolean {
    return this.#attempted.has(family.toLowerCase());
  }

  /** Marks `family` as attempted and stores any fetched font byte buffers. */
  record(family: string, files: Uint8Array[]): boolean {
    const key = family.toLowerCase();
    this.#attempted.add(key);
    const valid = files.filter((f) => f.byteLength > 0);
    if (valid.length === 0) {
      return false;
    }
    this.#byFamily.set(key, valid);
    this.#loadedNames.push(family);
    return true;
  }

  /** Returns all cached font byte buffers in insertion order for worker replay. */
  allBuffers(): Uint8Array[] {
    const out: Uint8Array[] = [];
    for (const files of this.#byFamily.values()) {
      for (const bytes of files) {
        out.push(bytes);
      }
    }
    return out;
  }

  /** Replays all cached fonts onto a freshly recycled `WorkerRendererClient`. */
  async replayInto(client: WorkerRendererClient): Promise<void> {
    for (const bytes of this.allBuffers()) {
      await client.addFont(bytes);
    }
  }

  /** Names of all families currently loaded in the cache. */
  loadedFamilies(): string[] {
    return [...this.#loadedNames];
  }
}

/**
 * Attempts to resolve a default `FontFetcher` from optional peer `@compatifont/fonts` if the
 * caller did not supply one explicitly. Returns `null` if `@compatifont/fonts` is not installed.
 */
export async function resolveDefaultFontFetcher(
  explicit?: FontFetcher,
): Promise<FontFetcher | null> {
  if (explicit) {
    return explicit;
  }
  try {
    const specifier = "@compatifont/fonts";
    const mod = (await import(/* @vite-ignore */ specifier)) as {
      createFontFetcher?: () => FontFetcher;
    };
    if (typeof mod.createFontFetcher === "function") {
      return mod.createFontFetcher();
    }
  } catch {
    // Optional peer dependency not installed; viewer still opens with caller-supplied fonts.
  }
  return null;
}

/** Normalizes a `ViewerSource` so `ArrayBuffer` becomes `Uint8Array`. */
export function normalizeSource(
  source: ViewerSource,
): Uint8Array | Blob | { readonly opfsPath: string } {
  if (source instanceof ArrayBuffer) {
    return new Uint8Array(source);
  }
  return source;
}

async function discoverFontsNeeded(
  client: WorkerRendererClient,
  source: Uint8Array | Blob | { readonly opfsPath: string },
  target?: TargetId,
): Promise<FontNeed[]> {
  if (source instanceof Uint8Array) {
    return client.fontsNeeded(source, target);
  }
  if (typeof Blob !== "undefined" && source instanceof Blob) {
    return client.fontsNeededFile(source, target);
  }
  if ("opfsPath" in source) {
    return client.fontsNeededOpfs(source.opfsPath, target);
  }
  throw new Error("unsupported ViewerSource");
}

async function openSourceInWorker(
  client: WorkerRendererClient,
  source: Uint8Array | Blob | { readonly opfsPath: string },
  options?: OpenOptions,
): Promise<WorkerDocumentInfo> {
  if (source instanceof Uint8Array) {
    return client.openDocx(source, options);
  }
  if (typeof Blob !== "undefined" && source instanceof Blob) {
    return client.openDocxFile(source, options);
  }
  if ("opfsPath" in source) {
    return client.openDocxOpfs(source.opfsPath, options);
  }
  throw new Error("unsupported ViewerSource");
}

/**
 * Opens `source` inside `client`, fetching and registering any missing primary and fallback font
 * families on demand through `fetcher` (up to 3 fallback passes), and returns the final opened
 * `WorkerDocumentInfo` plus the newly loaded family names.
 */
export async function openWithOnDemandFonts(
  client: WorkerRendererClient,
  source: ViewerSource,
  fontCache: FontCache,
  fetcher: FontFetcher | null,
  options?: OpenOptions,
): Promise<{ info: WorkerDocumentInfo; newlyLoaded: string[] }> {
  const normalized = normalizeSource(source);
  const newlyLoaded: string[] = [];

  const fetchAndRegister = async (needs: FontNeed[]): Promise<number> => {
    if (!fetcher) {
      return 0;
    }
    let addedHere = 0;
    for (const need of needs) {
      for (const family of need.tried) {
        if (fontCache.hasAttempted(family)) {
          continue;
        }
        const result = await fetcher(family);
        if (!result) {
          fontCache.record(family, []);
          continue;
        }
        const files = Array.isArray(result) ? result : [result];
        if (fontCache.record(family, files)) {
          for (const bytes of files) {
            if (bytes.byteLength > 0) {
              await client.addFont(bytes);
            }
          }
          newlyLoaded.push(family);
          addedHere += 1;
          break;
        }
      }
    }
    return addedHere;
  };

  if (fetcher) {
    const initialNeeds = await discoverFontsNeeded(
      client,
      normalized,
      options?.target,
    );
    await fetchAndRegister(initialNeeds);
  }

  let info = await openSourceInWorker(client, normalized, options);

  // Follow-up passes catch glyph-fallback families discovered only after primary fonts loaded.
  if (fetcher) {
    for (let pass = 0; pass < 3 && info.fontNeeds.length > 0; pass += 1) {
      const added = await fetchAndRegister(info.fontNeeds);
      if (added === 0) {
        break;
      }
      await client.closeDocx(info.id);
      info = await openSourceInWorker(client, normalized, options);
    }
  }

  return { info, newlyLoaded };
}
