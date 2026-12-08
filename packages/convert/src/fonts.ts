import type { FontNeed } from "@f-office/core";
import { z } from "zod";
import { detectDeviceProfile } from "./device.js";
import type { CachedFontFace, FontCache, FontCacheOptions } from "./types.js";

/** Default immutable Compatifont CDN base URL when no self-hosted font base URL is configured. */
export const DEFAULT_FONT_BASE_URL = "https://cdn.compatifont.com/v0.3.0";

/** Default versioned Cache Storage bucket name for cached Compatifont faces. */
export const DEFAULT_FONT_CACHE_NAME = "f-office-compatifont-v1";

/**
 * Most common Office document font families to preload after first user interaction so
 * typical Word documents convert in a single layout pass.
 */
export const COMMON_PRELOAD_FAMILIES = [
  "Calibri",
  "Arial",
  "Times New Roman",
  "Cambria",
  "Aptos",
] as const;

const catalogFileSchema = z.object({
  filename: z.string().min(1),
  sha256: z.string().default(""),
});

const catalogFamilySchema = z.object({
  slug: z.string().min(1),
  familyName: z.string().min(1),
  files: z.array(catalogFileSchema),
  compatibleWith: z.array(z.object({ familyName: z.string() })).default([]),
  standsInFor: z.array(z.string()).default([]),
});

const catalogSchema = z.object({
  baseUrl: z.string().optional(),
  families: z.array(catalogFamilySchema),
});

type CatalogFamily = z.infer<typeof catalogFamilySchema>;
type Catalog = z.infer<typeof catalogSchema>;

function normalizeFamilyKey(name: string): string {
  return name
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .trim()
    .toLowerCase();
}

function buildCatalogLookup(catalog: Catalog): Map<string, CatalogFamily> {
  const map = new Map<string, CatalogFamily>();
  for (const family of catalog.families) {
    map.set(normalizeFamilyKey(family.slug), family);
    map.set(normalizeFamilyKey(family.familyName), family);
    for (const compat of family.compatibleWith) {
      map.set(normalizeFamilyKey(compat.familyName), family);
    }
    for (const alias of family.standsInFor) {
      const key = normalizeFamilyKey(alias);
      if (!map.has(key)) {
        map.set(key, family);
      }
    }
  }
  return map;
}

function needCandidates(need: FontNeed): string[] {
  const names =
    need.family === null ? need.tried : [need.family, ...need.tried];
  return [
    ...new Set(names.map((name) => name.trim()).filter((n) => n.length > 0)),
  ];
}

async function sha256Hex(bytes: Uint8Array): Promise<string> {
  const copy = new Uint8Array(bytes.byteLength);
  copy.set(bytes);
  const digest = await globalThis.crypto.subtle.digest("SHA-256", copy.buffer);
  return [...new Uint8Array(digest)]
    .map((b) => b.toString(16).padStart(2, "0"))
    .join("");
}

function resolveFileUrl(base: string, slug: string, filename: string): string {
  return `${base}/${encodeURIComponent(slug)}/files/${encodeURIComponent(filename)}`;
}

/**
 * Creates a persistent browser font cache backed by Cache Storage (with an in-memory layer
 * for synchronous repeat lookups and graceful fallback when Cache Storage is unavailable).
 *
 * Pass a same-origin `baseUrl` (for example `"/fonts"` or `"https://f-office.org/fonts"`)
 * to keep `connect-src 'self'` strict in CSP and support offline caching.
 */
export function createFontCache(options: FontCacheOptions = {}): FontCache {
  const configuredRoot = (options.baseUrl ?? DEFAULT_FONT_BASE_URL).replace(
    /\/+$/,
    "",
  );
  const cacheName = options.cacheName ?? DEFAULT_FONT_CACHE_NAME;
  const fetchFn = options.fetchImpl ?? globalThis.fetch.bind(globalThis);
  const verifySha256 =
    options.verifySha256 ??
    (typeof globalThis.crypto !== "undefined" &&
      "subtle" in globalThis.crypto &&
      globalThis.isSecureContext);

  const storage: CacheStorage | null =
    options.cacheStorage !== undefined
      ? options.cacheStorage
      : typeof globalThis.caches !== "undefined"
        ? globalThis.caches
        : null;

  let cacheHandlePromise: Promise<Cache | null> | null = null;
  let lookupPromise: Promise<{
    base: string;
    lookup: Map<string, CatalogFamily>;
  }> | null = null;
  const memoryCache = new Map<string, Promise<Uint8Array>>();

  const openCache = (): Promise<Cache | null> => {
    if (!storage) {
      return Promise.resolve(null);
    }
    cacheHandlePromise ??= storage.open(cacheName).catch(() => null);
    return cacheHandlePromise;
  };

  const fetchCachedResponse = async (url: string): Promise<Response> => {
    const cache = await openCache();
    if (cache) {
      try {
        const hit = await cache.match(url);
        if (hit?.ok) {
          return hit;
        }
      } catch {
        // Fall back to network on Cache Storage read failure.
      }
    }
    const response = await fetchFn(url);
    if (!response.ok) {
      throw new Error(`${url}: HTTP ${response.status}`);
    }
    if (cache) {
      try {
        await cache.put(url, response.clone());
      } catch {
        // Ignore quota / opaque storage failures; keep in-memory copy.
      }
    }
    return response;
  };

  const loadLookup = () => {
    lookupPromise ??= (async () => {
      const catalogUrl = `${configuredRoot}/catalog.json`;
      const response = await fetchCachedResponse(catalogUrl);
      const parsed = catalogSchema.parse((await response.json()) as unknown);
      // If caller explicitly set a custom baseUrl (e.g. same-origin "/fonts"), keep it
      // so self-hosted mirrors never bounce back to a third-party CDN.
      const base =
        options.baseUrl !== undefined
          ? configuredRoot
          : (parsed.baseUrl ?? configuredRoot).replace(/\/+$/, "");
      return { base, lookup: buildCatalogLookup(parsed) };
    })().catch((err: unknown) => {
      lookupPromise = null;
      throw err;
    });
    return lookupPromise;
  };

  const fetchFaceBytes = (
    base: string,
    slug: string,
    filename: string,
    expectedSha256: string,
  ): Promise<Uint8Array> => {
    const key = `${slug}/${filename}`;
    let pending = memoryCache.get(key);
    if (!pending) {
      pending = (async () => {
        const url = resolveFileUrl(base, slug, filename);
        const cache = await openCache();
        if (cache) {
          try {
            const hit = await cache.match(url);
            if (hit?.ok) {
              return new Uint8Array(await hit.arrayBuffer());
            }
          } catch {
            // Fall through to network fetch.
          }
        }

        const response = await fetchFn(url);
        if (!response.ok) {
          throw new Error(`${url}: HTTP ${response.status}`);
        }
        const raw = new Uint8Array(await response.arrayBuffer());
        if (verifySha256 && expectedSha256.length > 0) {
          const actual = await sha256Hex(raw);
          if (actual !== expectedSha256.toLowerCase()) {
            throw new Error(`${url}: SHA-256 mismatch`);
          }
        }
        if (cache) {
          try {
            const cachedCopy = new Uint8Array(raw.byteLength);
            cachedCopy.set(raw);
            await cache.put(
              url,
              new Response(cachedCopy.buffer, {
                status: 200,
                headers: { "Content-Type": "font/ttf" },
              }),
            );
          } catch {
            // Ignore Cache Storage write errors (e.g. Safari private mode quota).
          }
        }
        return raw;
      })().catch((err: unknown) => {
        memoryCache.delete(key);
        throw err;
      });
      memoryCache.set(key, pending);
    }
    return pending.then((bytes) => bytes.slice());
  };

  const resolveFamilies = async (
    families: ReadonlyMap<string, CatalogFamily>,
    base: string,
  ): Promise<CachedFontFace[]> => {
    const jobs: Promise<CachedFontFace>[] = [];
    for (const family of families.values()) {
      for (const file of family.files) {
        const key = `${family.slug}/${file.filename}`;
        jobs.push(
          fetchFaceBytes(base, family.slug, file.filename, file.sha256).then(
            (bytes) => ({
              key,
              family: family.familyName,
              filename: file.filename,
              bytes,
            }),
          ),
        );
      }
    }
    return Promise.all(jobs);
  };

  return {
    baseUrl: configuredRoot,
    cacheName,
    async resolveNeeds(needs) {
      if (needs.length === 0) {
        return [];
      }
      const { base, lookup } = await loadLookup();
      const chosen = new Map<string, CatalogFamily>();
      for (const need of needs) {
        for (const name of needCandidates(need)) {
          const match = lookup.get(normalizeFamilyKey(name));
          if (match) {
            chosen.set(match.slug, match);
            break;
          }
        }
      }
      return resolveFamilies(chosen, base);
    },
    async preloadCommon(
      families: readonly string[] = COMMON_PRELOAD_FAMILIES,
      preloadOpts?: { force?: boolean },
    ) {
      if (!preloadOpts?.force && detectDeviceProfile().saveData) {
        return [];
      }
      const { base, lookup } = await loadLookup();
      const chosen = new Map<string, CatalogFamily>();
      for (const familyName of families) {
        const match = lookup.get(normalizeFamilyKey(familyName));
        if (match) {
          chosen.set(match.slug, match);
        }
      }
      return resolveFamilies(chosen, base);
    },
    async clear() {
      memoryCache.clear();
      lookupPromise = null;
      cacheHandlePromise = null;
      if (storage) {
        try {
          await storage.delete(cacheName);
        } catch {
          // Ignore storage deletion failure.
        }
      }
    },
  };
}
