import { describe, expect, it } from "vitest";
import { fuzzyMatch, indicesInTail, matchSegments, subsequenceIndices } from "../src/utils/match.js";

describe("subsequenceIndices", () => {
  it("matches an empty query with no letters", () => {
    expect(subsequenceIndices("", "report.docx")).toEqual([]);
  });

  it("prefers the last contiguous run, so the file name wins over its folder", () => {
    expect(subsequenceIndices("rep", "reports/report.docx")).toEqual([8, 9, 10]);
  });

  it("ignores case", () => {
    expect(subsequenceIndices("REP", "report")).toEqual([0, 1, 2]);
  });

  it("takes the first letters in order when no run matches", () => {
    expect(subsequenceIndices("rdx", "report.docx")).toEqual([0, 7, 10]);
  });

  it("is null when a letter is missing", () => {
    expect(subsequenceIndices("zz", "report")).toBeNull();
    expect(subsequenceIndices("tr", "rt")).toBeNull();
  });
});

describe("fuzzyMatch", () => {
  it("is null with no match", () => {
    expect(fuzzyMatch("zz", "Docs/report.docx")).toBeNull();
  });

  it("ranks a match in the file name before a match in a folder", () => {
    const inFolder = fuzzyMatch("q4", "q4/notes.docx");
    const inName = fuzzyMatch("q4", "plans/q4.docx");
    expect(inFolder).not.toBeNull();
    expect(inName).not.toBeNull();
    expect(inName?.score ?? Infinity).toBeLessThan(inFolder?.score ?? 0);
  });

  it("ranks a contiguous match before a match with gaps", () => {
    const gapped = fuzzyMatch("rpt", "report.docx");
    const contiguous = fuzzyMatch("rpt", "rpt.docx");
    expect(contiguous?.score ?? Infinity).toBeLessThan(gapped?.score ?? 0);
  });

  it("ranks an early start in the name before a late one", () => {
    const early = fuzzyMatch("plan", "plan-b.docx");
    const late = fuzzyMatch("plan", "old-plan.docx");
    expect(early?.score ?? Infinity).toBeLessThan(late?.score ?? 0);
  });

  it("ranks shorter paths first for an empty query", () => {
    const short = fuzzyMatch("", "a.docx");
    const long = fuzzyMatch("", "folder/a.docx");
    expect(short?.indices).toEqual([]);
    expect(short?.score ?? Infinity).toBeLessThan(long?.score ?? 0);
  });
});

describe("matchSegments", () => {
  it("splits a text into matched and unmatched runs", () => {
    expect(matchSegments("report", [0, 1, 4])).toEqual([
      { text: "re", hit: true },
      { text: "po", hit: false },
      { text: "r", hit: true },
      { text: "t", hit: false },
    ]);
  });

  it("gives the whole text with no indices, and nothing for an empty text", () => {
    expect(matchSegments("abc", [])).toEqual([{ text: "abc", hit: false }]);
    expect(matchSegments("", [])).toEqual([]);
  });
});

describe("indicesInTail", () => {
  it("keeps the indices in the tail and counts them from its start", () => {
    expect(indicesInTail([0, 7, 9], 11, 4)).toEqual([0, 2]);
    expect(indicesInTail([0, 1], 11, 4)).toEqual([]);
  });
});
