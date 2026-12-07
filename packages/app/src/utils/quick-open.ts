import { looksLikePath } from "./format.js";
import { fuzzyMatch, indicesInTail } from "./match.js";

/** One row of quick open. */
export interface QuickOpenItem {
  /** `path` opens the typed path, `file` a file of a mounted folder, `recent` a recent file. */
  readonly kind: "path" | "file" | "recent";
  /** Unique among the rows; the document id for files. */
  readonly id: string;
  readonly title: string;
  readonly sub: string;
  /** The letters of the title that the query matched. */
  readonly titleMatch: readonly number[];
}

export interface QuickOpenSource {
  readonly folders: readonly {
    readonly name: string;
    readonly files: readonly { readonly doc_id: string; readonly name: string; readonly rel_path: string }[];
  }[];
  readonly recent: readonly { readonly doc_id: string; readonly name: string; readonly dir_label: string }[];
}

/** At most this many rows of each group. */
export const QUICK_OPEN_GROUP_LIMIT = 12;

/**
 * The rows of quick open for `query`: the typed path first when the query looks like one, then
 * the files of the mounted folders ranked by fuzzy match, then recent files that no folder holds.
 * With no query: the recent files, then the first files of the folders.
 */
export function quickOpenItems(query: string, source: QuickOpenSource): QuickOpenItem[] {
  const trimmed = query.trim();
  const items: QuickOpenItem[] = [];
  if (trimmed.length > 0 && looksLikePath(trimmed)) {
    items.push({ kind: "path", id: `path:${trimmed}`, title: trimmed, sub: "", titleMatch: [] });
    return items;
  }

  const seen = new Set<string>();
  const ranked: { item: QuickOpenItem; score: number }[] = [];
  for (const folder of source.folders) {
    for (const file of folder.files) {
      const path = `${folder.name}/${file.rel_path.replace(/\\/g, "/")}`;
      const match = fuzzyMatch(trimmed, path);
      if (match === null) {
        continue;
      }
      const dir = path.slice(0, Math.max(0, path.length - file.name.length - 1));
      ranked.push({
        item: {
          kind: "file",
          id: file.doc_id,
          title: file.name,
          sub: dir,
          titleMatch: indicesInTail(match.indices, path.length, file.name.length),
        },
        score: match.score,
      });
    }
  }

  const recentItems: QuickOpenItem[] = [];
  for (const entry of source.recent) {
    const path = `${entry.dir_label}/${entry.name}`;
    const match = fuzzyMatch(trimmed, path);
    if (match === null) {
      continue;
    }
    recentItems.push({
      kind: "recent",
      id: entry.doc_id,
      title: entry.name,
      sub: entry.dir_label,
      titleMatch: indicesInTail(match.indices, path.length, entry.name.length),
    });
  }

  if (trimmed.length === 0) {
    for (const item of recentItems.slice(0, QUICK_OPEN_GROUP_LIMIT)) {
      seen.add(item.id);
      items.push(item);
    }
    for (const { item } of ranked) {
      if (items.length >= QUICK_OPEN_GROUP_LIMIT * 2) {
        break;
      }
      if (!seen.has(item.id)) {
        seen.add(item.id);
        items.push(item);
      }
    }
    return items;
  }

  ranked.sort((a, b) => a.score - b.score);
  for (const { item } of ranked.slice(0, QUICK_OPEN_GROUP_LIMIT)) {
    seen.add(item.id);
    items.push(item);
  }
  for (const item of recentItems) {
    if (!seen.has(item.id)) {
      seen.add(item.id);
      items.push(item);
    }
  }
  return items.slice(0, QUICK_OPEN_GROUP_LIMIT * 2);
}
