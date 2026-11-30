import type { PrintCopy } from "./print-copies.js";

/** Points an inch. */
const POINTS_PER_INCH = 72;

/** The line of a sheet whose page has no print copy. */
export function missingLine(page: number): string {
  return `Page ${String(page + 1)} is not ready to print here. Use File, Print in the viewer to print every page.`;
}

/**
 * The sheets of the browser's own Print: one for each page of the document, the page's print
 * copy at the page's own size, or else the line that asks for File, Print. Only the print
 * stylesheet shows them, each on a sheet of its own; the screen and screen readers do not.
 */
export class PrintSheets {
  /** The element that holds the sheets. */
  readonly element = document.createElement("div");
  #urls: string[] = [];

  constructor() {
    this.element.className = "print";
    this.element.setAttribute("aria-hidden", "true");
  }

  /** Starts the sheets of a document of `pageCount` pages, each with its line, and gives up
   * the copies of the document before. */
  clear(pageCount: number): void {
    for (const url of this.#urls) {
      URL.revokeObjectURL(url);
    }
    this.#urls = [];
    this.element.replaceChildren(
      ...Array.from({ length: pageCount }, (_, page) => {
        const line = document.createElement("p");
        line.className = "sheet";
        line.textContent = missingLine(page);
        return line;
      }),
    );
  }

  /** Grows or trims the sheet slots as incremental pagination discovers more pages, keeping any
   * already-rendered sheets intact. */
  resize(pageCount: number): void {
    const current = this.element.children.length;
    if (pageCount > current) {
      for (let page = current; page < pageCount; page += 1) {
        const line = document.createElement("p");
        line.className = "sheet";
        line.textContent = missingLine(page);
        this.element.append(line);
      }
    } else if (pageCount < current) {
      while (this.element.children.length > pageCount) {
        this.element.lastElementChild?.remove();
      }
    }
  }

  /** Puts a page's print copy on its sheet, at the page's size in points. */
  take(copy: PrintCopy): void {
    const sheet = this.element.children.item(copy.page);
    if (!sheet) {
      return;
    }
    const url = URL.createObjectURL(copy.blob);
    this.#urls.push(url);
    const image = document.createElement("img");
    image.className = "sheet";
    image.alt = "";
    image.src = url;
    const points = (pixels: number) =>
      `${String((pixels / copy.dpi) * POINTS_PER_INCH)}pt`;
    image.style.width = points(copy.width);
    sheet.replaceWith(image);
  }
}
