import { describe, expect, it } from "vitest";
import {
  buildFileTree,
  folderRowId,
  isRowExpanded,
  treeKeyAction,
  visibleRows,
  type FileEntry,
  type RailRoot,
  type TreeDirNode,
  type TreeNode,
} from "../src/utils/tree.js";

const FILES: readonly FileEntry[] = [
  { doc_id: "a", name: "b.docx", rel_path: "b.docx" },
  { doc_id: "b", name: "a10.docx", rel_path: "sub/a10.docx" },
  { doc_id: "c", name: "a2.docx", rel_path: "sub/a2.docx" },
  { doc_id: "d", name: "x.docx", rel_path: "Archive\\old\\x.docx" },
];

function names(nodes: readonly TreeNode[]): string[] {
  return nodes.map((node) => node.name);
}

function dir(nodes: readonly TreeNode[], name: string): TreeDirNode {
  const found = nodes.find((node): node is TreeDirNode => node.kind === "dir" && node.name === name);
  if (!found) {
    throw new Error(`no folder ${name}`);
  }
  return found;
}

describe("buildFileTree", () => {
  it("nests files by path, folders first, in natural order", () => {
    const tree = buildFileTree("f1", FILES, "");
    expect(names(tree)).toEqual(["Archive", "sub", "b.docx"]);
    expect(names(dir(tree, "sub").children)).toEqual(["a2.docx", "a10.docx"]);
    const old = dir(dir(tree, "Archive").children, "old");
    expect(old.id).toBe("dir:f1/Archive/old");
    expect(old.children[0]).toEqual({
      kind: "file",
      id: "file:f1/d",
      docId: "d",
      name: "x.docx",
      relPath: "Archive/old/x.docx",
      nameMatch: [],
    });
  });

  it("keeps only the files that match the filter, with the matched letters of their names", () => {
    const tree = buildFileTree("f1", FILES, "a10");
    expect(names(tree)).toEqual(["sub"]);
    const file = dir(tree, "sub").children[0];
    expect(file?.kind === "file" ? file.nameMatch : null).toEqual([0, 1, 2]);
  });

  it("keeps the files of a folder whose name matches, without letters in their names", () => {
    const tree = buildFileTree("f1", FILES, "sub");
    expect(names(tree)).toEqual(["sub"]);
    const children = dir(tree, "sub").children;
    expect(children.map((node) => (node.kind === "file" ? node.nameMatch : null))).toEqual([[], []]);
  });
});

describe("isRowExpanded", () => {
  it("opens mounted folders and closes subfolders by default", () => {
    expect(isRowExpanded({}, "folder:f1", 1, false)).toBe(true);
    expect(isRowExpanded({}, "dir:f1/sub", 2, false)).toBe(false);
  });

  it("keeps the person's choice, and opens everything while a filter runs", () => {
    expect(isRowExpanded({ "folder:f1": false }, "folder:f1", 1, false)).toBe(false);
    expect(isRowExpanded({ "dir:f1/sub": true }, "dir:f1/sub", 2, false)).toBe(true);
    expect(isRowExpanded({ "folder:f1": false }, "folder:f1", 1, true)).toBe(true);
  });
});

const ROOTS: readonly RailRoot[] = [{ id: folderRowId("f1"), label: "Docs", children: buildFileTree("f1", FILES, "") }];

function rowsWith(state: Readonly<Record<string, boolean>>, filtering = false) {
  return visibleRows(ROOTS, (id, level) => isRowExpanded(state, id, level, filtering));
}

describe("visibleRows", () => {
  it("shows the mounted folder open and its subfolders closed", () => {
    const rows = rowsWith({});
    expect(rows.map((row) => [row.id, row.level, row.expanded])).toEqual([
      ["folder:f1", 1, true],
      ["dir:f1/Archive", 2, false],
      ["dir:f1/sub", 2, false],
      ["file:f1/a", 2, false],
    ]);
    expect(rows[3]?.docId).toBe("a");
    expect(rows[0]?.parentId).toBeNull();
  });

  it("shows the children of an open subfolder one level down", () => {
    const rows = rowsWith({ "dir:f1/sub": true });
    const children = rows.filter((row) => row.parentId === "dir:f1/sub");
    expect(children.map((row) => [row.label, row.level])).toEqual([
      ["a2.docx", 3],
      ["a10.docx", 3],
    ]);
  });

  it("shows every row while a filter runs", () => {
    // Docs, Archive, old, x.docx, sub, a2.docx, a10.docx, b.docx
    expect(rowsWith({}, true).map((row) => row.label)).toEqual([
      "Docs",
      "Archive",
      "old",
      "x.docx",
      "sub",
      "a2.docx",
      "a10.docx",
      "b.docx",
    ]);
  });
});

describe("treeKeyAction", () => {
  // folder:f1, Archive (closed), sub (open), a2.docx, a10.docx, b.docx
  const rows = rowsWith({ "dir:f1/sub": true });

  it("focuses the first row when none has the focus", () => {
    expect(treeKeyAction(rows, null, "ArrowDown")).toEqual({ type: "focus", id: "folder:f1" });
    expect(treeKeyAction([], null, "ArrowDown")).toBeNull();
  });

  it("moves up and down, and stops at the ends", () => {
    expect(treeKeyAction(rows, "folder:f1", "ArrowDown")).toEqual({ type: "focus", id: "dir:f1/Archive" });
    expect(treeKeyAction(rows, "dir:f1/Archive", "ArrowUp")).toEqual({ type: "focus", id: "folder:f1" });
    expect(treeKeyAction(rows, "folder:f1", "ArrowUp")).toBeNull();
    expect(treeKeyAction(rows, "file:f1/a", "ArrowDown")).toBeNull();
  });

  it("goes to the first and last rows", () => {
    expect(treeKeyAction(rows, "dir:f1/sub", "Home")).toEqual({ type: "focus", id: "folder:f1" });
    expect(treeKeyAction(rows, "dir:f1/sub", "End")).toEqual({ type: "focus", id: "file:f1/a" });
  });

  it("opens a closed folder with Right, then goes to its first child", () => {
    expect(treeKeyAction(rows, "dir:f1/Archive", "ArrowRight")).toEqual({
      type: "toggle",
      id: "dir:f1/Archive",
      expand: true,
    });
    expect(treeKeyAction(rows, "dir:f1/sub", "ArrowRight")).toEqual({ type: "focus", id: "file:f1/c" });
    expect(treeKeyAction(rows, "file:f1/c", "ArrowRight")).toBeNull();
  });

  it("closes an open folder with Left, else goes to the parent", () => {
    expect(treeKeyAction(rows, "dir:f1/sub", "ArrowLeft")).toEqual({ type: "toggle", id: "dir:f1/sub", expand: false });
    expect(treeKeyAction(rows, "file:f1/c", "ArrowLeft")).toEqual({ type: "focus", id: "dir:f1/sub" });
    expect(treeKeyAction(rows, "dir:f1/Archive", "ArrowLeft")).toEqual({ type: "focus", id: "folder:f1" });
    const closedRoot = rowsWith({ "folder:f1": false });
    expect(treeKeyAction(closedRoot, "folder:f1", "ArrowLeft")).toBeNull();
  });

  it("opens a file and toggles a folder with Enter and Space", () => {
    expect(treeKeyAction(rows, "file:f1/a", "Enter")).toEqual({ type: "open", id: "file:f1/a" });
    expect(treeKeyAction(rows, "dir:f1/Archive", " ")).toEqual({ type: "toggle", id: "dir:f1/Archive", expand: true });
    expect(treeKeyAction(rows, "dir:f1/sub", "Enter")).toEqual({ type: "toggle", id: "dir:f1/sub", expand: false });
  });

  it("opens the closed siblings with *", () => {
    expect(treeKeyAction(rows, "file:f1/a", "*")).toEqual({ type: "expandMany", ids: ["dir:f1/Archive"] });
    expect(treeKeyAction(rows, "file:f1/c", "*")).toBeNull();
  });

  it("goes to the next row that starts with a typed letter, and wraps", () => {
    expect(treeKeyAction(rows, "folder:f1", "b")).toEqual({ type: "focus", id: "file:f1/a" });
    expect(treeKeyAction(rows, "dir:f1/Archive", "A")).toEqual({ type: "focus", id: "file:f1/c" });
    expect(treeKeyAction(rows, "file:f1/b", "a")).toEqual({ type: "focus", id: "dir:f1/Archive" });
    expect(treeKeyAction(rows, "folder:f1", "z")).toBeNull();
    expect(treeKeyAction(rows, "folder:f1", "Tab")).toBeNull();
  });
});
