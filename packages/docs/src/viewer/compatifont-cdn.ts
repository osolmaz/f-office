import { z } from "zod";
import { candidates, createBufferCache, type FontSource } from "./fonts.js";
import type { FontNeed } from "./protocol.js";

/** Default immutable Compatifont CDN release base URL used by public builds. */
export const DEFAULT_COMPATIFONT_CDN = "https://cdn.compatifont.com/v0.3.0";

const cdnFileSchema = z.object({
  filename: z.string(),
  sha256: z.string(),
});

const cdnFamilySchema = z.object({
  slug: z.string(),
  familyName: z.string(),
  files: z.array(cdnFileSchema),
  compatibleWith: z.array(z.object({ familyName: z.string() })).default([]),
  standsInFor: z.array(z.string()).default([]),
});

export const cdnCatalogSchema = z.object({
  baseUrl: z.string().optional(),
  families: z.array(cdnFamilySchema),
});

type CdnFamily = z.infer<typeof cdnFamilySchema>;
type CdnCatalog = z.infer<typeof cdnCatalogSchema>;

/** Normalizes a family name for accent-insensitive, case-insensitive lookup. */
function normalizeKey(name: string): string {
  return name
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .trim()
    .toLowerCase();
}

function buildLookup(catalog: CdnCatalog): Map<string, CdnFamily> {
  const map = new Map<string, CdnFamily>();
  for (const family of catalog.families) {
    map.set(normalizeKey(family.slug), family);
    map.set(normalizeKey(family.familyName), family);
    for (const compat of family.compatibleWith) {
      map.set(normalizeKey(compat.familyName), family);
    }
    for (const alias of family.standsInFor) {
      const key = normalizeKey(alias);
      if (!map.has(key)) {
        map.set(key, family);
      }
    }
  }
  return map;
}

async function sha256Hex(buffer: ArrayBuffer): Promise<string> {
  const digest = await globalThis.crypto.subtle.digest("SHA-256", buffer);
  return [...new Uint8Array(digest)]
    .map((byte) => byte.toString(16).padStart(2, "0"))
    .join("");
}

async function fetchVerifiedTtf(
  url: string,
  expectedSha256: string,
  verify: boolean,
): Promise<ArrayBuffer> {
  const response = await fetch(url);
  if (!response.ok) {
    throw new Error(`${url}: HTTP ${String(response.status)}`);
  }
  const buffer = await response.arrayBuffer();
  if (verify && expectedSha256.length > 0) {
    const actual = await sha256Hex(buffer);
    if (actual !== expectedSha256.toLowerCase()) {
      throw new Error(`${url}: SHA-256 mismatch`);
    }
  }
  return buffer;
}

/**
 * Resolves a trimmed CDN base URL from a Vite environment variable (`VITE_VIEWER_FONT_CDN`),
 * returning `null` when unset or blank.
 */
export function fontCdnUrl(raw: unknown): string | null {
  if (typeof raw !== "string") {
    return null;
  }
  const trimmed = raw.trim().replace(/\/+$/, "");
  return trimmed.length > 0 ? trimmed : null;
}

/**
 * On-demand `FontSource` backed by the immutable Compatifont CDN (`catalog.json` + verified
 * `.ttf` files). Fetches the catalog once and caches each downloaded face in memory, returning
 * fresh copies on every open because posting to the Web Worker transfers the buffers.
 */
export function compatifontCdnSource(
  baseUrl = DEFAULT_COMPATIFONT_CDN,
  verify = globalThis.isSecureContext && "subtle" in globalThis.crypto,
): FontSource {
  const root = baseUrl.replace(/\/+$/, "");
  let lookupPromise: Promise<{
    base: string;
    lookup: Map<string, CdnFamily>;
  }> | null = null;
  const cache = createBufferCache<string>();

  const loadLookup = () => {
    lookupPromise ??= fetch(`${root}/catalog.json`)
      .then((res) => {
        if (!res.ok) {
          throw new Error(`${root}/catalog.json: HTTP ${String(res.status)}`);
        }
        return res.json() as Promise<unknown>;
      })
      .then((json) => {
        const parsed = cdnCatalogSchema.parse(json);
        return {
          base: (parsed.baseUrl ?? root).replace(/\/+$/, ""),
          lookup: buildLookup(parsed),
        };
      })
      .catch((error: unknown) => {
        lookupPromise = null;
        throw error;
      });
    return lookupPromise;
  };

  const fetchFile = (
    base: string,
    slug: string,
    filename: string,
    sha256: string,
  ): Promise<ArrayBuffer[]> => {
    const key = `${slug}/${filename}`;
    const url = `${base}/${encodeURIComponent(slug)}/files/${encodeURIComponent(filename)}`;
    return cache.get(key, async () => [
      await fetchVerifiedTtf(url, sha256, verify),
    ]);
  };

  return async (
    needs: readonly FontNeed[],
    onProgress?: (loaded: number, total: number) => void,
  ): Promise<ArrayBuffer[]> => {
    const { base, lookup } = await loadLookup();
    const chosen = new Map<string, CdnFamily>();
    for (const need of needs) {
      for (const name of candidates(need)) {
        const match = lookup.get(normalizeKey(name));
        if (match) {
          chosen.set(match.slug, match);
          break;
        }
      }
    }
    const items: Array<{ slug: string; filename: string; sha256: string }> = [];
    for (const family of chosen.values()) {
      for (const file of family.files) {
        items.push({
          slug: family.slug,
          filename: file.filename,
          sha256: file.sha256,
        });
      }
    }
    const total = items.length;
    let loaded = 0;
    onProgress?.(0, total);
    const jobs = items.map(async (item) => {
      const buffers = await fetchFile(
        base,
        item.slug,
        item.filename,
        item.sha256,
      );
      loaded += 1;
      onProgress?.(loaded, total);
      return buffers;
    });
    return (await Promise.all(jobs)).flat();
  };
}
