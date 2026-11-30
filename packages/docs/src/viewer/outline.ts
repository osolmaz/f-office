import type { OutlineEntry } from "./protocol.js";

/** The width of the element below which the outline lies over the pages, in CSS pixels. */
export const NARROW = 640;

const ARROW =
  '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 12H5m6-6-6 6 6 6"/></svg>';
const LIST =
  '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 6h16M4 12h10M4 18h13"/></svg>';

function iconButton(icon: string, label: string, className: string) {
  const control = document.createElement("button");
  control.type = "button";
  control.className = className;
  control.title = label;
  control.setAttribute("aria-label", label);
  control.innerHTML = icon;
  return control;
}

/**
 * The outline of the element: a side panel with the headings of the document, each a button
 * that goes to its first line, the heading at the top of the view as a filled pill, at once for
 * the heading that the reader chose, and a back arrow that
 * closes it to one button at the top left of the pages, the part `outline-open`, which a host
 * page may hide to show its own. It starts collapsed by default on every open and opens when
 * the reader presses its button (or the host sets `outlineOpen = true`); below {@link NARROW}
 * pixels it lies over the pages and closes when a heading is chosen.
 */
export class OutlinePanel {
  readonly aside = document.createElement("aside");
  readonly toggle = iconButton(LIST, "Show outline", "outline-open");
  readonly #nav = document.createElement("nav");
  readonly #changed: (open: boolean) => void;
  #narrow = false;

  /** A panel that tells `changed` each time it opens or closes. */
  constructor(changed: (open: boolean) => void) {
    this.#changed = changed;
    const close = iconButton(ARROW, "Hide outline", "outline-close");
    const title = document.createElement("h2");
    title.textContent = "Outline";
    const top = document.createElement("div");
    top.className = "outline-top";
    top.append(close, title);
    this.#nav.setAttribute("aria-label", "Outline");
    this.aside.append(top, this.#nav);
    this.aside.hidden = true;
    this.toggle.hidden = true;
    this.toggle.setAttribute("part", "outline-open");
    close.addEventListener("click", () => {
      this.setOpen(false);
      this.toggle.focus();
    });
    this.toggle.addEventListener("click", () => {
      this.setOpen(true);
    });
  }

  /** Whether the panel is open. */
  get open(): boolean {
    return !this.aside.hidden;
  }

  /** Opens or closes the panel. */
  setOpen(open: boolean): void {
    if (open === this.open) {
      return;
    }
    this.aside.hidden = !open;
    this.toggle.hidden = open;
    this.#changed(open);
  }

  /** Lists the headings of a new document, each going to its first line with `go`, which takes
   * its index in the outline, leaving the panel collapsed by default until opened. */
  fill(
    outline: readonly OutlineEntry[],
    width: number,
    go: (index: number) => void,
  ): void {
    this.update(outline, width, go);
    this.setOpen(false);
    this.toggle.hidden = false;
  }

  /** Updates the heading list while incremental pagination streams without altering `this.open`. */
  update(
    outline: readonly OutlineEntry[],
    width: number,
    go: (index: number) => void,
  ): void {
    this.#narrow = width < NARROW;
    const entries = outline.map((entry, index) => {
      const control = document.createElement("button");
      control.type = "button";
      control.textContent = entry.text;
      control.style.setProperty("--level", String(entry.level));
      control.dataset["heading"] = String(index);
      control.addEventListener("click", () => {
        this.mark(index);
        go(index);
        if (this.#narrow) {
          this.setOpen(false);
        }
      });
      return control;
    });
    const empty = document.createElement("p");
    empty.className = "outline-empty";
    empty.textContent = "This document has no headings.";
    this.#nav.replaceChildren(...(entries.length > 0 ? entries : [empty]));
  }

  /** Marks the heading of index `current` in the outline, or none for null. */
  mark(current: number | null): void {
    const entries = this.#nav.querySelectorAll<HTMLButtonElement>(
      "button[data-heading]",
    );
    for (const [index, entry] of entries.entries()) {
      entry.setAttribute("aria-current", String(index === current));
    }
  }
}
