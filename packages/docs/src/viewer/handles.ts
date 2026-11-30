import type { Frame, Rect } from "./protocol.js";

/** How far above the selection's start the Copy button stands, in CSS pixels. */
const COPY_RISE = 44;

/**
 * The handles of a touch selection: one at the caret of each end of the selection, and a Copy
 * button above the selection, for a screen without keys. The handles only show where the
 * frame's carets are; a press on one goes to the core through the pointer's events, as a press
 * on the hit kind `start-handle` or `end-handle`, and the core moves that end.
 */
export class Handles {
  readonly #layer = document.createElement("div");
  readonly #ends: readonly [HTMLElement, HTMLElement];
  readonly #copy = document.createElement("button");

  /** Handles in `area`, the scroll area, whose Copy button calls `copy`. */
  constructor(area: HTMLElement, copy: () => void) {
    this.#ends = [handle("start"), handle("end")];
    this.#copy.type = "button";
    this.#copy.className = "copy";
    this.#copy.textContent = "Copy";
    this.#copy.addEventListener("pointerdown", (event) => {
      event.stopPropagation();
    });
    this.#copy.addEventListener("click", () => {
      copy();
    });
    this.#layer.className = "handles";
    this.#layer.hidden = true;
    this.#layer.append(...this.#ends, this.#copy);
    area.append(this.#layer);
  }

  /** Puts the handles at the carets of `frame`'s selection while `active` is set, and hides
   * them otherwise. */
  show(frame: Frame, active: boolean): void {
    const carets = frame.selectionEnds;
    const [start, end] = carets;
    this.#layer.hidden = !active || (!start && !end);
    this.#ends.forEach((element, index) => {
      const caret = carets[index] ?? null;
      element.hidden = caret === null;
      if (caret) {
        place(element, caret);
      }
    });
    const above = start ?? end;
    if (above) {
      this.#copy.style.left = `${String(above.left)}px`;
      this.#copy.style.top = `${String(Math.max(0, above.top - COPY_RISE))}px`;
    }
  }
}

/** The handle of the selection's `side`: a line as tall as the caret with a round knob, above
 * the start and below the end. */
function handle(side: "start" | "end"): HTMLElement {
  const element = document.createElement("div");
  element.className = `handle ${side}`;
  element.setAttribute("aria-hidden", "true");
  const knob = document.createElement("div");
  knob.className = "knob";
  element.append(knob);
  return element;
}

/** Puts a handle on the caret `caret`: at its left edge, as tall as it, or for the caret of a
 * turned line, which has no height, at its top edge, as wide as it. */
function place(element: HTMLElement, caret: Rect): void {
  const across = caret.height === 0 && caret.width > 0;
  element.classList.toggle("across", across);
  element.style.left = `${String(caret.left)}px`;
  element.style.top = `${String(caret.top)}px`;
  element.style.height = across ? "" : `${String(caret.height)}px`;
  element.style.width = across ? `${String(caret.width)}px` : "";
}
