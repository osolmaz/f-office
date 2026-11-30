import type { Anchor, Opened } from "./protocol.js";

/** The power of e by which one CSS pixel of a wheel's vertical delta divides the zoom. */
const WHEEL_ZOOM = 0.01;
/** The largest delta of one wheel event in CSS pixels, so that a mouse wheel's notch zooms by
 * about 28% and a touchpad's small deltas zoom smoothly. */
const LARGEST_DELTA = 25;
/** A line of a wheel that counts in lines, in CSS pixels. */
const LINE = 16;
/** The pause after the last event of a zoom gesture that ends it, in milliseconds. */
export const GESTURE_PAUSE = 150;

/** Safari's event of a touchpad's pinch, with the scale since the pinch began. */
type GestureEvent = Event & {
  readonly scale: number;
  readonly clientX: number;
  readonly clientY: number;
};

/** The clock of the viewer's gestures: the next animation frame, a timer that can be stopped,
 * and the time now in milliseconds. */
export type Clock = {
  frame: (run: () => void) => void;
  after: (milliseconds: number, run: () => void) => () => void;
  now: () => number;
};

export const BROWSER_CLOCK: Clock = {
  now: () => performance.now(),
  frame: (run) => {
    requestAnimationFrame(() => {
      run();
    });
  },
  after: (milliseconds, run) => {
    const timer = setTimeout(run, milliseconds);
    return () => {
      clearTimeout(timer);
    };
  },
};

/** What a zoom gesture tells its viewer. */
export type GestureCalls = {
  /** Zooms the core to `factor` around `anchor`, a point of the viewport. */
  zoom: (factor: number, anchor: Anchor) => void;
  /** Ends the gesture in the core, which then asks for the drawings at its zoom. */
  end: () => void;
  /** Stretches the pages by `scale` around `anchor`; a scale of 1 stretches nothing. */
  stretch: (scale: number, anchor: Anchor) => void;
};

/**
 * The factor by which a wheel event with Ctrl zooms: continuous in its delta, as a touchpad's
 * pinch gives many small deltas, and limited for one event, as a mouse wheel gives large ones.
 * `page` is the height of a page of the wheel, for a delta that counts in pages.
 */
export function wheelScale(
  deltaY: number,
  deltaMode: number,
  page: number,
): number {
  const unit = [1, LINE, page][deltaMode] ?? 1;
  const delta = Math.min(
    LARGEST_DELTA,
    Math.max(-LARGEST_DELTA, deltaY * unit),
  );
  return Math.exp(-delta * WHEEL_ZOOM);
}

/**
 * A zoom gesture: a pinch of the touchpad, or Ctrl with the wheel. It zooms continuously to
 * the factor that its events add up to and sends that factor to the core at most once an
 * animation frame. Until a frame shows that factor, it stretches the pages already drawn by
 * the part of the zoom that no frame has shown. It ends `GESTURE_PAUSE` milliseconds after
 * its last event; the core then asks for the drawings at the new zoom.
 */
export class ZoomGesture {
  readonly #calls: GestureCalls;
  readonly #bounds: readonly [number, number];
  readonly #clock: Clock;
  #shown = 1;
  #wanted: number | null = null;
  #sent: number | null = null;
  #anchor: Anchor = [0, 0];
  #ending = false;
  #flushing = false;
  #stopTimer: (() => void) | null = null;

  constructor(
    calls: GestureCalls,
    bounds: readonly [number, number],
    clock: Clock = BROWSER_CLOCK,
  ) {
    this.#calls = calls;
    this.#bounds = bounds;
    this.#clock = clock;
  }

  /** The zoom that the gesture asks for, or the zoom of the last frame when none runs. */
  get factor(): number {
    return this.#wanted ?? this.#shown;
  }

  /** Zooms by `scale` around `anchor`. */
  by(scale: number, anchor: Anchor): void {
    this.to(this.factor * scale, anchor);
  }

  /** Zooms to `factor` around `anchor`, within the bounds of the zoom. */
  to(factor: number, anchor: Anchor): void {
    const [low, high] = this.#bounds;
    this.#wanted = Math.min(high, Math.max(low, factor));
    this.#anchor = anchor;
    this.#ending = false;
    this.#stopTimer?.();
    this.#stopTimer = this.#clock.after(GESTURE_PAUSE, () => {
      this.#end();
    });
    if (!this.#flushing) {
      this.#flushing = true;
      this.#clock.frame(() => {
        this.#flush();
      });
    }
  }

  /** Takes the zoom of the frame that the viewer shows, and stretches by what is left. */
  shown(zoom: number): void {
    this.#shown = zoom;
    if (this.#wanted === null) {
      return;
    }
    const scale = this.#wanted / zoom;
    this.#calls.stretch(scale, this.#anchor);
    if (this.#ending && Math.abs(scale - 1) < 1e-9) {
      this.#wanted = null;
    }
  }

  /** Ends an active gesture immediately (e.g. when pinch fingers lift) so crisp drawing starts
   * without waiting for `GESTURE_PAUSE`. */
  finish(): void {
    if (this.#wanted === null || this.#ending) {
      return;
    }
    this.#stopTimer?.();
    this.#end();
  }

  /** Ends a gesture at once, before another zoom. */
  stop(): void {
    if (this.#wanted === null) {
      return;
    }
    this.#stopTimer?.();
    this.#stopTimer = null;
    if (!this.#ending) {
      this.#calls.end();
    }
    this.#wanted = null;
    this.#sent = null;
    this.#ending = false;
    this.#calls.stretch(1, this.#anchor);
  }

  #flush(): void {
    this.#flushing = false;
    const wanted = this.#wanted;
    if (wanted === null || this.#ending) {
      return;
    }
    if (wanted !== this.#sent) {
      this.#sent = wanted;
      this.#calls.zoom(wanted, this.#anchor);
    }
    this.#calls.stretch(wanted / this.#shown, this.#anchor);
  }

  #end(): void {
    this.#stopTimer = null;
    this.#flush();
    this.#ending = true;
    this.#sent = null;
    this.#calls.end();
  }
}

/** Creates a `ZoomGesture` wired to a viewer's scroller, page layer, and gesture sender. */
export function createZoomGesture(
  { smallestZoom, zoomSteps }: Opened,
  scroller: HTMLElement,
  stretch: (scale: number, origin: readonly [number, number]) => void,
  onZoom: (factor: number, anchor: Anchor) => void,
  onEnd: () => void,
  clock?: Clock,
): ZoomGesture {
  const calls: GestureCalls = {
    zoom: onZoom,
    end: onEnd,
    stretch: (scale, [x, y]) => {
      stretch(scale, [scroller.scrollLeft + x, scroller.scrollTop + y]);
    },
  };
  return new ZoomGesture(calls, [smallestZoom, zoomSteps.at(-1) ?? 1], clock);
}

/**
 * Turns the zoom gestures over `scroller` into calls of the current gesture: Ctrl or Cmd with
 * the wheel, which is also what a touchpad's pinch gives outside Safari, and Safari's pinch.
 * Each zooms around the pointer and never runs the browser's own zoom of the page.
 */
export function listenToZoomGestures(
  scroller: HTMLElement,
  gesture: () => ZoomGesture | null,
): void {
  const anchor = (clientX: number, clientY: number): Anchor => {
    const box = scroller.getBoundingClientRect();
    return [clientX - box.left, clientY - box.top];
  };
  const options = { passive: false };
  scroller.addEventListener(
    "wheel",
    (event) => {
      if (!(event.ctrlKey || event.metaKey)) {
        return;
      }
      event.preventDefault();
      if (event.deltaY !== 0) {
        const scale = wheelScale(
          event.deltaY,
          event.deltaMode,
          scroller.clientHeight,
        );
        gesture()?.by(scale, anchor(event.clientX, event.clientY));
      }
    },
    options,
  );
  let start = 1;
  const pinch = (event: Event): void => {
    event.preventDefault();
    const { type, scale, clientX, clientY } = event as GestureEvent;
    if (type === "gesturestart") {
      start = gesture()?.factor ?? 1;
    } else if (type === "gesturechange") {
      gesture()?.to(start * scale, anchor(clientX, clientY));
    }
  };
  for (const kind of ["gesturestart", "gesturechange", "gestureend"]) {
    scroller.addEventListener(kind, pinch, options);
  }
  listenToTouchPinch(scroller, gesture, anchor);
}

/** Distance and midpoint in viewport coordinates between two touch points. */
function touchPair(
  first: Touch,
  second: Touch,
  anchor: (clientX: number, clientY: number) => Anchor,
): { distance: number; mid: Anchor } {
  const distance = Math.max(
    1,
    Math.hypot(second.clientX - first.clientX, second.clientY - first.clientY),
  );
  const mid = anchor(
    (first.clientX + second.clientX) / 2,
    (first.clientY + second.clientY) / 2,
  );
  return { distance, mid };
}

/** Handles 2-finger touch pinch on mobile browsers (Android Chrome, iOS Safari) while leaving
 * single-finger scrolling native (`touch-action: pan-x pan-y`). */
function listenToTouchPinch(
  scroller: HTMLElement,
  gesture: () => ZoomGesture | null,
  anchor: (clientX: number, clientY: number) => Anchor,
): void {
  let startDistance: number | null = null;
  let startFactor = 1;
  const options = { passive: false };
  scroller.addEventListener(
    "touchstart",
    (event) => {
      if (event.touches.length !== 2) {
        return;
      }
      const first = event.touches[0];
      const second = event.touches[1];
      if (!first || !second) {
        return;
      }
      event.preventDefault();
      startDistance = touchPair(first, second, anchor).distance;
      startFactor = gesture()?.factor ?? 1;
    },
    options,
  );
  scroller.addEventListener(
    "touchmove",
    (event) => {
      if (startDistance === null || event.touches.length !== 2) {
        return;
      }
      const first = event.touches[0];
      const second = event.touches[1];
      if (!first || !second) {
        return;
      }
      event.preventDefault();
      const pair = touchPair(first, second, anchor);
      gesture()?.to(startFactor * (pair.distance / startDistance), pair.mid);
    },
    options,
  );
  const finish = (event: TouchEvent): void => {
    if (startDistance === null || event.touches.length >= 2) {
      return;
    }
    startDistance = null;
    gesture()?.finish();
  };
  scroller.addEventListener("touchend", finish, { passive: true });
  scroller.addEventListener("touchcancel", finish, { passive: true });
}
