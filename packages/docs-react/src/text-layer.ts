import type { BackendLineBox } from "@f-office/docs/backend";

const FONT_FAMILY = 'system-ui, -apple-system, "Segoe UI", sans-serif';
const FONT_SIZE_RATIO = 0.84;

let measureCtx: CanvasRenderingContext2D | null | undefined;
const widthCache = new Map<string, number>();

function getMeasureContext(): CanvasRenderingContext2D | null {
  if (measureCtx !== undefined) {
    return measureCtx;
  }
  if (typeof document === "undefined") {
    measureCtx = null;
    return null;
  }
  try {
    const canvas = document.createElement("canvas");
    measureCtx = canvas.getContext("2d");
  } catch {
    measureCtx = null;
  }
  return measureCtx;
}

/** Font size in CSS px chosen for an invisible text-layer line of height `heightPx`. */
export function textLayerFontSizePx(heightPx: number): number {
  return Math.max(4, heightPx * FONT_SIZE_RATIO);
}

/**
 * Horizontal `scaleX` factor that stretches `text` at `fontSizePx` to match `targetWidthPx`.
 * Falls back to `1` when Canvas 2D measurement is unavailable (e.g. happy-dom) or text is empty.
 */
export function measureLineScaleX(
  text: string,
  fontSizePx: number,
  targetWidthPx: number,
): number {
  if (!text || targetWidthPx <= 0 || fontSizePx <= 0) {
    return 1;
  }
  const ctx = getMeasureContext();
  if (!ctx) {
    return 1;
  }
  const roundedFont = Math.round(fontSizePx * 4) / 4;
  const cacheKey = `${String(roundedFont)}\0${text}`;
  let measured = widthCache.get(cacheKey);
  if (measured === undefined) {
    ctx.font = `${String(roundedFont)}px ${FONT_FAMILY}`;
    measured = ctx.measureText(text).width;
    if (widthCache.size > 4_000) {
      widthCache.clear();
    }
    widthCache.set(cacheKey, measured);
  }
  if (!Number.isFinite(measured) || measured <= 0) {
    return 1;
  }
  const raw = targetWidthPx / measured;
  return Math.min(4, Math.max(0.25, raw));
}

/**
 * Separator placed after line `index` so native Cmd/Ctrl+C joins wrapped lines of the same
 * paragraph with a space and separates distinct blocks with a newline.
 */
export function lineCopySeparator(
  lines: readonly BackendLineBox[],
  index: number,
): string {
  const current = lines[index];
  const next = lines[index + 1];
  if (!current || !next) {
    return "";
  }
  if (current.address && next.address && current.address === next.address) {
    return current.text.endsWith("-") || current.text.endsWith(" ") ? "" : " ";
  }
  return "\n";
}

export interface NativeSelectionSummary {
  readonly page: number;
  readonly addresses: string[];
  readonly preview: string;
}

/**
 * Collects unique `foffice` addresses and the normalized text preview from a browser `Selection`
 * anchored inside `container`. Returns `null` if the selection is empty or outside `container`.
 */
export function extractSelectionFromDom(
  selection: Selection | null,
  container: HTMLElement | null,
): NativeSelectionSummary | null {
  if (
    !selection ||
    !container ||
    selection.isCollapsed ||
    selection.rangeCount === 0
  ) {
    return null;
  }
  const rawText = selection.toString();
  const normalized = rawText.replace(/\s+/g, " ").trim();
  if (!normalized) {
    return null;
  }

  const range = selection.getRangeAt(0);
  if (!container.contains(range.commonAncestorContainer)) {
    return null;
  }

  const seen = new Set<string>();
  const addresses: string[] = [];
  let firstPage = 1;
  let foundPage = false;

  const nodes = container.querySelectorAll<HTMLElement>("[data-foffice-line]");
  for (const node of nodes) {
    let intersects: boolean;
    try {
      intersects = range.intersectsNode(node);
    } catch {
      intersects = false;
    }
    if (!intersects) {
      continue;
    }
    if (!foundPage) {
      const pageAttr = Number(node.dataset.fofficePage);
      if (Number.isInteger(pageAttr) && pageAttr >= 1) {
        firstPage = pageAttr;
        foundPage = true;
      }
    }
    const addr = node.dataset.fofficeAddress;
    if (addr && !seen.has(addr)) {
      seen.add(addr);
      addresses.push(addr);
    }
  }

  return {
    page: firstPage,
    addresses,
    preview: normalized.slice(0, 120),
  };
}
