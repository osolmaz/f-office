import type {
  FontFetcher,
  LimitProfile,
  OpenOptions,
  PageRect,
  SearchMatch,
  SearchOptions,
  TargetId,
} from "@f-office/core";
import { FOfficeDocs } from "./docs.js";
import type {
  DocsOptions,
  DocsSource,
  HighlightItem,
  LoadedDocumentInfo,
  ScrollToOptions,
  ZoomSetting,
} from "./types.js";

/** Default custom element tag name registered by `defineFOfficeDocsElement()`. */
export const DOCS_TAG_NAME = "f-office-docs";

const BaseElement: typeof HTMLElement =
  typeof HTMLElement === "undefined"
    ? (class {} as unknown as typeof HTMLElement)
    : HTMLElement;

/**
 * Custom element `<f-office-docs>` wrapping `FOfficeDocs`.
 *
 * Observed attributes:
 * - `src`: URL of a `.docx` file to fetch and display
 * - `zoom`: numeric scale factor (e.g. `"1.25"`), `"fit-width"`, or `"fit-page"`
 * - `target`: Word rendering target (default `"word-win"`)
 * - `limits`: `"default"` or `"mobile"`
 * - `tile-size`: device-pixel tile size (default `512`)
 * - `read-only`: `"true"` (default) or `"false"`
 */
export class FOfficeDocsElement extends BaseElement {
  static readonly observedAttributes = [
    "src",
    "zoom",
    "target",
    "limits",
    "tile-size",
    "read-only",
  ] as const;

  #docs: FOfficeDocs | null = null;
  #fontFetcher: FontFetcher | undefined;
  #workerFactory: (() => Worker) | undefined;

  /** Optional font fetcher override (e.g. `createFontFetcher()` from `@compatifont/fonts`). */
  get fontFetcher(): FontFetcher | undefined {
    return this.#fontFetcher;
  }

  set fontFetcher(fetcher: FontFetcher | undefined) {
    this.#fontFetcher = fetcher;
  }

  /** Optional custom Web Worker factory. */
  get workerFactory(): (() => Worker) | undefined {
    return this.#workerFactory;
  }

  set workerFactory(factory: (() => Worker) | undefined) {
    this.#workerFactory = factory;
  }

  /** Whether the element is in read-only mode (`true` by default). */
  get readOnly(): boolean {
    if (this.#docs) {
      return this.#docs.isReadOnly();
    }
    return parseReadOnlyAttr(this.getAttribute("read-only"));
  }

  set readOnly(value: boolean) {
    this.setAttribute("read-only", value ? "true" : "false");
    this.#docs?.setReadOnly(value);
  }

  /** Underlying `FOfficeDocs` controller, or `null` before the element connects to the DOM. */
  get controller(): FOfficeDocs | null {
    return this.#docs;
  }

  connectedCallback(): void {
    if (this.style.display === "") {
      this.style.display = "block";
    }
    this.#ensureDocs();
    const src = this.getAttribute("src");
    if (src) {
      void this.#loadFromUrl(src);
    }
  }

  disconnectedCallback(): void {
    if (this.#docs) {
      const current = this.#docs;
      this.#docs = null;
      void current.destroy();
    }
  }

  attributeChangedCallback(
    name: string,
    oldValue: string | null,
    newValue: string | null,
  ): void {
    if (oldValue === newValue || !this.#docs) {
      return;
    }
    if (name === "zoom" && newValue !== null) {
      this.#docs.setZoom(parseZoomAttr(newValue));
    } else if (name === "read-only") {
      this.#docs.setReadOnly(parseReadOnlyAttr(newValue));
    } else if (name === "src" && newValue) {
      void this.#loadFromUrl(newValue);
    }
  }

  /** Opens a DOCX document from bytes, `File`/`Blob`, or an OPFS path. */
  async open(
    source: DocsSource,
    options?: OpenOptions,
  ): Promise<LoadedDocumentInfo> {
    const docs = this.#ensureDocs();
    return docs.open(source, options);
  }

  /** Sets the zoom scale or fit mode. */
  setZoom(zoom: ZoomSetting): void {
    this.#ensureDocs().setZoom(zoom);
  }

  /** Navigates to the zero-based `page` index. */
  goToPage(page: number, behavior?: ScrollBehavior): void {
    this.#ensureDocs().goToPage(page, behavior);
  }

  /** Scrolls to `page`, optionally focusing a point-space `rect`. */
  scrollToPageRect(page: number, rect?: PageRect, options?: ScrollToOptions): void {
    this.#ensureDocs().scrollTo(page, rect, options);
  }

  /** Searches the open document over the compact text map in the worker. */
  search(query: string, options?: SearchOptions): Promise<SearchMatch[]> {
    return this.#ensureDocs().search(query, options);
  }

  /** Sets lazy per-page highlights (search hits, notes, comments, selections). */
  setHighlights(items: readonly HighlightItem[]): void {
    this.#ensureDocs().setHighlights(items);
  }

  /** Clears all highlights, or only those matching `kind`. */
  clearHighlights(kind?: string): void {
    this.#ensureDocs().clearHighlights(kind);
  }

  /** Streams the open document to a PDF `Blob`. */
  exportPdf(): Promise<Blob> {
    return this.#ensureDocs().exportPdf();
  }

  #ensureDocs(): FOfficeDocs {
    if (this.#docs) {
      return this.#docs;
    }
    const opts: DocsOptions = {
      readOnly: parseReadOnlyAttr(this.getAttribute("read-only")),
      zoom: parseZoomAttr(this.getAttribute("zoom") ?? "fit-width"),
      onPageChange: (page, pageCount) => {
        this.dispatchEvent(
          new CustomEvent("pagechange", { detail: { page, pageCount } }),
        );
      },
      onLoad: (info) => {
        this.dispatchEvent(new CustomEvent("load", { detail: info }));
      },
      onError: (error) => {
        this.dispatchEvent(new CustomEvent("error", { detail: error }));
      },
    };
    const target = this.getAttribute("target");
    if (target) {
      opts.target = target as TargetId;
    }
    const limits = this.getAttribute("limits");
    if (limits === "default" || limits === "mobile") {
      opts.limits = limits as LimitProfile;
    }
    const tileAttr = this.getAttribute("tile-size");
    if (tileAttr) {
      const parsed = Number.parseInt(tileAttr, 10);
      if (Number.isFinite(parsed) && parsed >= 64) {
        opts.tileSize = parsed;
      }
    }
    if (this.#fontFetcher) {
      opts.fontFetcher = this.#fontFetcher;
    }
    if (this.#workerFactory) {
      opts.workerFactory = this.#workerFactory;
    }
    this.#docs = new FOfficeDocs(this, opts);
    return this.#docs;
  }

  async #loadFromUrl(url: string): Promise<void> {
    try {
      const response = await fetch(url);
      if (!response.ok) {
        throw new Error(`failed to fetch ${url}: HTTP ${response.status}`);
      }
      const blob = await response.blob();
      await this.open(blob);
    } catch (err) {
      const error = err instanceof Error ? err : new Error(String(err));
      this.dispatchEvent(new CustomEvent("error", { detail: error }));
    }
  }
}

function parseZoomAttr(raw: string): ZoomSetting {
  if (raw === "fit-width" || raw === "fit-page") {
    return raw;
  }
  const num = Number.parseFloat(raw);
  return Number.isFinite(num) && num > 0 ? num : "fit-width";
}

function parseReadOnlyAttr(raw: string | null): boolean {
  return raw !== "false";
}

/** Registers `<f-office-docs>` in `customElements` if not already defined. */
export function defineFOfficeDocsElement(tagName = DOCS_TAG_NAME): void {
  if (typeof customElements !== "undefined" && !customElements.get(tagName)) {
    customElements.define(tagName, FOfficeDocsElement);
  }
}
