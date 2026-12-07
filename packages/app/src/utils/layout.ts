/** The workspace rail's narrowest, widest and default widths in CSS pixels. */
export const RAIL_MIN_WIDTH = 216;
export const RAIL_MAX_WIDTH = 400;
export const RAIL_DEFAULT_WIDTH = 264;

/** The notes pane's width, and the narrowest canvas that a docked pane leaves. */
export const NOTES_WIDTH = 320;
export const MIN_CANVAS_WIDTH = 560;

/** A rail width rounded and kept between the narrowest and widest; the default for no number. */
export function clampRailWidth(px: number): number {
  if (!Number.isFinite(px)) {
    return RAIL_DEFAULT_WIDTH;
  }
  return Math.min(RAIL_MAX_WIDTH, Math.max(RAIL_MIN_WIDTH, Math.round(px)));
}

/** The rail width that local storage keeps, or the default. */
export function parseRailWidth(raw: string | null): number {
  if (raw === null || raw.trim().length === 0) {
    return RAIL_DEFAULT_WIDTH;
  }
  return clampRailWidth(Number(raw));
}

/** The rail width after a resize key: arrows move 8 px, 32 px with Shift; Home and End go to the ends. */
export function railWidthForKey(key: string, shift: boolean, width: number): number | null {
  const step = shift ? 32 : 8;
  switch (key) {
    case "ArrowLeft":
      return clampRailWidth(width - step);
    case "ArrowRight":
      return clampRailWidth(width + step);
    case "Home":
      return RAIL_MIN_WIDTH;
    case "End":
      return RAIL_MAX_WIDTH;
    default:
      return null;
  }
}

/** Whether a pane of `paneWidth` docks beside the canvas: only if the canvas keeps its minimum. */
export function canDock(availableWidth: number, paneWidth: number, minCanvas = MIN_CANVAS_WIDTH): boolean {
  return availableWidth - paneWidth >= minCanvas;
}

/**
 * The item that a key moves the focus to in a list of `count`: the arrows of the list's
 * orientation wrap, and Home and End go to the ends.
 */
export function rovingIndex(
  key: string,
  index: number,
  count: number,
  orientation: "horizontal" | "vertical" = "horizontal",
): number | null {
  if (count <= 0) {
    return null;
  }
  const next = orientation === "vertical" ? "ArrowDown" : "ArrowRight";
  const previous = orientation === "vertical" ? "ArrowUp" : "ArrowLeft";
  switch (key) {
    case next:
      return (index + 1) % count;
    case previous:
      return (index - 1 + count) % count;
    case "Home":
      return 0;
    case "End":
      return count - 1;
    default:
      return null;
  }
}

/**
 * The split slider's position (0 to 1) after a key: arrows move 5%, 20% with Shift, Page Up and
 * Page Down move 20%, and Home and End go to the ends.
 */
export function sliderValueForKey(key: string, shift: boolean, value: number): number | null {
  const step = shift ? 0.2 : 0.05;
  const clamp = (next: number) => Math.min(1, Math.max(0, Math.round(next * 1000) / 1000));
  switch (key) {
    case "ArrowLeft":
    case "ArrowDown":
      return clamp(value - step);
    case "ArrowRight":
    case "ArrowUp":
      return clamp(value + step);
    case "PageDown":
      return clamp(value - 0.2);
    case "PageUp":
      return clamp(value + 0.2);
    case "Home":
      return 0;
    case "End":
      return 1;
    default:
      return null;
  }
}

/** Moves `fromId` before or after `toId` in the open documents' order; the order stays when either is missing. */
export function moveInOrder(
  order: readonly string[],
  fromId: string,
  toId: string,
  after: boolean,
): string[] {
  if (fromId === toId || !order.includes(fromId) || !order.includes(toId)) {
    return [...order];
  }
  const rest = order.filter((id) => id !== fromId);
  const target = rest.indexOf(toId);
  rest.splice(after ? target + 1 : target, 0, fromId);
  return rest;
}
