import {
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type RefObject,
} from "react";

export const ZOOM_MIN = 0.5;
export const ZOOM_MAX = 2.5;

/** The power of e by which one CSS pixel of a wheel's vertical delta divides the zoom. */
const WHEEL_ZOOM = 0.01;
/** Cap per wheel event in CSS pixels so mouse-wheel notches zoom ~28% while trackpad pinches stay smooth. */
const LARGEST_DELTA = 25;
/** One line in CSS pixels for `DOM_DELTA_LINE` wheel events. */
const LINE_PX = 16;
/** Default settle delay before requesting sharper PNG pages at the new DPI. */
export const DPI_DEBOUNCE_MS = 150;

/** Clamps a zoom factor to `[ZOOM_MIN, ZOOM_MAX]` with enough precision for smooth trackpad pinch. */
export function clampZoom(factor: number): number {
  return Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, Number(factor.toFixed(3))));
}

/**
 * Computes the continuous multiplicative zoom scale for one `ctrlKey`/`metaKey` wheel event.
 * Matches `@f-office/docs`'s Wasm viewer (`gesture.ts`): small trackpad pinch deltas zoom smoothly
 * while large mouse-wheel notches are capped at ~28%.
 */
export function wheelZoomScale(
  deltaY: number,
  deltaMode: number,
  pageHeight: number,
): number {
  const unit = deltaMode === 1 ? LINE_PX : deltaMode === 2 ? pageHeight : 1;
  const delta = Math.min(
    LARGEST_DELTA,
    Math.max(-LARGEST_DELTA, deltaY * unit),
  );
  return Math.exp(-delta * WHEEL_ZOOM);
}

/** A document point tied to a specific page and viewport offset so zoom keeps it stationary. */
export interface ZoomAnchor {
  readonly pageNum: number;
  /** Horizontal position across the page (`0` = left edge, `1` = right edge; may lie outside `[0, 1]` in margins). */
  readonly normX: number;
  /** Vertical position down the page (`0` = top edge, `1` = bottom edge; may lie outside `[0, 1]` in page gaps). */
  readonly normY: number;
  /** Offset from the scroller's left edge in CSS pixels. */
  readonly viewportX: number;
  /** Offset from the scroller's top edge in CSS pixels. */
  readonly viewportY: number;
}

/**
 * Captures the normalized document coordinates under `(clientX, clientY)` relative to `scroller`.
 * Picks the page containing `clientY`, or the vertically nearest page if the pointer is in a gap.
 */
export function captureZoomAnchor(
  scroller: HTMLElement,
  pages: ReadonlyMap<number, HTMLElement>,
  clientX: number,
  clientY: number,
): ZoomAnchor | null {
  if (pages.size === 0) {
    return null;
  }
  const scrollerRect = scroller.getBoundingClientRect();
  let bestPageNum: number | null = null;
  let bestRect: DOMRect | null = null;
  let bestDistance = Number.POSITIVE_INFINITY;

  for (const [pageNum, el] of pages) {
    const rect = el.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) {
      continue;
    }
    const distance =
      clientY < rect.top
        ? rect.top - clientY
        : clientY > rect.bottom
          ? clientY - rect.bottom
          : 0;
    if (distance < bestDistance) {
      bestDistance = distance;
      bestPageNum = pageNum;
      bestRect = rect;
      if (distance === 0) {
        break;
      }
    }
  }

  if (bestPageNum === null || bestRect === null) {
    return null;
  }

  return {
    pageNum: bestPageNum,
    normX: (clientX - bestRect.left) / bestRect.width,
    normY: (clientY - bestRect.top) / bestRect.height,
    viewportX: clientX - scrollerRect.left,
    viewportY: clientY - scrollerRect.top,
  };
}

/** Captures the document point at the center of `scroller`'s visible viewport. */
export function captureViewportCenterAnchor(
  scroller: HTMLElement,
  pages: ReadonlyMap<number, HTMLElement>,
): ZoomAnchor | null {
  const rect = scroller.getBoundingClientRect();
  if (rect.width <= 0 || rect.height <= 0) {
    return null;
  }
  return captureZoomAnchor(
    scroller,
    pages,
    rect.left + rect.width / 2,
    rect.top + rect.height / 2,
  );
}

/**
 * Adjusts `scroller.scrollLeft` and `scroller.scrollTop` right after page dimensions update for
 * the new zoom so the anchored page coordinates stay at `(anchor.viewportX, anchor.viewportY)`.
 */
export function applyZoomAnchor(
  scroller: HTMLElement,
  pages: ReadonlyMap<number, HTMLElement>,
  anchor: ZoomAnchor,
): void {
  const pageEl = pages.get(anchor.pageNum);
  if (!pageEl) {
    return;
  }
  const scrollerRect = scroller.getBoundingClientRect();
  const pageRect = pageEl.getBoundingClientRect();
  if (pageRect.width <= 0 || pageRect.height <= 0) {
    return;
  }
  const currentX =
    pageRect.left - scrollerRect.left + anchor.normX * pageRect.width;
  const currentY =
    pageRect.top - scrollerRect.top + anchor.normY * pageRect.height;
  const deltaX = currentX - anchor.viewportX;
  const deltaY = currentY - anchor.viewportY;
  if (Math.abs(deltaX) > 0.25) {
    scroller.scrollLeft += deltaX;
  }
  if (Math.abs(deltaY) > 0.25) {
    scroller.scrollTop += deltaY;
  }
}

/** Computes the server render DPI for a given zoom factor and device pixel ratio. */
export function targetRenderDpi(zoom: number, dpr: number): number {
  return Math.round(Math.min(300, Math.max(96, 96 * zoom * dpr)));
}

/**
 * Debounces PNG render DPI upgrades during rapid pinch-zoom gestures and keeps a high-water mark
 * per `resetKey` (e.g. `${docId}:${rev}`):
 * - Zooming IN debounces by `delayMs` so bitmaps scale at 60fps and fetch sharper PNGs once settled.
 * - Zooming OUT keeps the already-decoded higher-DPI PNG (zero network request, zero swap/blink).
 * - When `resetKey` changes (document edited or switched), DPI resets cleanly to the current zoom.
 */
export function useDebouncedDpi(
  zoom: number,
  resetKey?: string,
  delayMs = DPI_DEBOUNCE_MS,
): number {
  const dpr =
    typeof window !== "undefined"
      ? Math.min(window.devicePixelRatio || 1, 2)
      : 1;
  const target = targetRenderDpi(zoom, dpr);
  const [state, setState] = useState<{
    readonly key: string | undefined;
    readonly dpi: number;
  }>({ key: resetKey, dpi: target });

  const effectiveDpi = state.key === resetKey ? state.dpi : target;

  useEffect(() => {
    if (state.key !== resetKey) {
      const timer = window.setTimeout(() => {
        setState({ key: resetKey, dpi: target });
      }, 0);
      return () => window.clearTimeout(timer);
    }
    if (target <= state.dpi) {
      return;
    }
    const timer = window.setTimeout(() => {
      setState({ key: resetKey, dpi: target });
    }, delayMs);
    return () => window.clearTimeout(timer);
  }, [target, resetKey, state.key, state.dpi, delayMs]);

  return effectiveDpi;
}

type SafariGestureEvent = Event & {
  readonly scale: number;
  readonly clientX: number;
  readonly clientY: number;
};

export interface UseAnchoredZoomOptions {
  readonly scrollerRef: RefObject<HTMLElement | null>;
  readonly pageRefs: RefObject<ReadonlyMap<number, HTMLElement>>;
  readonly zoom: number;
  readonly onZoomChange?: (zoom: number) => void;
  /** Re-seeds the viewport-center anchor when pages load or change count. */
  readonly pageCount: number;
}

/**
 * Wires smooth, cursor-anchored pinch zoom (trackpad `Ctrl/Cmd+wheel`, Safari `gesture*`, and
 * 2-finger touch pinch) and viewport-center anchoring for keyboard/HUD zoom changes.
 */
export function useAnchoredZoom({
  scrollerRef,
  pageRefs,
  zoom,
  onZoomChange,
  pageCount,
}: UseAnchoredZoomOptions): {
  /** Call on scroll to keep the fallback viewport-center anchor fresh for keyboard/HUD zoom. */
  readonly refreshCenterAnchor: () => void;
} {
  const pendingAnchorRef = useRef<ZoomAnchor | null>(null);
  const centerAnchorRef = useRef<ZoomAnchor | null>(null);
  const committedZoomRef = useRef(zoom);
  const wantedZoomRef = useRef(zoom);

  const refreshCenterAnchor = useCallback(() => {
    const scroller = scrollerRef.current;
    if (!scroller) {
      return;
    }
    centerAnchorRef.current = captureViewportCenterAnchor(
      scroller,
      pageRefs.current,
    );
  }, [pageRefs, scrollerRef]);

  // Keep the fallback center anchor fresh after initial layout, page count changes, and resizes.
  useEffect(() => {
    refreshCenterAnchor();
    const scroller = scrollerRef.current;
    if (!scroller || typeof ResizeObserver === "undefined") {
      return;
    }
    const observer = new ResizeObserver(() => {
      refreshCenterAnchor();
    });
    observer.observe(scroller);
    return () => observer.disconnect();
  }, [pageCount, refreshCenterAnchor, scrollerRef]);

  // Apply scroll correction synchronously after React updates page widths/heights for the new zoom.
  useLayoutEffect(() => {
    const prevZoom = committedZoomRef.current;
    committedZoomRef.current = zoom;
    wantedZoomRef.current = zoom;

    const scroller = scrollerRef.current;
    const anchor = pendingAnchorRef.current ?? centerAnchorRef.current;
    pendingAnchorRef.current = null;

    if (scroller && anchor && Math.abs(prevZoom - zoom) > 1e-6) {
      applyZoomAnchor(scroller, pageRefs.current, anchor);
    }
    refreshCenterAnchor();
  }, [zoom, pageRefs, scrollerRef, refreshCenterAnchor]);

  // Listen to Ctrl/Cmd+wheel (Chrome/Firefox/Arc trackpad pinch), Safari gesture*, and 2-finger touch pinch.
  useEffect(() => {
    const scroller = scrollerRef.current;
    if (!scroller || !onZoomChange) {
      return;
    }

    const requestZoom = (
      nextFactor: number,
      clientX: number,
      clientY: number,
    ) => {
      const clamped = clampZoom(nextFactor);
      if (Math.abs(clamped - wantedZoomRef.current) < 1e-4) {
        return;
      }
      // Keep the first pre-commit anchor if multiple pinch ticks arrive before React flushes layout.
      if (pendingAnchorRef.current === null) {
        pendingAnchorRef.current = captureZoomAnchor(
          scroller,
          pageRefs.current,
          clientX,
          clientY,
        );
      }
      wantedZoomRef.current = clamped;
      onZoomChange(clamped);
    };

    const onWheel = (event: WheelEvent) => {
      if (!event.ctrlKey && !event.metaKey) {
        return;
      }
      event.preventDefault();
      if (event.deltaY === 0) {
        return;
      }
      const scale = wheelZoomScale(
        event.deltaY,
        event.deltaMode,
        scroller.clientHeight || 800,
      );
      requestZoom(wantedZoomRef.current * scale, event.clientX, event.clientY);
    };

    let safariStartZoom = wantedZoomRef.current;
    const onSafariGesture = (event: Event) => {
      event.preventDefault();
      const { type, scale, clientX, clientY } = event as SafariGestureEvent;
      if (type === "gesturestart") {
        safariStartZoom = wantedZoomRef.current;
      } else if (type === "gesturechange") {
        requestZoom(safariStartZoom * scale, clientX, clientY);
      }
    };

    let touchStartDist: number | null = null;
    let touchStartZoom = wantedZoomRef.current;
    const touchInfo = (a: Touch, b: Touch) => ({
      dist: Math.max(
        1,
        Math.hypot(b.clientX - a.clientX, b.clientY - a.clientY),
      ),
      midX: (a.clientX + b.clientX) / 2,
      midY: (a.clientY + b.clientY) / 2,
    });

    const onTouchStart = (event: TouchEvent) => {
      if (event.touches.length !== 2) {
        return;
      }
      const first = event.touches[0];
      const second = event.touches[1];
      if (!first || !second) {
        return;
      }
      event.preventDefault();
      touchStartDist = touchInfo(first, second).dist;
      touchStartZoom = wantedZoomRef.current;
    };

    const onTouchMove = (event: TouchEvent) => {
      if (touchStartDist === null || event.touches.length !== 2) {
        return;
      }
      const first = event.touches[0];
      const second = event.touches[1];
      if (!first || !second) {
        return;
      }
      event.preventDefault();
      const { dist, midX, midY } = touchInfo(first, second);
      requestZoom(touchStartZoom * (dist / touchStartDist), midX, midY);
    };

    const onTouchEnd = (event: TouchEvent) => {
      if (event.touches.length < 2) {
        touchStartDist = null;
      }
    };

    const nonPassive = { passive: false } as const;
    scroller.addEventListener("wheel", onWheel, nonPassive);
    scroller.addEventListener("gesturestart", onSafariGesture, nonPassive);
    scroller.addEventListener("gesturechange", onSafariGesture, nonPassive);
    scroller.addEventListener("gestureend", onSafariGesture, nonPassive);
    scroller.addEventListener("touchstart", onTouchStart, nonPassive);
    scroller.addEventListener("touchmove", onTouchMove, nonPassive);
    scroller.addEventListener("touchend", onTouchEnd, { passive: true });
    scroller.addEventListener("touchcancel", onTouchEnd, { passive: true });

    return () => {
      scroller.removeEventListener("wheel", onWheel);
      scroller.removeEventListener("gesturestart", onSafariGesture);
      scroller.removeEventListener("gesturechange", onSafariGesture);
      scroller.removeEventListener("gestureend", onSafariGesture);
      scroller.removeEventListener("touchstart", onTouchStart);
      scroller.removeEventListener("touchmove", onTouchMove);
      scroller.removeEventListener("touchend", onTouchEnd);
      scroller.removeEventListener("touchcancel", onTouchEnd);
    };
  }, [onZoomChange, pageRefs, scrollerRef]);

  return { refreshCenterAnchor };
}
