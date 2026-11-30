import type { FromWorker } from "./protocol.js";

/** The resolution of a print copy, in dots an inch: sharp enough for text on paper. File,
 * Print gives the pages as vectors. */
export const PRINT_COPY_DPI = 150;

/** The most bytes that the print copies of one document take together on desktop, 200 MB. A
 * page whose copy would pass it, and every page after it, keeps the line that asks for File,
 * Print. */
export const PRINT_COPY_LIMIT = 200 * 1024 * 1024;

/** Smaller print-copy memory ceiling on touch/narrow viewports (48 MB) to save mobile RAM. */
export const MOBILE_PRINT_COPY_LIMIT = 48 * 1024 * 1024;

/** Picks the print-copy byte limit for a viewer of CSS width `width`. */
export function printCopyLimit(width: number): number {
  return width > 0 && width < 640 ? MOBILE_PRINT_COPY_LIMIT : PRINT_COPY_LIMIT;
}

/** A print copy as the worker posts it. */
export type PrintCopy = Extract<FromWorker, { kind: "print-copy" }>;

/** The pages that a print copy is drawn from: a page's RGBA pixels at a resolution. */
export type CopySource = {
  readonly printPage: (
    page: number,
    dpi: number,
  ) => {
    readonly width: number;
    readonly height: number;
    readonly pixels: Uint8Array;
    readonly free?: () => void;
  };
};

/** Encodes RGBA pixels as a PNG file. */
export type Encode = (
  pixels: Uint8ClampedArray<ArrayBuffer>,
  width: number,
  height: number,
) => Promise<Blob>;

/** Encodes RGBA pixels as a PNG file on an offscreen canvas. */
export async function encodePng(
  pixels: Uint8ClampedArray<ArrayBuffer>,
  width: number,
  height: number,
): Promise<Blob> {
  const canvas = new OffscreenCanvas(width, height);
  const context = canvas.getContext("2d");
  if (!context) {
    throw new Error("no 2D context for a print copy");
  }
  context.putImageData(new ImageData(pixels, width, height), 0, 0);
  return canvas.convertToBlob({ type: "image/png" });
}

/**
 * The worker's queue of print copies: after the element asks for them, it draws each page of
 * the document once at {@link PRINT_COPY_DPI}, in page order, as PNG files, for the browser's
 * own Print, until the copies reach {@link PRINT_COPY_LIMIT} together. The host draws a copy
 * only while no drawing for the screen waits. A page that cannot be drawn gets no copy and
 * keeps its line.
 */
export class CopyQueue {
  readonly #encode: Encode;
  #pages: number[] = [];
  #bytes = 0;
  #limit = PRINT_COPY_LIMIT;

  constructor(encode: Encode = encodePng) {
    this.#encode = encode;
  }

  /** Whether a copy waits to be drawn. */
  get waiting(): boolean {
    return this.#pages.length > 0;
  }

  /** Starts the copies of a document of `pageCount` pages, in place of any before. */
  start(pageCount: number, limit = PRINT_COPY_LIMIT): void {
    this.#pages = Array.from({ length: pageCount }, (_, page) => page);
    this.#bytes = 0;
    this.#limit = Math.max(1, limit);
  }

  /** Drops the copies that wait, for a new document. */
  stop(): void {
    this.#pages = [];
  }

  /** Draws the next copy from `source`; null when none waits, when the page cannot be drawn,
   * or when the copy would pass the limit, which also drops the copies after it. */
  async next(source: CopySource): Promise<PrintCopy | null> {
    const page = this.#pages.shift();
    if (page === undefined) {
      return null;
    }
    let blob: Blob;
    let size: { width: number; height: number };
    try {
      const drawing = source.printPage(page, PRINT_COPY_DPI);
      size = { width: drawing.width, height: drawing.height };
      const pixels = new Uint8ClampedArray(drawing.pixels);
      drawing.free?.();
      blob = await this.#encode(pixels, size.width, size.height);
    } catch {
      return null;
    }
    this.#bytes += blob.size;
    if (this.#bytes > this.#limit) {
      this.stop();
      return null;
    }
    return { kind: "print-copy", page, dpi: PRINT_COPY_DPI, ...size, blob };
  }
}
