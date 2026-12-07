import { describe, expect, it } from "vitest";
import { QUICK_OPEN_GROUP_LIMIT, quickOpenItems, type QuickOpenSource } from "../src/utils/quick-open.js";

const SOURCE: QuickOpenSource = {
  folders: [
    {
      name: "Docs",
      files: [
        { doc_id: "d1", name: "report.docx", rel_path: "report.docx" },
        { doc_id: "d2", name: "notes.docx", rel_path: "q4\\notes.docx" },
      ],
    },
  ],
  recent: [
    { doc_id: "d1", name: "report.docx", dir_label: "~/Docs" },
    { doc_id: "r9", name: "letter.docx", dir_label: "~/Mail" },
  ],
};

describe("quickOpenItems", () => {
  it("offers only the typed path when the query looks like a path", () => {
    expect(quickOpenItems(" ~/x.docx ", SOURCE)).toEqual([
      { kind: "path", id: "path:~/x.docx", title: "~/x.docx", sub: "", titleMatch: [] },
    ]);
  });

  it("lists the recent files first with no query, then the folder files once", () => {
    const items = quickOpenItems("", SOURCE);
    expect(items.map((item) => [item.kind, item.id])).toEqual([
      ["recent", "d1"],
      ["recent", "r9"],
      ["file", "d2"],
    ]);
  });

  it("matches folder files with the matched letters of the name and the folder as the second line", () => {
    const items = quickOpenItems("notes", SOURCE);
    expect(items).toEqual([{ kind: "file", id: "d2", title: "notes.docx", sub: "Docs/q4", titleMatch: [0, 1, 2, 3, 4] }]);
  });

  it("lists a file once, as a folder file, when a folder holds a recent file", () => {
    expect(quickOpenItems("rep", SOURCE).map((item) => [item.kind, item.id])).toEqual([["file", "d1"]]);
  });

  it("adds the recent files that no folder holds", () => {
    expect(quickOpenItems("letter", SOURCE).map((item) => [item.kind, item.id, item.sub])).toEqual([
      ["recent", "r9", "~/Mail"],
    ]);
  });

  it("ranks a match in the name before a match in a folder", () => {
    const source: QuickOpenSource = {
      folders: [
        {
          name: "Docs",
          files: [
            { doc_id: "in-folder", name: "plan.docx", rel_path: "q4/plan.docx" },
            { doc_id: "in-name", name: "q4.docx", rel_path: "plans/q4.docx" },
          ],
        },
      ],
      recent: [],
    };
    expect(quickOpenItems("q4", source).map((item) => item.id)).toEqual(["in-name", "in-folder"]);
  });

  it("shows at most the group limit of folder files", () => {
    const files = Array.from({ length: 30 }, (_, i) => ({
      doc_id: `f${String(i)}`,
      name: `file${String(i)}.docx`,
      rel_path: `file${String(i)}.docx`,
    }));
    const items = quickOpenItems("file", { folders: [{ name: "Docs", files }], recent: [] });
    expect(items).toHaveLength(QUICK_OPEN_GROUP_LIMIT);
  });
});
