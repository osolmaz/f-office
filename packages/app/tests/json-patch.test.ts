import { describe, expect, it } from "vitest";
import { applyJsonPatchImmutable, parsePointer } from "../src/store/json-patch.js";

describe("applyJsonPatchImmutable", () => {
  it("unescapes RFC 6901 pointer tokens (~1 -> /, ~0 -> ~)", () => {
    expect(parsePointer("/docs/a~1b~0c/rev")).toEqual(["docs", "a/b~c", "rev"]);
    expect(parsePointer("")).toEqual([]);
  });

  it("applies add, replace, remove, copy, move, and test with structural sharing", () => {
    const untouched = { name: "untouched.docx", rev: "aaa" };
    const initial = {
      docs: {
        keep: untouched,
        "a/b~c": { name: "target.docx", rev: "v1" },
      },
      tab_order: ["keep", "a/b~c"],
    };

    const next = applyJsonPatchImmutable(initial, [
      { op: "test", path: "/docs/a~1b~0c/rev", value: "v1" },
      { op: "replace", path: "/docs/a~1b~0c/rev", value: "v2" },
      { op: "add", path: "/tab_order/-", value: "new-doc" },
      { op: "copy", from: "/docs/a~1b~0c", path: "/docs/copied" },
      { op: "move", from: "/docs/copied", path: "/docs/moved" },
      { op: "remove", path: "/tab_order/0" },
    ]);

    // Structural sharing: untouched subtree preserves exact reference identity.
    expect(next.docs.keep).toBe(untouched);
    expect(next.docs["a/b~c"]).toEqual({ name: "target.docx", rev: "v2" });
    expect((next.docs as Record<string, unknown>).moved).toEqual({
      name: "target.docx",
      rev: "v2",
    });
    expect(next.tab_order).toEqual(["a/b~c", "new-doc"]);
    // Original object untouched.
    expect(initial.docs["a/b~c"].rev).toBe("v1");
  });

  it("throws on failed test or missing parent path", () => {
    expect(() =>
      applyJsonPatchImmutable({ a: 1 }, [{ op: "test", path: "/a", value: 2 }]),
    ).toThrow(/test failed/i);
    expect(() =>
      applyJsonPatchImmutable({ a: {} }, [{ op: "replace", path: "/a/missing", value: 1 }]),
    ).toThrow(/missing/i);
  });
});
