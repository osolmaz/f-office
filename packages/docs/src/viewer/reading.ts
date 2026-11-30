import { pageLinkElement } from "./page-links.js";
import { place } from "./pages.js";
import type { Frame, Link, PageLink, ReadingParagraph, Rect } from "./protocol.js";

/** The deepest heading that HTML names, `h6`. */
const DEEPEST_HEADING = 6;

/**
 * The reading layer: for a screen reader, the reading text of each page that the frame shows,
 * as DOM text in a section at the page's box, the headings of the outline as `h1` to `h6` and
 * the other paragraphs as `p`, and the page's hyperlinks after its text, each at the box of its
 * text ({@link pageLinkElement}), which Tab reaches and Enter follows. The sections stand in
 * page order and take no pointer events; the text is clipped out of view, and the links show
 * only their focus ring. A screen reader that moves into a section scrolls its page into view.
 * The layer asks for the text of each page once while the page is shown, and forgets it when
 * the page goes.
 */
export class ReadingLayer {
  readonly #layer = document.createElement("div");
  readonly #read: (page: number) => void;
  readonly #follow: (link: Link) => void;
  readonly #sections = new Map<number, HTMLElement>();
  readonly #asked = new Set<number>();
  #boxes = new Map<number, Rect>();

  /** A layer in `area` that asks for a page's text with `read` and follows a link with
   * `follow`. */
  constructor(
    area: HTMLElement,
    read: (page: number) => void,
    follow: (link: Link) => void,
  ) {
    this.#read = read;
    this.#follow = follow;
    this.#layer.className = "reading";
    area.append(this.#layer);
  }

  /** The pages whose reading text the layer holds, in page order. */
  get held(): number[] {
    return [...this.#sections.keys()].sort((a, b) => a - b);
  }

  /** Places the sections of the frame's pages, asks for the text of the pages that lack one,
   * and removes the sections of the pages that the frame no longer shows. */
  shown(frame: Frame): void {
    this.#boxes = new Map(frame.pages.map((page) => [page.index, page]));
    for (const [index, section] of this.#sections) {
      if (!this.#boxes.has(index)) {
        section.remove();
        this.#sections.delete(index);
      }
    }
    for (const index of this.#asked) {
      if (!this.#boxes.has(index)) {
        this.#asked.delete(index);
      }
    }
    for (const [index, box] of this.#boxes) {
      const section = this.#sections.get(index);
      if (section) {
        place(section, box);
      } else if (!this.#asked.has(index)) {
        this.#asked.add(index);
        this.#read(index);
      }
    }
  }

  /** Takes the reading text and the hyperlinks of a page that the layer asked for and still
   * shows. */
  take(
    page: number,
    paragraphs: readonly ReadingParagraph[],
    links: readonly PageLink[],
  ): void {
    const box = this.#boxes.get(page);
    if (!this.#asked.delete(page) || !box) {
      return;
    }
    const section = document.createElement("section");
    section.dataset["page"] = String(page);
    section.setAttribute("aria-label", `Page ${String(page + 1)}`);
    const text = document.createElement("div");
    text.className = "text";
    text.append(...paragraphs.map(block));
    section.append(text);
    for (const link of links) {
      const element = pageLinkElement(link, this.#follow);
      if (element) {
        section.append(element);
      }
    }
    place(section, box);
    const after = this.held.find((held) => held > page);
    this.#layer.insertBefore(
      section,
      after === undefined ? null : (this.#sections.get(after) ?? null),
    );
    this.#sections.set(page, section);
  }

  /** The first link of the held pages, in the order of the pages and of their text, whose box
   * ends below `top`, a height in the window: where Tab from the pages goes, so that it starts
   * at the view and not on a page above it. */
  linkBelow(top: number): HTMLElement | null {
    for (const page of this.held) {
      const section = this.#sections.get(page);
      for (const link of section?.querySelectorAll<HTMLElement>("a.link") ??
        []) {
        if (link.getBoundingClientRect().bottom > top) {
          return link;
        }
      }
    }
    return null;
  }

  /** Removes every section, for a new document. */
  clear(): void {
    this.#layer.replaceChildren();
    this.#sections.clear();
    this.#asked.clear();
    this.#boxes.clear();
  }
}

/** The element of a paragraph: a heading of its outline level, or a `p`. */
function block(paragraph: ReadingParagraph): HTMLElement {
  const { level, text } = paragraph;
  if (level === null) {
    const element = document.createElement("p");
    element.textContent = text;
    return element;
  }
  const depth = level + 1;
  const element = document.createElement(
    `h${String(Math.min(depth, DEEPEST_HEADING))}`,
  );
  if (depth > DEEPEST_HEADING) {
    element.setAttribute("aria-level", String(depth));
  }
  element.textContent = text;
  return element;
}
