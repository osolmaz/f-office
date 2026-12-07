import { indicesInTail, subsequenceIndices } from "./match.js";

/** One DOCX file of a mounted folder, as `AppState` lists it. */
export interface FileEntry {
  readonly doc_id: string;
  readonly name: string;
  readonly rel_path: string;
}

export interface TreeFileNode {
  readonly kind: "file";
  readonly id: string;
  readonly docId: string;
  readonly name: string;
  readonly relPath: string;
  /** The letters of the file name that the filter matched. */
  readonly nameMatch: readonly number[];
}

export interface TreeDirNode {
  readonly kind: "dir";
  readonly id: string;
  readonly name: string;
  readonly children: readonly TreeNode[];
}

export type TreeNode = TreeFileNode | TreeDirNode;

interface MutableDir {
  readonly id: string;
  readonly name: string;
  readonly dirs: Map<string, MutableDir>;
  readonly files: TreeFileNode[];
}

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

/** The tree id of a mounted folder's own row. */
export function folderRowId(folderId: string): string {
  return `folder:${folderId}`;
}

/**
 * Builds the subfolders and files of one mounted folder from the files' relative paths:
 * subfolders first, then files, each in natural order. With a `needle`, only the files whose
 * relative path holds its letters in order stay, with the matched letters of their names, and
 * only the subfolders that hold such files.
 */
export function buildFileTree(
  folderId: string,
  files: readonly FileEntry[],
  needle: string,
): TreeNode[] {
  const root: MutableDir = { id: folderRowId(folderId), name: "", dirs: new Map(), files: [] };
  const query = needle.trim();
  for (const file of files) {
    const relPath = file.rel_path.replace(/\\/g, "/");
    let nameMatch: readonly number[] = [];
    if (query.length > 0) {
      const hit = subsequenceIndices(query, relPath);
      if (hit === null) {
        continue;
      }
      nameMatch = indicesInTail(hit, relPath.length, file.name.length);
    }
    const segments = relPath.split("/").filter((segment) => segment.length > 0);
    segments.pop();
    let dir = root;
    let path = "";
    for (const segment of segments) {
      path = path.length > 0 ? `${path}/${segment}` : segment;
      let child = dir.dirs.get(segment);
      if (child === undefined) {
        child = { id: `dir:${folderId}/${path}`, name: segment, dirs: new Map(), files: [] };
        dir.dirs.set(segment, child);
      }
      dir = child;
    }
    dir.files.push({
      kind: "file",
      id: `file:${folderId}/${file.doc_id}`,
      docId: file.doc_id,
      name: file.name,
      relPath,
      nameMatch,
    });
  }
  return childrenOf(root);
}

function childrenOf(dir: MutableDir): TreeNode[] {
  const dirs = [...dir.dirs.values()]
    .sort((a, b) => collator.compare(a.name, b.name))
    .map((child): TreeDirNode => ({
      kind: "dir",
      id: child.id,
      name: child.name,
      children: childrenOf(child),
    }));
  const files = [...dir.files].sort((a, b) => collator.compare(a.name, b.name));
  return [...dirs, ...files];
}

/** A mounted folder at the top of the tree with its built children. */
export interface RailRoot {
  readonly id: string;
  readonly label: string;
  readonly children: readonly TreeNode[];
}

/** One visible row of the tree, in the order that the keys move through. */
export interface TreeRow {
  readonly id: string;
  readonly parentId: string | null;
  /** 1 for a mounted folder, 2 for its children, and so on (`aria-level`). */
  readonly level: number;
  readonly label: string;
  readonly expandable: boolean;
  readonly expanded: boolean;
  readonly docId: string | null;
}

/**
 * Whether a row is open: always while a filter runs, else as the person left it, and by default
 * open for a mounted folder and closed for a subfolder.
 */
export function isRowExpanded(
  state: Readonly<Record<string, boolean>>,
  id: string,
  level: number,
  filtering: boolean,
): boolean {
  return filtering || (state[id] ?? level === 1);
}

/** The rows that show, in order, given which rows are open. */
export function visibleRows(
  roots: readonly RailRoot[],
  isExpanded: (id: string, level: number) => boolean,
): TreeRow[] {
  const rows: TreeRow[] = [];
  const walk = (nodes: readonly TreeNode[], parentId: string, level: number) => {
    for (const node of nodes) {
      if (node.kind === "file") {
        rows.push({
          id: node.id,
          parentId,
          level,
          label: node.name,
          expandable: false,
          expanded: false,
          docId: node.docId,
        });
        continue;
      }
      const expanded = isExpanded(node.id, level);
      rows.push({
        id: node.id,
        parentId,
        level,
        label: node.name,
        expandable: true,
        expanded,
        docId: null,
      });
      if (expanded) {
        walk(node.children, node.id, level + 1);
      }
    }
  };
  for (const root of roots) {
    const expanded = isExpanded(root.id, 1);
    rows.push({
      id: root.id,
      parentId: null,
      level: 1,
      label: root.label,
      expandable: true,
      expanded,
      docId: null,
    });
    if (expanded) {
      walk(root.children, root.id, 2);
    }
  }
  return rows;
}

export type TreeKeyAction =
  | { readonly type: "focus"; readonly id: string }
  | { readonly type: "toggle"; readonly id: string; readonly expand: boolean }
  | { readonly type: "open"; readonly id: string }
  | { readonly type: "expandMany"; readonly ids: readonly string[] };

/**
 * What a key does in the tree, by the WAI-ARIA tree view pattern: Up and Down move, Home and End
 * go to the ends, Right opens a row or goes to its first child, Left closes a row or goes to its
 * parent, Enter and Space open a file or toggle a folder, `*` opens the siblings, and a letter goes
 * to the next row that starts with it. The caller leaves out keys with Ctrl, Alt or Meta.
 */
export function treeKeyAction(
  rows: readonly TreeRow[],
  currentId: string | null,
  key: string,
): TreeKeyAction | null {
  const index = rows.findIndex((row) => row.id === currentId);
  const row = rows[index];
  if (row === undefined) {
    const first = rows[0];
    return first ? { type: "focus", id: first.id } : null;
  }
  const focus = (target: TreeRow | undefined): TreeKeyAction | null =>
    target ? { type: "focus", id: target.id } : null;
  switch (key) {
    case "ArrowDown":
      return focus(rows[index + 1]);
    case "ArrowUp":
      return focus(rows[index - 1]);
    case "Home":
      return focus(rows[0]);
    case "End":
      return focus(rows[rows.length - 1]);
    case "ArrowRight": {
      if (!row.expandable) {
        return null;
      }
      if (!row.expanded) {
        return { type: "toggle", id: row.id, expand: true };
      }
      const child = rows[index + 1];
      return child !== undefined && child.parentId === row.id ? focus(child) : null;
    }
    case "ArrowLeft":
      if (row.expandable && row.expanded) {
        return { type: "toggle", id: row.id, expand: false };
      }
      return row.parentId !== null ? { type: "focus", id: row.parentId } : null;
    case "Enter":
    case " ":
      return row.expandable
        ? { type: "toggle", id: row.id, expand: !row.expanded }
        : { type: "open", id: row.id };
    case "*": {
      const ids = rows
        .filter((other) => other.parentId === row.parentId && other.expandable && !other.expanded)
        .map((other) => other.id);
      return ids.length > 0 ? { type: "expandMany", ids } : null;
    }
    default:
      break;
  }
  if (key.length === 1 && key.trim().length > 0) {
    const letter = key.toLowerCase();
    for (let step = 1; step <= rows.length; step += 1) {
      const candidate = rows[(index + step) % rows.length];
      if (candidate !== undefined && candidate.label.toLowerCase().startsWith(letter)) {
        return focus(candidate);
      }
    }
  }
  return null;
}
