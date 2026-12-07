import { describe, expect, it } from "vitest";
import { MIN_DWELL_MS, READING_DEBOUNCE_MS, steadyStep, strongestActivity } from "../src/utils/agent-timing.js";

describe("strongestActivity", () => {
  it("is none with no agent", () => {
    expect(strongestActivity([])).toBe("none");
  });

  it("orders editing over reading over idle", () => {
    expect(strongestActivity(["idle"])).toBe("idle");
    expect(strongestActivity(["idle", "reading"])).toBe("reading");
    expect(strongestActivity(["reading", "editing", "idle"])).toBe("editing");
  });

  it("reads an unknown state as idle", () => {
    expect(strongestActivity(["thinking"])).toBe("idle");
  });
});

describe("steadyStep", () => {
  it("keeps a state that the server still reports", () => {
    expect(steadyStep({ shown: "editing", shownSince: 0, raw: "editing", rawSince: 0, now: 50 })).toEqual({
      shown: "editing",
      recheckInMs: null,
    });
  });

  it("holds the shown state for the minimum dwell", () => {
    const early = steadyStep({ shown: "idle", shownSince: 0, raw: "editing", rawSince: 100, now: 300 });
    expect(early).toEqual({ shown: "idle", recheckInMs: MIN_DWELL_MS - 300 });
    const late = steadyStep({ shown: "idle", shownSince: 0, raw: "editing", rawSince: 100, now: MIN_DWELL_MS });
    expect(late).toEqual({ shown: "editing", recheckInMs: null });
  });

  it("shows reading only after the debounce, even when the dwell is over", () => {
    const early = steadyStep({ shown: "idle", shownSince: 0, raw: "reading", rawSince: 1_000, now: 1_100 });
    expect(early).toEqual({ shown: "idle", recheckInMs: READING_DEBOUNCE_MS - 100 });
    const late = steadyStep({
      shown: "idle",
      shownSince: 0,
      raw: "reading",
      rawSince: 1_000,
      now: 1_000 + READING_DEBOUNCE_MS,
    });
    expect(late).toEqual({ shown: "reading", recheckInMs: null });
  });

  it("keeps a short read on screen for the dwell before it goes", () => {
    const step = steadyStep({ shown: "reading", shownSince: 1_000, raw: "idle", rawSince: 1_200, now: 1_200 });
    expect(step).toEqual({ shown: "reading", recheckInMs: 1_000 + MIN_DWELL_MS - 1_200 });
  });

  it("moves to none at once after the dwell", () => {
    expect(steadyStep({ shown: "editing", shownSince: 0, raw: "none", rawSince: 900, now: 900 })).toEqual({
      shown: "none",
      recheckInMs: null,
    });
  });
});
