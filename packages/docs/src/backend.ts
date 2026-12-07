import type { FidelityReport, HighlightItem, OutlineEntry, Rect } from "./viewer/protocol.js";

/** Dimensions of one laid-out page in typographic points (1/72 inch). */
export interface BackendPageSize {
  readonly width_pt: number;
  readonly height_pt: number;
}

/** Full document metadata returned by a [`DocumentBackend`]. */
export interface BackendDocMeta {
  readonly docId: string;
  readonly rev: string;
  readonly pageCount: number;
  readonly pages: readonly BackendPageSize[];
  readonly outline: readonly OutlineEntry[];
  readonly fidelity: FidelityReport;
  readonly zoomSteps: readonly number[];
  readonly smallestZoom: number;
}

/** One positioned line box on a page with its optional `foffice` element address. */
export interface BackendLineBox {
  readonly address: string | null;
  readonly story: string;
  readonly text: string;
  readonly rect: Rect;
}

/** Positioned lines and page dimensions for one page. */
export interface BackendPageWords {
  readonly page: number;
  readonly widthPt: number;
  readonly heightPt: number;
  readonly lines: readonly BackendLineBox[];
}

/** One full-text search hit returned by a backend. */
export interface BackendSearchHit {
  readonly page: number;
  readonly address: string | null;
  readonly snippet: string;
  readonly rects: readonly Rect[];
}

/** Capabilities exposed by a [`DocumentBackend`] implementation. */
export interface DocumentBackendCapabilities {
  readonly supportsFontsDialog: boolean;
  readonly supportsTargetSwitch: boolean;
  readonly supportsExport: boolean;
}

/**
 * Transport-agnostic rendering backend consumed by F-Office viewer shells.
 *
 * Browser-only embeds use the WebAssembly worker (`WasmDocumentBackend`), whereas `foffice serve`
 * uses [`LocalHttpDocumentBackend`] to stream natively rendered PNGs and geometry over localhost
 * without shipping Wasm.
 */
export interface DocumentBackend {
  readonly kind: "wasm" | "local-http";
  readonly capabilities: DocumentBackendCapabilities;
  loadMeta(docId: string, signal?: AbortSignal): Promise<BackendDocMeta>;
  pageImageUrl(docId: string, page1Based: number, dpi: number, rev?: string): string;
  loadPageWords(
    docId: string,
    page1Based: number,
    signal?: AbortSignal,
  ): Promise<BackendPageWords>;
  resolveHighlights(
    docId: string,
    addresses: readonly string[],
    kind?: string,
    signal?: AbortSignal,
  ): Promise<readonly HighlightItem[]>;
  search(docId: string, query: string, signal?: AbortSignal): Promise<readonly BackendSearchHit[]>;
  downloadUrl(docId: string): string;
  exportUrl(docId: string, format: "pdf" | "txt" | "md"): string;
}

/**
 * [`DocumentBackend`] implementation backed by a local `foffice serve` HTTP server.
 *
 * Uses `credentials: "same-origin"` so all requests authenticate via the server's `HttpOnly;
 * SameSite=Strict` session cookie without ever exposing bearer tokens to browser JavaScript.
 */
export class LocalHttpDocumentBackend implements DocumentBackend {
  readonly kind = "local-http" as const;
  readonly capabilities: DocumentBackendCapabilities = {
    supportsFontsDialog: false,
    supportsTargetSwitch: false,
    supportsExport: true,
  };
  private readonly baseUrl: string;

  constructor(baseUrl = "") {
    this.baseUrl = baseUrl.replace(/\/+$/, "");
  }

  async loadMeta(docId: string, signal?: AbortSignal): Promise<BackendDocMeta> {
    return this.fetchJson<BackendDocMeta>(`/api/docs/${encodeURIComponent(docId)}/meta`, {
      signal: signal ?? null,
    });
  }

  pageImageUrl(docId: string, page1Based: number, dpi: number, rev?: string): string {
    const params = new URLSearchParams({ dpi: String(Math.round(dpi)) });
    if (rev) {
      params.set("rev", rev);
    }
    return `${this.baseUrl}/api/docs/${encodeURIComponent(docId)}/pages/${page1Based}.png?${params.toString()}`;
  }

  async loadPageWords(
    docId: string,
    page1Based: number,
    signal?: AbortSignal,
  ): Promise<BackendPageWords> {
    return this.fetchJson<BackendPageWords>(
      `/api/docs/${encodeURIComponent(docId)}/pages/${page1Based}/words`,
      { signal: signal ?? null },
    );
  }

  async resolveHighlights(
    docId: string,
    addresses: readonly string[],
    kind?: string,
    signal?: AbortSignal,
  ): Promise<readonly HighlightItem[]> {
    if (addresses.length === 0) {
      return [];
    }
    return this.fetchJson<readonly HighlightItem[]>(
      `/api/docs/${encodeURIComponent(docId)}/highlights`,
      {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ addresses, kind }),
        signal: signal ?? null,
      },
    );
  }

  async search(
    docId: string,
    query: string,
    signal?: AbortSignal,
  ): Promise<readonly BackendSearchHit[]> {
    const trimmed = query.trim();
    if (!trimmed) {
      return [];
    }
    const params = new URLSearchParams({ q: trimmed });
    return this.fetchJson<readonly BackendSearchHit[]>(
      `/api/docs/${encodeURIComponent(docId)}/search?${params.toString()}`,
      { signal: signal ?? null },
    );
  }

  downloadUrl(docId: string): string {
    return `${this.baseUrl}/api/docs/${encodeURIComponent(docId)}/download`;
  }

  exportUrl(docId: string, format: "pdf" | "txt" | "md"): string {
    return `${this.baseUrl}/api/docs/${encodeURIComponent(docId)}/export?format=${format}`;
  }

  private async fetchJson<T>(path: string, init: RequestInit): Promise<T> {
    const response = await fetch(`${this.baseUrl}${path}`, {
      ...init,
      credentials: "same-origin",
    });
    if (!response.ok) {
      const text = await response.text().catch(() => response.statusText);
      throw new Error(`HTTP ${response.status}: ${text}`);
    }
    return (await response.json()) as T;
  }
}
