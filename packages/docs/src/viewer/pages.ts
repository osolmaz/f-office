import { PrintSheets } from "./print-sheets.js";
import type { Frame, FromWorker, Rect } from "./protocol.js";

/** A drawing of a page as the worker posts it. */
type Drawn = Extract<FromWorker, { kind: "drawing" }>;

/** Longest side in pixels of a kept low-res preview canvas after a full drawing drops. */
const PREVIEW_MAX_SIDE = 256;
/** Maximum number of low-res preview canvases retained for instant scroll-back. */
const PREVIEW_LIMIT = 200;

/** Downscales `canvas` to a lightweight preview canvas so dropped pages never flash white. */
function makePreview(canvas: HTMLCanvasElement): HTMLCanvasElement | null {
  if (canvas.width <= 0 || canvas.height <= 0) {
    return null;
  }
  const scale = Math.min(
    1,
    PREVIEW_MAX_SIDE / Math.max(canvas.width, canvas.height),
  );
  const preview = document.createElement("canvas");
  preview.width = Math.max(1, Math.round(canvas.width * scale));
  preview.height = Math.max(1, Math.round(canvas.height * scale));
  const context = preview.getContext("2d");
  if (!context) {
    return null;
  }
  context.drawImage(canvas, 0, 0, preview.width, preview.height);
  return preview;
}

/**
 * The pages of the scroll area: a box for each page that the frame shows, at its place, with
 * the latest drawing of the page stretched to it, and over the pages the marks of the selection
 * and of the search's matches. Drawings are kept until a frame drops them (leaving a tiny
 * downscaled preview so a page that scrolls back never flashes white while the sharper drawing
 * arrives), and a zoom stretches the old drawing until the sharper one comes.
 * The boxes and the marks stand in a layer of the area, which a zoom gesture stretches and the
 * area clips, so that a stretch never changes what the scroll area can scroll to. A screen
 * reader skips the boxes and reads the reading layer instead. The print sheets hold the pages
 * for the browser's own Print.
 *
 * While the document is empty, the layer also shows the element's slot `empty-document` over
 * the first page, such as a hint that says what to do with a new document. The slot's box is
 * the page's box, and its CSS variable `--f-office-pt` is one point of the page at the zoom,
 * so that its content scales with the page.
 */
export class PageLayer {
  /** The sheets of the browser's own Print. */
  readonly sheets = new PrintSheets();
  readonly #area: HTMLElement;
  readonly #layer = document.createElement("div");
  readonly #marks = document.createElement("div");
  readonly #empty = emptySlot();
  #isEmpty = false;
  readonly #pages = new Map<number, HTMLElement>();
  readonly #drawings = new Map<number, HTMLCanvasElement>();
  readonly #previews = new Map<number, HTMLCanvasElement>();
  #marked = "";

  constructor(area: HTMLElement) {
    this.#area = area;
    this.#layer.className = "layer";
    this.#marks.className = "marks";
    this.#layer.append(this.#marks, this.#empty);
    area.append(this.#layer);
  }

  /** Shows the slot `empty-document` over the first page from the next frame while `empty`. */
  setEmpty(empty: boolean): void {
    this.#isEmpty = empty;
    if (!empty) {
      this.#empty.hidden = true;
    }
  }

  /** The pages that have a box now. */
  get shown(): number[] {
    return [...this.#pages.keys()];
  }

  /** Places the boxes of the frame's pages, and lets go of the drawings that it drops. */
  show(frame: Frame): void {
    this.#area.style.width = px(frame.area[0]);
    this.#area.style.height = px(frame.area[1]);
    for (const page of frame.drop) {
      this.#dropDrawing(page);
    }
    const shown = new Set(frame.pages.map((page) => page.index));
    for (const [index, box] of this.#pages) {
      if (!shown.has(index)) {
        box.remove();
        this.#pages.delete(index);
      }
    }
    for (const page of frame.pages) {
      const box = this.#box(page.index);
      place(box, page);
      const visual =
        this.#drawings.get(page.index) ?? this.#previews.get(page.index);
      if (visual && visual.parentElement !== box) {
        box.replaceChildren(visual);
      }
    }
    this.#placeEmpty(frame);
    this.#mark(frame);
  }

  #placeEmpty(frame: Frame): void {
    const first = frame.pages.find((page) => page.index === 0);
    this.#empty.hidden = !this.#isEmpty || first === undefined;
    if (this.#empty.hidden || first === undefined) {
      return;
    }
    place(this.#empty, first);
    this.#empty.style.setProperty("--f-office-pt", px((96 / 72) * frame.zoom));
  }

  /** Places the marks of the frame's selection, matches, and custom highlights when they changed. */
  #mark(frame: Frame): void {
    const { selection, matches, currentMatch, highlights } = frame;
    const marked = JSON.stringify([
      selection,
      matches,
      currentMatch,
      highlights,
    ]);
    if (marked === this.#marked) {
      return;
    }
    this.#marked = marked;
    const marks = matches.flatMap((boxes, index) =>
      boxes.map((rect) =>
        mark(rect, index === currentMatch ? "match current" : "match"),
      ),
    );
    marks.push(...highlights.map(highlightMark));
    marks.push(...selection.map((rect) => mark(rect, "selection")));
    this.#marks.replaceChildren(...marks);
  }

  /**
   * Stretches the pages by `scale` around `origin`, a point of the area, as a zoom gesture
   * does before a frame places the pages at its zoom; a scale of 1 stretches nothing.
   */
  stretch(scale: number, origin: readonly [number, number]): void {
    const style = this.#layer.style;
    if (Math.abs(scale - 1) < 1e-9) {
      style.transform = "";
      return;
    }
    style.transformOrigin = `${px(origin[0])} ${px(origin[1])}`;
    style.transform = `scale(${String(scale)})`;
  }

  /** Takes the drawing of a page as a transferred `ImageBitmap` or RGBA pixels. */
  draw({ page, width, height, bitmap, pixels }: Drawn): void {
    const canvas = document.createElement("canvas");
    canvas.width = width;
    canvas.height = height;
    const context = canvas.getContext("2d");
    if (context) {
      if (bitmap) {
        context.drawImage(bitmap, 0, 0);
        bitmap.close();
      } else if (pixels) {
        const image = new ImageData(
          new Uint8ClampedArray(pixels),
          width,
          height,
        );
        context.putImageData(image, 0, 0);
      }
    } else {
      bitmap?.close();
    }
    this.#drawings.set(page, canvas);
    this.#pages.get(page)?.replaceChildren(canvas);
  }

  /** Drops stale low-res previews for pages invalidated by a Pass-2 backfill without blanking
   * the currently visible canvas until the fresh drawing arrives. */
  invalidate(pages: readonly number[]): void {
    for (const page of pages) {
      this.#previews.delete(page);
    }
  }

  /** Removes every page, drawing and mark, and starts the print sheets of a document of
   * `pageCount` pages. */
  clear(pageCount: number): void {
    this.sheets.clear(pageCount);
    this.#marks.replaceChildren();
    this.#marked = "";
    this.#isEmpty = false;
    this.#empty.hidden = true;
    this.#layer.replaceChildren(this.#marks, this.#empty);
    this.#pages.clear();
    this.#drawings.clear();
    this.#previews.clear();
  }

  #dropDrawing(page: number): void {
    const dropped = this.#drawings.get(page);
    if (!dropped) {
      return;
    }
    const preview = makePreview(dropped);
    if (preview) {
      this.#previews.delete(page);
      this.#previews.set(page, preview);
      if (this.#previews.size > PREVIEW_LIMIT) {
        const oldest = this.#previews.keys().next().value;
        if (oldest !== undefined) {
          this.#previews.delete(oldest);
        }
      }
    }
    dropped.width = 0;
    dropped.height = 0;
    dropped.remove();
    this.#drawings.delete(page);
  }

  #box(index: number): HTMLElement {
    let box = this.#pages.get(index);
    if (!box) {
      box = document.createElement("div");
      box.className = "page";
      box.dataset["page"] = String(index);
      box.setAttribute("aria-hidden", "true");
      this.#layer.append(box);
      this.#pages.set(index, box);
    }
    return box;
  }
}

/** The box of the slot `empty-document`, hidden until the layer places it. */
function emptySlot(): HTMLElement {
  const box = document.createElement("div");
  box.className = "empty-document";
  box.hidden = true;
  const slot = document.createElement("slot");
  slot.name = "empty-document";
  box.append(slot);
  return box;
}

/** A mark of the class `kind` over the box `rect`. */
function mark(rect: Rect, kind: string): HTMLElement {
  const element = document.createElement("div");
  element.className = `mark ${kind}`;
  place(element, rect);
  return element;
}

const HIGHLIGHT_COLORS: Record<string, string> = {
  search: "rgba(250, 204, 21, 0.42)",
  active: "rgba(249, 115, 22, 0.48)",
  note: "rgba(59, 130, 246, 0.28)",
  comment: "rgba(59, 130, 246, 0.28)",
  selection: "rgba(37, 99, 235, 0.28)",
};

/** A custom highlight mark over a placed box in the scroll area. */
function highlightMark(item: Frame["highlights"][number]): HTMLElement {
  const element = mark(item, `highlight ${item.kind}`);
  element.dataset["highlightKind"] = item.kind;
  if (item.id !== null) {
    element.dataset["highlightId"] = item.id;
  }
  element.style.background =
    item.color ?? HIGHLIGHT_COLORS[item.kind] ?? "rgba(250, 204, 21, 0.42)";
  return element;
}

/** Puts `element` on the box `rect` of the area. */
export function place(element: HTMLElement, rect: Rect): void {
  Object.assign(element.style, {
    left: px(rect.left),
    top: px(rect.top),
    width: px(rect.width),
    height: px(rect.height),
  });
}

/** Moves `scroller` to `[left, top]` when `apply` is true (programmatic action or zoom). */
export function syncScroll(
  scroller: HTMLElement,
  [left, top]: readonly [number, number],
  apply: boolean,
): void {
  if (!apply) {
    return;
  }
  if (Math.abs(scroller.scrollTop - top) > 0.5) {
    scroller.scrollTop = top;
  }
  if (Math.abs(scroller.scrollLeft - left) > 0.5) {
    scroller.scrollLeft = left;
  }
}

/**
 * Coalesces rapid `scroll` events on `scroller` to at most once per animation frame
 * (leading + trailing), so 60-120 Hz mobile scrolling never floods the worker.
 */
export function listenToScroll(
  scroller: HTMLElement,
  scheduleFrame: (run: () => void) => void,
  onScroll: (left: number, top: number) => void,
): void {
  let pending = false;
  let dirty = false;
  scroller.addEventListener(
    "scroll",
    () => {
      if (pending) {
        dirty = true;
        return;
      }
      onScroll(scroller.scrollLeft, scroller.scrollTop);
      pending = true;
      scheduleFrame(() => {
        pending = false;
        if (dirty) {
          dirty = false;
          onScroll(scroller.scrollLeft, scroller.scrollTop);
        }
      });
    },
    { passive: true },
  );
}

function px(value: number): string {
  return `${String(value)}px`;
}
