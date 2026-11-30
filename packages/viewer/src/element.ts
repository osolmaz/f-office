import type { FontFetcher, LimitProfile, OpenOptions, TargetId } from "@f-office/wasm";
import type { DocxViewer, LoadedDocumentInfo, ViewerOptions, ViewerSource, ZoomSetting } from "./types.js";
import { createDocxViewer } from "./viewer.js";

/** Default custom element tag name registered by `defineViewerElement()`. */
export const VIEWER_TAG_NAME = "f-office-viewer";

const BaseElement: typeof HTMLElement =
  typeof HTMLElement === "undefined"
    ? (class {} as unknown as typeof HTMLElement)
    : HTMLElement;

/**
 * Custom element `<f-office-viewer>` wrapping `createDocxViewer()`.
 *
 * Observed attributes:
 * - `src`: URL of a `.docx` file to fetch and display
 * - `zoom`: numeric scale factor (e.g. `"1.25"`), `"fit-width"`, or `"fit-page"`
 * - `target`: Word rendering target (default `"word-win"`)
 * - `limits`: `"default"` or `"mobile"`
 * - `tile-size`: device-pixel tile size (default `512`)
 */
export class FOfficeViewerElement extends BaseElement {
  static readonly observedAttributes = [
    "src",
    "zoom",
    "target",
    "limits",
    "tile-size",
  ] as const;

  #viewer: DocxViewer | null = null;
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

  /** Underlying `DocxViewer` controller, or `null` before the element connects to the DOM. */
  get controller(): DocxViewer | null {
    return this.#viewer;
  }

  connectedCallback(): void {
    if (this.style.display === "") {
      this.style.display = "block";
    }
    this.#ensureViewer();
    const src = this.getAttribute("src");
    if (src) {
      void this.#loadFromUrl(src);
    }
  }

  disconnectedCallback(): void {
    if (this.#viewer) {
      const current = this.#viewer;
      this.#viewer = null;
      void current.destroy();
    }
  }

  attributeChangedCallback(
    name: string,
    oldValue: string | null,
    newValue: string | null,
  ): void {
    if (oldValue === newValue || !this.#viewer) {
      return;
    }
    if (name === "zoom" && newValue !== null) {
      this.#viewer.setZoom(parseZoomAttr(newValue));
    } else if (name === "src" && newValue) {
      void this.#loadFromUrl(newValue);
    }
  }

  /** Opens a DOCX document from bytes, `File`/`Blob`, or an OPFS path. */
  async open(
    source: ViewerSource,
    options?: OpenOptions,
  ): Promise<LoadedDocumentInfo> {
    const viewer = this.#ensureViewer();
    return viewer.open(source, options);
  }

  /** Sets the viewer zoom scale or fit mode. */
  setZoom(zoom: ZoomSetting): void {
    this.#ensureViewer().setZoom(zoom);
  }

  /** Navigates to the zero-based `page` index. */
  goToPage(page: number, behavior?: ScrollBehavior): void {
    this.#ensureViewer().goToPage(page, behavior);
  }

  /** Streams the open document to a PDF `Blob`. */
  exportPdf(): Promise<Blob> {
    return this.#ensureViewer().exportPdf();
  }

  #ensureViewer(): DocxViewer {
    if (this.#viewer) {
      return this.#viewer;
    }
    const opts: ViewerOptions = {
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
    this.#viewer = createDocxViewer(this, opts);
    return this.#viewer;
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

/** Registers `<f-office-viewer>` in `customElements` if not already defined. */
export function defineViewerElement(tagName = VIEWER_TAG_NAME): void {
  if (typeof customElements !== "undefined" && !customElements.get(tagName)) {
    customElements.define(tagName, FOfficeViewerElement);
  }
}
