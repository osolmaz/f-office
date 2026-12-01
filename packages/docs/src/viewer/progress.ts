import type { OpenProgress, OpenProgressStage } from "./protocol.js";

type StageRange = readonly [start: number, end: number];
type StageRanges = Readonly<Record<OpenProgressStage, StageRange>>;

const COLD_RANGES: StageRanges = {
  engine: [0.0, 0.35],
  scan: [0.35, 0.4],
  fonts: [0.4, 0.72],
  layout: [0.72, 0.99],
  render: [1.0, 1.0],
};

const WARM_RANGES: StageRanges = {
  engine: [0.0, 0.0],
  scan: [0.0, 0.08],
  fonts: [0.08, 0.48],
  layout: [0.48, 0.99],
  render: [1.0, 1.0],
};

/**
 * Maps per-stage worker/element progress updates onto one monotonic `0..1` overall fraction for
 * a single document open, honoring {@link OpenProgress.fraction}'s contract across cold (engine
 * loading) and warm (engine already ready) opens.
 */
export class OpenProgressTracker {
  #ranges: StageRanges;
  #highWater: number | null = null;

  constructor(includeEngine = true) {
    this.#ranges = includeEngine ? COLD_RANGES : WARM_RANGES;
  }

  /** Resets tracking for a new document open. */
  reset(includeEngine: boolean): void {
    this.#ranges = includeEngine ? COLD_RANGES : WARM_RANGES;
    this.#highWater = null;
  }

  /** Converts a raw stage-local snapshot into a monotonic overall progress snapshot. */
  update(raw: OpenProgress): OpenProgress {
    if (raw.complete) {
      this.#highWater = 1;
      return { ...raw, fraction: 1 };
    }

    const [start, end] = this.#ranges[raw.stage];
    let mapped: number | null;
    if (raw.fraction !== null && Number.isFinite(raw.fraction)) {
      const clamped = Math.max(0, Math.min(1, raw.fraction));
      mapped = start + (end - start) * clamped;
    } else if (raw.stage === "engine" && this.#highWater === null) {
      // Truly indeterminate before any determinate progress has been reported (e.g. bundled
      // WASM instantiation without streaming Content-Length).
      mapped = null;
    } else if (raw.stage === "scan") {
      // Scan emits a single indeterminate snapshot before fonts start.
      mapped = (start + end) / 2;
    } else {
      // Initial layout (or other non-engine indeterminate snapshot) holds at the stage floor
      // instead of snapping back to indeterminate or rewinding past completed stages.
      mapped = start;
    }

    if (mapped === null) {
      return { ...raw, fraction: null };
    }

    const monotonic =
      this.#highWater === null ? mapped : Math.max(this.#highWater, mapped);
    const bounded = Math.min(0.99, monotonic);
    this.#highWater = bounded;
    return { ...raw, fraction: bounded };
  }
}
