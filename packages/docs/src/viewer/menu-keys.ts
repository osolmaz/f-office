import type { Rect } from "./protocol.js";

/** How far from the top left corner of the pages' viewport the keyboard opens the page menu
 * while nothing is selected, in CSS pixels. */
const CORNER = 16;

/** A point in the window, in CSS pixels. */
export type WindowPoint = { readonly x: number; readonly y: number };

/**
 * The point in the window where Shift+F10 or the menu key opens the page menu, as Word opens
 * its menu at the text cursor: below the end caret of the selection `ends`, whose places are in
 * the pages' area at `area`, or near the top left corner of the pages' viewport `viewport` while
 * nothing is selected.
 */
export function keyMenuPoint(
  ends: readonly (Rect | null)[],
  area: DOMRect,
  viewport: DOMRect,
): WindowPoint {
  const caret = ends[1] ?? ends[0] ?? null;
  if (!caret) {
    return { x: viewport.left + CORNER, y: viewport.top + CORNER };
  }
  return {
    x: area.left + caret.left,
    y: area.top + caret.top + caret.height,
  };
}

/** Whether the `contextmenu` event `event` came from the keyboard: it went to the focused
 * selection mirror `mirror`, or it is a pointer event of no pointer. */
export function fromKeyboard(event: MouseEvent, mirror: HTMLElement): boolean {
  return (
    event.target === mirror ||
    ("pointerType" in event && event.pointerType === "")
  );
}
