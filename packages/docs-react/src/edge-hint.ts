/** The vertical extent of one edited block in the scroll content, in CSS pixels. */
export interface EditSpan {
  /** The page of the block, counted from 1. */
  readonly page: number;
  readonly top: number;
  readonly bottom: number;
}

/** The hint at the canvas edge that points at an edit outside the viewport. */
export interface EdgeHint {
  readonly direction: "above" | "below";
  readonly page: number;
  readonly target: EditSpan;
}

/**
 * The edge hint for edits that lie wholly outside the viewport `[viewTop, viewBottom)`, or null
 * when there is no edit or any edit is at least partly in view. With edits on both sides, the
 * hint points at the nearer one.
 */
export function edgeHintFor(
  spans: readonly EditSpan[],
  viewTop: number,
  viewBottom: number,
): EdgeHint | null {
  let above: EditSpan | null = null;
  let below: EditSpan | null = null;
  for (const span of spans) {
    if (span.bottom > viewTop && span.top < viewBottom) {
      return null;
    }
    if (span.bottom <= viewTop) {
      if (above === null || span.bottom > above.bottom) {
        above = span;
      }
    } else if (below === null || span.top < below.top) {
      below = span;
    }
  }
  if (above !== null && below !== null) {
    return viewTop - above.bottom <= below.top - viewBottom
      ? { direction: "above", page: above.page, target: above }
      : { direction: "below", page: below.page, target: below };
  }
  if (above !== null) {
    return { direction: "above", page: above.page, target: above };
  }
  if (below !== null) {
    return { direction: "below", page: below.page, target: below };
  }
  return null;
}

/** The arrow of a hint: `↑` above the viewport, `↓` below it. */
export function edgeHintArrow(hint: EdgeHint): string {
  return hint.direction === "above" ? "↑" : "↓";
}

/** The words of a hint after its arrow, such as `Edited above · p4`. */
export function edgeHintText(hint: EdgeHint): string {
  return `Edited ${hint.direction} · p${String(hint.page)}`;
}

/** The whole label of a hint, such as `↑ Edited above · p4`. */
export function edgeHintLabel(hint: EdgeHint): string {
  return `${edgeHintArrow(hint)} ${edgeHintText(hint)}`;
}

/** The scroll position that puts `span` in the middle of a viewport of `viewHeight`. */
export function centeredScrollTop(span: EditSpan, viewHeight: number): number {
  const middle = (span.top + span.bottom) / 2;
  return Math.max(0, Math.round(middle - viewHeight / 2));
}
