import { describe, expect, it } from "vitest";
import {
  canDock,
  clampRailWidth,
  moveInOrder,
  parseRailWidth,
  RAIL_DEFAULT_WIDTH,
  RAIL_MAX_WIDTH,
  RAIL_MIN_WIDTH,
  railWidthForKey,
  rovingIndex,
  sliderValueForKey,
} from "../src/utils/layout.js";

describe("rail width", () => {
  it("keeps the width between 216 and 400 px, rounded", () => {
    expect(RAIL_MIN_WIDTH).toBe(216);
    expect(RAIL_MAX_WIDTH).toBe(400);
    expect(RAIL_DEFAULT_WIDTH).toBe(264);
    expect(clampRailWidth(100)).toBe(216);
    expect(clampRailWidth(500)).toBe(400);
    expect(clampRailWidth(300.4)).toBe(300);
    expect(clampRailWidth(Number.NaN)).toBe(264);
    expect(clampRailWidth(Number.POSITIVE_INFINITY)).toBe(264);
  });

  it("reads the stored width, or the default", () => {
    expect(parseRailWidth(null)).toBe(264);
    expect(parseRailWidth("")).toBe(264);
    expect(parseRailWidth("320")).toBe(320);
    expect(parseRailWidth("wide")).toBe(264);
    expect(parseRailWidth("1000")).toBe(400);
  });

  it("moves 8 px per arrow, 32 px with Shift, and to the ends with Home and End", () => {
    expect(railWidthForKey("ArrowLeft", false, 264)).toBe(256);
    expect(railWidthForKey("ArrowRight", true, 264)).toBe(296);
    expect(railWidthForKey("ArrowLeft", true, 220)).toBe(216);
    expect(railWidthForKey("ArrowRight", false, 396)).toBe(400);
    expect(railWidthForKey("Home", false, 300)).toBe(216);
    expect(railWidthForKey("End", false, 300)).toBe(400);
    expect(railWidthForKey("a", false, 300)).toBeNull();
  });
});

describe("canDock", () => {
  it("docks a pane only while the canvas keeps its minimum width", () => {
    expect(canDock(1280, 320)).toBe(true);
    expect(canDock(880, 320)).toBe(true);
    expect(canDock(879, 320)).toBe(false);
    expect(canDock(700, 320, 300)).toBe(true);
  });
});

describe("rovingIndex", () => {
  it("wraps with the arrows and goes to the ends with Home and End", () => {
    expect(rovingIndex("ArrowRight", 0, 3)).toBe(1);
    expect(rovingIndex("ArrowRight", 2, 3)).toBe(0);
    expect(rovingIndex("ArrowLeft", 0, 3)).toBe(2);
    expect(rovingIndex("Home", 2, 3)).toBe(0);
    expect(rovingIndex("End", 0, 3)).toBe(2);
  });

  it("does nothing for other keys or an empty list", () => {
    expect(rovingIndex("Enter", 0, 3)).toBeNull();
    expect(rovingIndex("ArrowRight", 0, 0)).toBeNull();
  });

  it("moves with the up and down arrows in a vertical list", () => {
    expect(rovingIndex("ArrowDown", 0, 3, "vertical")).toBe(1);
    expect(rovingIndex("ArrowDown", 2, 3, "vertical")).toBe(0);
    expect(rovingIndex("ArrowUp", 0, 3, "vertical")).toBe(2);
    expect(rovingIndex("End", 0, 3, "vertical")).toBe(2);
    expect(rovingIndex("ArrowRight", 0, 3, "vertical")).toBeNull();
    expect(rovingIndex("ArrowDown", 0, 3)).toBeNull();
  });
});

describe("sliderValueForKey", () => {
  it("moves 5% per arrow and 20% with Shift or Page keys", () => {
    expect(sliderValueForKey("ArrowRight", false, 0.5)).toBe(0.55);
    expect(sliderValueForKey("ArrowUp", false, 0.1)).toBe(0.15);
    expect(sliderValueForKey("ArrowLeft", true, 0.5)).toBe(0.3);
    expect(sliderValueForKey("ArrowDown", false, 0.5)).toBe(0.45);
    expect(sliderValueForKey("PageUp", false, 0.5)).toBe(0.7);
    expect(sliderValueForKey("PageDown", false, 0.5)).toBe(0.3);
  });

  it("stays between 0 and 1", () => {
    expect(sliderValueForKey("ArrowLeft", false, 0.02)).toBe(0);
    expect(sliderValueForKey("PageUp", false, 0.9)).toBe(1);
    expect(sliderValueForKey("Home", false, 0.4)).toBe(0);
    expect(sliderValueForKey("End", false, 0.4)).toBe(1);
  });

  it("does nothing for other keys", () => {
    expect(sliderValueForKey("x", false, 0.5)).toBeNull();
  });
});

describe("moveInOrder", () => {
  const order = ["a", "b", "c", "d"];

  it("moves an open document before or after another", () => {
    expect(moveInOrder(order, "a", "c", true)).toEqual(["b", "c", "a", "d"]);
    expect(moveInOrder(order, "a", "c", false)).toEqual(["b", "a", "c", "d"]);
    expect(moveInOrder(order, "d", "a", false)).toEqual(["d", "a", "b", "c"]);
  });

  it("keeps the order for the same document or a missing one, as a new array", () => {
    const same = moveInOrder(order, "b", "b", true);
    expect(same).toEqual(order);
    expect(same).not.toBe(order);
    expect(moveInOrder(order, "x", "a", true)).toEqual(order);
    expect(moveInOrder(order, "a", "x", true)).toEqual(order);
  });
});
