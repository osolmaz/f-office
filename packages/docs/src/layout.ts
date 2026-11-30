import type { PageSizePoints, PixelRegion } from "@f-office/core";

/** Standard CSS pixels per typographic point (96 CSS px/in / 72 pt/in). */
export const CSS_PX_PER_PT = 96 / 72;

/** Positioned page slot inside the virtualized viewer canvas. */
export interface PageBox {
  readonly index: number;
  readonly widthPt: number;
  readonly heightPt: number;
  readonly top: number;
  readonly left: number;
  readonly width: number;
  readonly height: number;
}

/** Complete vertical layout of all pages in the scroll container. */
export interface DocumentLayout {
  readonly pages: readonly PageBox[];
  readonly totalHeight: number;
  readonly totalWidth: number;
  readonly zoom: number;
}

/** A single device-pixel tile to render for a page. */
export interface TileDescriptor {
  readonly key: string;
  readonly page: number;
  readonly col: number;
  readonly row: number;
  readonly dpi: number;
  readonly region: PixelRegion;
  /** CSS position relative to the page slot's top-left corner. */
  readonly cssLeft: number;
  readonly cssTop: number;
  readonly cssWidth: number;
  readonly cssHeight: number;
}

/** Computes the vertical stack geometry for all pages at `zoom`. */
export function computePageLayout(
  pageSizes: readonly PageSizePoints[],
  zoom: number,
  pageGap: number,
  padding: number,
  containerWidth: number,
): DocumentLayout {
  const pages: PageBox[] = [];
  let y = padding;
  let maxPageWidth = 0;

  for (let i = 0; i < pageSizes.length; i += 1) {
    const size = pageSizes[i]!;
    const width = Math.max(1, size.width * CSS_PX_PER_PT * zoom);
    const height = Math.max(1, size.height * CSS_PX_PER_PT * zoom);
    if (width > maxPageWidth) {
      maxPageWidth = width;
    }
    const contentWidth = Math.max(containerWidth, width + padding * 2);
    const left = Math.max(padding, (contentWidth - width) / 2);
    pages.push({
      index: i,
      widthPt: size.width,
      heightPt: size.height,
      top: y,
      left,
      width,
      height,
    });
    y += height + pageGap;
  }

  const totalHeight =
    pages.length > 0 ? y - pageGap + padding : padding * 2;
  const totalWidth = Math.max(containerWidth, maxPageWidth + padding * 2);
  return { pages, totalHeight, totalWidth, zoom };
}

/**
 * Computes the effective zoom scale for `"fit-width"` or `"fit-page"` modes clamped to
 * `[minZoom, maxZoom]`.
 */
export function computeFitZoom(
  pageSize: PageSizePoints,
  containerWidth: number,
  containerHeight: number,
  mode: "fit-width" | "fit-page",
  padding: number,
  minZoom: number,
  maxZoom: number,
): number {
  const availW = Math.max(64, containerWidth - padding * 2);
  const availH = Math.max(64, containerHeight - padding * 2);
  const baseW = Math.max(1, pageSize.width * CSS_PX_PER_PT);
  const baseH = Math.max(1, pageSize.height * CSS_PX_PER_PT);
  const scaleW = availW / baseW;
  const raw = mode === "fit-page" ? Math.min(scaleW, availH / baseH) : scaleW;
  return Math.min(maxZoom, Math.max(minZoom, raw));
}

/**
 * Returns the inclusive `[first, last]` range of pages intersecting
 * `[scrollTop - overscanPx, scrollTop + viewportHeight + overscanPx]` in O(log N) time,
 * or `null` when the document has no pages.
 */
export function computeVisiblePages(
  layout: DocumentLayout,
  scrollTop: number,
  viewportHeight: number,
  overscanPx: number,
): { first: number; last: number } | null {
  const { pages } = layout;
  if (pages.length === 0) {
    return null;
  }
  const minY = scrollTop - overscanPx;
  const maxY = scrollTop + viewportHeight + overscanPx;

  // Binary search for the first page whose bottom >= minY.
  let lo = 0;
  let hi = pages.length - 1;
  let first = pages.length - 1;
  while (lo <= hi) {
    const mid = (lo + hi) >>> 1;
    const p = pages[mid]!;
    if (p.top + p.height >= minY) {
      first = mid;
      hi = mid - 1;
    } else {
      lo = mid + 1;
    }
  }

  let last = first;
  while (last + 1 < pages.length && pages[last + 1]!.top <= maxY) {
    last += 1;
  }
  return { first, last };
}

/** Returns the zero-based page index closest to the vertical midpoint of the viewport. */
export function computeCurrentPage(
  layout: DocumentLayout,
  scrollTop: number,
  viewportHeight: number,
): number {
  const { pages } = layout;
  if (pages.length === 0) {
    return 0;
  }
  const midY = scrollTop + viewportHeight * 0.35;
  let lo = 0;
  let hi = pages.length - 1;
  let best = 0;
  while (lo <= hi) {
    const mid = (lo + hi) >>> 1;
    const p = pages[mid]!;
    if (p.top <= midY) {
      best = mid;
      lo = mid + 1;
    } else {
      hi = mid - 1;
    }
  }
  return best;
}

/**
 * Computes the device-pixel tile descriptors intersecting the visible viewport for `page`.
 */
export function computeVisibleTiles(
  page: PageBox,
  zoom: number,
  dpr: number,
  tileSize: number,
  viewportTop: number,
  viewportBottom: number,
  viewportLeft: number,
  viewportRight: number,
): TileDescriptor[] {
  const dpi = Math.max(18, Math.round(96 * zoom * dpr));
  const fullPxW = Math.max(1, Math.round((page.widthPt / 72) * dpi));
  const fullPxH = Math.max(1, Math.round((page.heightPt / 72) * dpi));
  const pxPerCssX = fullPxW / page.width;
  const pxPerCssY = fullPxH / page.height;

  const visLeftCss = Math.max(0, viewportLeft - page.left);
  const visRightCss = Math.min(page.width, viewportRight - page.left);
  const visTopCss = Math.max(0, viewportTop - page.top);
  const visBottomCss = Math.min(page.height, viewportBottom - page.top);

  if (visRightCss <= visLeftCss || visBottomCss <= visTopCss) {
    return [];
  }

  const startCol = Math.max(0, Math.floor((visLeftCss * pxPerCssX) / tileSize));
  const endCol = Math.min(
    Math.ceil(fullPxW / tileSize) - 1,
    Math.floor((visRightCss * pxPerCssX) / tileSize),
  );
  const startRow = Math.max(0, Math.floor((visTopCss * pxPerCssY) / tileSize));
  const endRow = Math.min(
    Math.ceil(fullPxH / tileSize) - 1,
    Math.floor((visBottomCss * pxPerCssY) / tileSize),
  );

  const tiles: TileDescriptor[] = [];
  for (let row = startRow; row <= endRow; row += 1) {
    const y = row * tileSize;
    const height = Math.min(tileSize, fullPxH - y);
    if (height <= 0) {
      continue;
    }
    for (let col = startCol; col <= endCol; col += 1) {
      const x = col * tileSize;
      const width = Math.min(tileSize, fullPxW - x);
      if (width <= 0) {
        continue;
      }
      tiles.push({
        key: `${page.index}@${dpi}:${col},${row}`,
        page: page.index,
        col,
        row,
        dpi,
        region: { x, y, width, height },
        cssLeft: x / pxPerCssX,
        cssTop: y / pxPerCssY,
        cssWidth: width / pxPerCssX,
        cssHeight: height / pxPerCssY,
      });
    }
  }
  return tiles;
}

/** Bounded LRU cache for rendered tile entries with deterministic eviction callbacks. */
export class LruTileCache<T> {
  readonly #limit: number;
  readonly #onEvict: ((key: string, value: T) => void) | undefined;
  readonly #entries = new Map<string, T>();

  constructor(limit: number, onEvict?: (key: string, value: T) => void) {
    this.#limit = Math.max(1, Math.floor(limit));
    this.#onEvict = onEvict;
  }

  get size(): number {
    return this.#entries.size;
  }

  has(key: string): boolean {
    return this.#entries.has(key);
  }

  get(key: string): T | undefined {
    const value = this.#entries.get(key);
    if (value !== undefined) {
      this.#entries.delete(key);
      this.#entries.set(key, value);
    }
    return value;
  }

  set(key: string, value: T): void {
    if (this.#entries.has(key)) {
      this.#entries.delete(key);
    }
    this.#entries.set(key, value);
    while (this.#entries.size > this.#limit) {
      const oldestKey = this.#entries.keys().next().value;
      if (oldestKey === undefined) {
        break;
      }
      const oldestValue = this.#entries.get(oldestKey)!;
      this.#entries.delete(oldestKey);
      this.#onEvict?.(oldestKey, oldestValue);
    }
  }

  delete(key: string): boolean {
    const value = this.#entries.get(key);
    if (value === undefined) {
      return false;
    }
    this.#entries.delete(key);
    this.#onEvict?.(key, value);
    return true;
  }

  clear(): void {
    if (this.#onEvict) {
      for (const [key, value] of this.#entries) {
        this.#onEvict(key, value);
      }
    }
    this.#entries.clear();
  }
}
