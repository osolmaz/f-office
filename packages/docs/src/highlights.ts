import type { PageRect } from "@f-office/core";
import type { PageBox } from "./layout.js";
import type { HighlightItem } from "./types.js";

const DEFAULT_COLORS: Record<string, string> = {
  search: "rgba(250, 204, 21, 0.42)",
  active: "rgba(249, 115, 22, 0.48)",
  note: "rgba(59, 130, 246, 0.28)",
  comment: "rgba(59, 130, 246, 0.28)",
  selection: "rgba(37, 99, 235, 0.28)",
};

/** Groups highlight items by zero-based page index for O(1) lazy lookup when pages mount. */
export function groupHighlightsByPage(
  items: readonly HighlightItem[],
): Map<number, HighlightItem[]> {
  const byPage = new Map<number, HighlightItem[]>();
  for (const item of items) {
    if (item.rects.length === 0) {
      continue;
    }
    let list = byPage.get(item.page);
    if (!list) {
      list = [];
      byPage.set(item.page, list);
    }
    list.push(item);
  }
  return byPage;
}

/** Resolves the CSS background color for a highlight item. */
export function resolveHighlightColor(item: HighlightItem): string {
  if (item.color) {
    return item.color;
  }
  const kind = item.kind ?? "search";
  return DEFAULT_COLORS[kind] ?? DEFAULT_COLORS.search!;
}

/** Computes target scroll offsets for `FOfficeDocs.scrollTo(page, rect, options)`. */
export function computeScrollTarget(
  box: PageBox,
  rect: PageRect | undefined,
  viewport: {
    scrollTop: number;
    scrollLeft: number;
    width: number;
    height: number;
  },
  padding: number,
  block: "center" | "nearest" | "start" = "center",
): { top: number; left?: number } {
  if (!rect) {
    return { top: Math.max(0, box.top - padding) };
  }
  const scaleX = box.widthPt > 0 ? box.width / box.widthPt : 1;
  const scaleY = box.heightPt > 0 ? box.height / box.heightPt : 1;
  const rectTop = box.top + rect.top * scaleY;
  const rectHeight = rect.height * scaleY;
  const rectLeft = box.left + rect.left * scaleX;
  const rectWidth = rect.width * scaleX;

  let top: number;
  if (block === "start") {
    top = Math.max(0, rectTop - padding);
  } else if (block === "nearest") {
    if (rectTop < viewport.scrollTop + padding) {
      top = Math.max(0, rectTop - padding);
    } else if (rectTop + rectHeight > viewport.scrollTop + viewport.height - padding) {
      top = Math.max(0, rectTop + rectHeight - viewport.height + padding);
    } else {
      top = viewport.scrollTop;
    }
  } else {
    top = Math.max(0, rectTop + rectHeight / 2 - viewport.height / 2);
  }

  let left: number | undefined;
  if (
    rectLeft < viewport.scrollLeft ||
    rectLeft + rectWidth > viewport.scrollLeft + viewport.width
  ) {
    left = Math.max(0, rectLeft + rectWidth / 2 - viewport.width / 2);
  }
  return left === undefined ? { top } : { top, left };
}

/** Renders `items` into a page's `highlightsLayer` DOM element scaled to `box`. */
export function mountHighlightsLayer(
  layer: HTMLDivElement,
  items: readonly HighlightItem[],
  box: PageBox,
): void {
  layer.replaceChildren();
  if (items.length === 0 || box.widthPt <= 0 || box.heightPt <= 0) {
    return;
  }
  const doc = layer.ownerDocument;
  const scaleX = box.width / box.widthPt;
  const scaleY = box.height / box.heightPt;

  for (const item of items) {
    const color = resolveHighlightColor(item);
    const kind = item.kind ?? "search";
    for (const rect of item.rects) {
      const el = doc.createElement("div");
      el.dataset.highlightKind = kind;
      if (item.id !== undefined) {
        el.dataset.highlightId = item.id;
      }
      el.style.position = "absolute";
      el.style.left = `${rect.left * scaleX}px`;
      el.style.top = `${rect.top * scaleY}px`;
      el.style.width = `${Math.max(1, rect.width * scaleX)}px`;
      el.style.height = `${Math.max(1, rect.height * scaleY)}px`;
      el.style.background = color;
      el.style.borderRadius = "2px";
      el.style.pointerEvents = "none";
      el.style.mixBlendMode = "multiply";
      layer.appendChild(el);
    }
  }
}
