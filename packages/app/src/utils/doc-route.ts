import type { AppState } from "../store/types.js";

/**
 * Routing of one browser tab to one document via GitHub/Jupyter-style readable workspace paths:
 *
 * - Single mounted folder:  `/d/<rel_path>` (e.g. `/d/q4/quarterly-report.docx`)
 * - Multiple folders:       `/d/<folder_name>/<rel_path>` (e.g. `/d/foffice-demo/q4/quarterly-report.docx`)
 * - Standalone file:        `/d/<name>` (disambiguated by `<dir_label>/<name>` or `~<id6>` only on collision)
 * - Fallback / legacy URLs: `/d/~<doc_id>` and `/?doc=<doc_id>` still resolve and upgrade in place.
 *
 * Internal 16-hex `doc_id` hashes stay confined to `/api/docs/:id/...` and never leak host paths.
 */

/** URL path prefix for readable document routes. */
export const DOC_ROUTE_PREFIX = "/d/";

/** Legacy query parameter kept for backwards-compatible resolution of old links. */
export const DOC_PARAM = "doc";

/** The local storage key that holds the id of the browser tab that the person used last. */
export const LEAD_TAB_KEY = "f-office-local:lead-tab";

/** The parts of `window.location` that the routing reads. */
export interface LocationLike {
  readonly pathname: string;
  readonly search: string;
  readonly hash: string;
}

/** The part of `window.localStorage` that the lead tab record uses. */
export interface LeadStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

/** A parsed document route from the browser location. */
export type ParsedDocRoute =
  | { readonly kind: "path"; readonly path: string }
  | { readonly kind: "id"; readonly docId: string };

/** Bidirectional lookup between opaque `doc_id`s and readable `/d/<path>` route paths. */
export interface DocRouteIndex {
  readonly pathByDocId: ReadonlyMap<string, string>;
  readonly docIdByPath: ReadonlyMap<string, string>;
}

function normalizeRelPath(raw: string): string {
  return raw
    .replace(/\\/g, "/")
    .split("/")
    .filter((segment) => segment.length > 0 && segment !== ".")
    .join("/");
}

/** Encodes each path segment individually so `/` stays readable in the address bar. */
export function encodeDocPath(path: string): string {
  const normalized = normalizeRelPath(path);
  if (!normalized) {
    return "";
  }
  return normalized
    .split("/")
    .map((segment) => encodeURIComponent(segment))
    .join("/");
}

/** Decodes a percent-encoded `/d/...` suffix into a normalized slash-separated path. */
export function decodeDocPath(raw: string): string {
  return raw
    .split("/")
    .filter((segment) => segment.length > 0)
    .map((segment) => {
      try {
        return decodeURIComponent(segment);
      } catch {
        return segment;
      }
    })
    .filter((segment) => segment.length > 0 && segment !== ".")
    .join("/");
}

/** Legacy helper: reads `?doc=<id>` from a search string, or null when absent/empty. */
export function readDocParam(search: string): string | null {
  const value = new URLSearchParams(search).get(DOC_PARAM)?.trim();
  return value ? value : null;
}

/** Parses `/d/<path>`, `/d/~<doc_id>`, or legacy `/?doc=<doc_id>` from a location. */
export function readDocRoute(location: LocationLike): ParsedDocRoute | null {
  if (location.pathname.startsWith(DOC_ROUTE_PREFIX)) {
    const raw = location.pathname.slice(DOC_ROUTE_PREFIX.length);
    const decoded = decodeDocPath(raw);
    if (decoded.startsWith("~") && decoded.length > 1 && !decoded.includes("/")) {
      return { kind: "id", docId: decoded.slice(1) };
    }
    if (decoded.length > 0) {
      return { kind: "path", path: decoded };
    }
  }
  const legacyId = readDocParam(location.search);
  if (legacyId) {
    return { kind: "id", docId: legacyId };
  }
  return null;
}

function withDisambiguator(path: string, docId: string): string {
  const suffix = `~${docId.slice(0, 6)}`;
  const dot = path.lastIndexOf(".");
  const slash = path.lastIndexOf("/");
  if (dot > slash + 1) {
    return `${path.slice(0, dot)}${suffix}${path.slice(dot)}`;
  }
  return `${path}${suffix}`;
}

/**
 * Builds deterministic readable route paths for every document known to `state` (mounted folders,
 * open docs, and recent entries), plus alias lookups so bookmarks survive mounting/unmounting
 * additional folders.
 */
export function buildDocRouteIndex(state: AppState | null): DocRouteIndex {
  const pathByDocId = new Map<string, string>();
  const docIdByPath = new Map<string, string>();
  if (!state) {
    return { pathByDocId, docIdByPath };
  }

  const folders = Object.values(state.folders).sort((a, b) => a.folder_id.localeCompare(b.folder_id));
  const folderNameCounts = new Map<string, number>();
  for (const folder of folders) {
    const key = normalizeRelPath(folder.name) || folder.folder_id.slice(0, 6);
    folderNameCounts.set(key, (folderNameCounts.get(key) ?? 0) + 1);
  }

  const folderSlug = new Map<string, string>();
  for (const folder of folders) {
    const base = normalizeRelPath(folder.name) || folder.folder_id.slice(0, 6);
    folderSlug.set(
      folder.folder_id,
      (folderNameCounts.get(base) ?? 0) > 1 ? `${base}~${folder.folder_id.slice(0, 4)}` : base,
    );
  }

  const singleFolder = folders.length === 1;
  const unprefixedCounts = new Map<string, number>();
  for (const folder of folders) {
    for (const file of Object.values(folder.files)) {
      const rel = normalizeRelPath(file.rel_path || file.name);
      unprefixedCounts.set(rel, (unprefixedCounts.get(rel) ?? 0) + 1);
    }
  }

  // 1. Mounted-folder files get clean workspace-relative paths first.
  for (const folder of folders) {
    const slug = folderSlug.get(folder.folder_id) ?? folder.folder_id.slice(0, 6);
    const files = Object.values(folder.files).sort((a, b) => a.rel_path.localeCompare(b.rel_path));
    for (const file of files) {
      if (pathByDocId.has(file.doc_id)) {
        continue;
      }
      const rel = normalizeRelPath(file.rel_path || file.name);
      const prefixed = `${slug}/${rel}`;
      const canonical = singleFolder ? rel : prefixed;
      const finalPath = docIdByPath.has(canonical) ? withDisambiguator(canonical, file.doc_id) : canonical;
      pathByDocId.set(file.doc_id, finalPath);
      docIdByPath.set(finalPath, file.doc_id);

      // Register the alternate form (prefixed when 1 folder, unprefixed when unique across folders)
      // so bookmarks keep working when a second folder is mounted or unmounted.
      if (singleFolder && !docIdByPath.has(prefixed)) {
        docIdByPath.set(prefixed, file.doc_id);
      } else if (!singleFolder && (unprefixedCounts.get(rel) ?? 0) === 1 && !docIdByPath.has(rel)) {
        docIdByPath.set(rel, file.doc_id);
      }
    }
  }

  // 2. Standalone open docs and recent entries outside mounted folders.
  const standalone: Array<{ readonly docId: string; readonly name: string; readonly dirLabel: string }> = [];
  const seen = new Set(pathByDocId.keys());
  for (const doc of Object.values(state.docs).sort((a, b) => a.doc_id.localeCompare(b.doc_id))) {
    if (!seen.has(doc.doc_id)) {
      seen.add(doc.doc_id);
      standalone.push({ docId: doc.doc_id, name: doc.name, dirLabel: doc.dir_label });
    }
  }
  for (const entry of state.workspace.recent) {
    if (!seen.has(entry.doc_id)) {
      seen.add(entry.doc_id);
      standalone.push({ docId: entry.doc_id, name: entry.name, dirLabel: entry.dir_label });
    }
  }

  const standaloneNameCounts = new Map<string, number>();
  for (const item of standalone) {
    const cleanName = normalizeRelPath(item.name);
    standaloneNameCounts.set(cleanName, (standaloneNameCounts.get(cleanName) ?? 0) + 1);
  }

  for (const item of standalone) {
    const cleanName = normalizeRelPath(item.name) || `~${item.docId}`;
    const cleanDir = normalizeRelPath(item.dirLabel);
    let candidate =
      (standaloneNameCounts.get(cleanName) ?? 0) > 1 && cleanDir ? `${cleanDir}/${cleanName}` : cleanName;
    if (docIdByPath.has(candidate)) {
      candidate = cleanDir && !candidate.includes("/") ? `${cleanDir}/${cleanName}` : candidate;
    }
    if (docIdByPath.has(candidate)) {
      candidate = withDisambiguator(candidate, item.docId);
    }
    pathByDocId.set(item.docId, candidate);
    docIdByPath.set(candidate, item.docId);
  }

  return { pathByDocId, docIdByPath };
}

/** Resolves a parsed location route back to a `doc_id` using the current workspace `state`. */
export function resolveDocRoute(route: ParsedDocRoute | null, state: AppState | null): string | null {
  if (!route) {
    return null;
  }
  if (route.kind === "id") {
    return route.docId;
  }
  if (!state) {
    return null;
  }
  const { docIdByPath } = buildDocRouteIndex(state);
  return docIdByPath.get(normalizeRelPath(route.path)) ?? null;
}

function searchWithoutDocParam(search: string): string {
  const params = new URLSearchParams(search);
  params.delete(DOC_PARAM);
  const query = params.toString();
  return query ? `?${query}` : "";
}

function pathnameForDoc(docId: string | null, state: AppState | null): string {
  if (docId === null) {
    return "/";
  }
  const routePath = buildDocRouteIndex(state).pathByDocId.get(docId);
  if (routePath) {
    return `${DOC_ROUTE_PREFIX}${encodeDocPath(routePath)}`;
  }
  return `${DOC_ROUTE_PREFIX}~${encodeURIComponent(docId)}`;
}

/**
 * The link of a document for a new browser tab: `/d/<readable-path>` with any unrelated query
 * parameters preserved, and without the hash (which can hold a single-use bootstrap token).
 */
export function docHref(location: LocationLike, docId: string, state: AppState | null = null): string {
  return `${pathnameForDoc(docId, state)}${searchWithoutDocParam(location.search)}`;
}

/** The current location updated to `/d/<readable-path>` (or `/` for null), preserving hash & extra params. */
export function locationWithDoc(
  location: LocationLike,
  docId: string | null,
  state: AppState | null = null,
): string {
  return `${pathnameForDoc(docId, state)}${searchWithoutDocParam(location.search)}${location.hash}`;
}

/** The pointer state of a click on a link. */
export interface LinkClick {
  readonly button: number;
  readonly metaKey: boolean;
  readonly ctrlKey: boolean;
  readonly shiftKey: boolean;
}

/**
 * Whether the browser itself handles a click on a document link: another button, or Cmd, Ctrl or
 * Shift held, which open the link in a new browser tab or window.
 */
export function opensElsewhere(click: LinkClick): boolean {
  return click.button !== 0 || click.metaKey || click.ctrlKey || click.shiftKey;
}

/** Records `tabId` as the browser tab that the person used last; a page without storage keeps nothing. */
export function claimLeadTab(storage: LeadStorage | null, tabId: string): void {
  try {
    storage?.setItem(LEAD_TAB_KEY, tabId);
  } catch {
    // Without storage every browser tab acts as the one used last.
  }
}

/**
 * Whether `tabId` is the browser tab that the person used last. Without storage, or before any tab
 * claimed it, every tab counts as that tab.
 */
export function isLeadTab(storage: LeadStorage | null, tabId: string): boolean {
  try {
    const lead = storage?.getItem(LEAD_TAB_KEY) ?? null;
    return lead === null || lead === tabId;
  } catch {
    return true;
  }
}

/** The document `step` places from `docId` in the open order, wrapping at the ends, or null. */
export function neighbourDoc(order: readonly string[], docId: string | null, step: number): string | null {
  if (order.length < 2 || docId === null) {
    return null;
  }
  const index = order.indexOf(docId);
  if (index < 0) {
    return null;
  }
  return order[(((index + step) % order.length) + order.length) % order.length] ?? null;
}
