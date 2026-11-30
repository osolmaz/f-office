import { describe, expect, it } from "vitest";
import {
  applyTheme,
  loadTheme,
  nextTheme,
  saveTheme,
  type StorageLike,
} from "../src/theme.js";

function storage(value: string | null, blocked = false): StorageLike {
  const held = new Map<string, string>();
  if (value !== null) {
    held.set("f-office-viewer:theme", value);
  }
  return () => {
    if (blocked) {
      throw new Error("blocked");
    }
    return {
      getItem: (key) => held.get(key) ?? null,
      setItem: (key, item) => {
        held.set(key, item);
      },
    };
  };
}

describe("theme helpers", () => {
  it("loads a kept theme, defaults to system, and survives blocked storage", () => {
    expect(loadTheme(storage("dark"))).toBe("dark");
    expect(loadTheme(storage("purple"))).toBe("system");
    expect(loadTheme(storage(null))).toBe("system");
    expect(loadTheme(storage("dark", true))).toBe("system");
    const kept = storage(null);
    saveTheme("light", kept);
    expect(loadTheme(kept)).toBe("light");
    expect(() => {
      saveTheme("light", storage(null, true));
    }).not.toThrow();
  });

  it("sets data-theme on root, clears for system, and cycles", () => {
    const root = document.createElement("html");
    applyTheme("dark", root);
    expect(root.dataset["theme"]).toBe("dark");
    applyTheme("system", root);
    expect(root.dataset["theme"]).toBeUndefined();
    expect(nextTheme("system")).toBe("light");
    expect(nextTheme("light")).toBe("dark");
    expect(nextTheme("dark")).toBe("system");
  });
});
