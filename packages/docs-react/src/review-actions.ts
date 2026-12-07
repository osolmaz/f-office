import {
  applyEdits,
  init,
  type CommentInfo,
  type EditOperation,
  type HighlightItem,
  type MarkupMode,
  type Revision,
  type RevisionBox,
  type RevisionKind,
  type WasmInitSource,
} from "@f-office/docs";

export interface MarkupModeOption {
  readonly value: MarkupMode;
  readonly label: string;
  readonly description: string;
}

/** Ordered display options for {@link MarkupModeSwitcher}. */
export const MARKUP_MODE_OPTIONS: readonly MarkupModeOption[] = [
  {
    value: "no-markup",
    label: "No Markup",
    description: "Clean final text with all changes applied",
  },
  {
    value: "simple-markup",
    label: "Simple Markup",
    description: "Final text with left-margin change bars",
  },
  {
    value: "all-markup",
    label: "All Markup",
    description: "Inline insertions, deletions, and comment highlights",
  },
  {
    value: "original",
    label: "Original",
    description: "Pre-redline text before tracked changes",
  },
];

const MARKUP_MODE_LABELS: Record<MarkupMode, string> = {
  "no-markup": "No Markup",
  "simple-markup": "Simple Markup",
  "all-markup": "All Markup",
  original: "Original",
};

/** Human-readable label for a {@link MarkupMode}. */
export function markupModeLabel(mode: MarkupMode): string {
  return MARKUP_MODE_LABELS[mode];
}

const REVISION_KIND_LABELS: Record<RevisionKind, string> = {
  insert: "Inserted",
  delete: "Deleted",
  "move-from": "Moved from",
  "move-to": "Moved to",
  "paragraph-delete": "Paragraph deleted",
  "paragraph-insert": "Paragraph inserted",
  "row-insert": "Row inserted",
  "row-delete": "Row deleted",
  "format-change": "Formatting",
  other: "Change",
};

/** Human-readable badge label for a {@link RevisionKind}. */
export function revisionKindLabel(kind: RevisionKind): string {
  return REVISION_KIND_LABELS[kind];
}

/** Builds a page highlight overlay item for a revision or comment anchor box. */
export function highlightForBox(
  id: string,
  box: RevisionBox,
  kind: "revision" | "comment",
): HighlightItem {
  return {
    id,
    page: box.page,
    rects: [
      {
        left: box.left,
        top: box.top,
        width: box.width,
        height: box.height,
      },
    ],
    kind: kind === "comment" ? "review-comment" : "review-revision",
    color:
      kind === "comment"
        ? "rgba(217, 119, 6, 0.28)"
        : "rgba(37, 99, 235, 0.24)",
  };
}

/** Root comment plus its chronological replies. */
export interface CommentThread {
  readonly root: CommentInfo;
  readonly replies: readonly CommentInfo[];
}

/** One page group of revisions and comment threads in the review sidebar. */
export interface ReviewPageGroup {
  /** 0-based page index, or `null` for unanchored document-level items. */
  readonly page: number | null;
  readonly revisions: readonly Revision[];
  readonly threads: readonly CommentThread[];
}

export type ReviewKindFilter = "all" | "revisions" | "comments";

export interface ReviewFilter {
  readonly kind: ReviewKindFilter;
  readonly author: string;
  readonly showResolved: boolean;
}

/** Organizes flat comment rows into root threads with nested replies. */
export function buildCommentThreads(
  comments: readonly CommentInfo[],
): CommentThread[] {
  const byId = new Map<string, CommentInfo>();
  for (const comment of comments) {
    byId.set(comment.id, comment);
  }
  const repliesByRoot = new Map<string, CommentInfo[]>();
  const roots: CommentInfo[] = [];

  for (const comment of comments) {
    const parentId = comment.parentId;
    if (parentId !== null && byId.has(parentId)) {
      let rootId = parentId;
      const seen = new Set<string>([comment.id, rootId]);
      let current = byId.get(rootId);
      while (
        current?.parentId !== null &&
        current?.parentId !== undefined &&
        byId.has(current.parentId) &&
        !seen.has(current.parentId)
      ) {
        rootId = current.parentId;
        seen.add(rootId);
        current = byId.get(rootId);
      }
      const list = repliesByRoot.get(rootId) ?? [];
      list.push(comment);
      repliesByRoot.set(rootId, list);
    } else {
      roots.push(comment);
    }
  }

  return roots.map((root) => ({
    root,
    replies: repliesByRoot.get(root.id) ?? [],
  }));
}

/** Collects sorted unique author names across revisions and comments. */
export function collectReviewAuthors(
  revisions: readonly Revision[],
  comments: readonly CommentInfo[],
): string[] {
  const authors = new Set<string>();
  for (const rev of revisions) {
    if (rev.author.trim()) {
      authors.add(rev.author);
    }
  }
  for (const comment of comments) {
    if (comment.author.trim()) {
      authors.add(comment.author);
    }
  }
  return [...authors].sort((a, b) => a.localeCompare(b));
}

/** Filters revisions and comment threads and groups them by 0-based page index. */
export function groupReviewItems(
  revisions: readonly Revision[],
  comments: readonly CommentInfo[],
  filter: ReviewFilter,
): ReviewPageGroup[] {
  const groups = new Map<
    number | null,
    { revisions: Revision[]; threads: CommentThread[] }
  >();
  const ensure = (page: number | null) => {
    let bucket = groups.get(page);
    if (!bucket) {
      bucket = { revisions: [], threads: [] };
      groups.set(page, bucket);
    }
    return bucket;
  };

  if (filter.kind === "all" || filter.kind === "revisions") {
    for (const rev of revisions) {
      if (filter.author && rev.author !== filter.author) {
        continue;
      }
      const page = rev.boxes[0]?.page ?? null;
      ensure(page).revisions.push(rev);
    }
  }

  if (filter.kind === "all" || filter.kind === "comments") {
    for (const thread of buildCommentThreads(comments)) {
      if (!filter.showResolved && thread.root.resolved) {
        continue;
      }
      if (filter.author) {
        const matchesAuthor =
          thread.root.author === filter.author ||
          thread.replies.some((reply) => reply.author === filter.author);
        if (!matchesAuthor) {
          continue;
        }
      }
      const page = thread.root.boxes[0]?.page ?? null;
      ensure(page).threads.push(thread);
    }
  }

  return [...groups.entries()]
    .sort(([a], [b]) => {
      if (a === null) return 1;
      if (b === null) return -1;
      return a - b;
    })
    .map(([page, items]) => ({
      page,
      revisions: items.revisions,
      threads: items.threads,
    }));
}

/** Builds an operation accepting one tracked revision by ID. */
export function acceptRevisionOp(id: string): EditOperation {
  return { op: "accept", at: `revision:${id}` };
}

/** Builds an operation rejecting one tracked revision by ID. */
export function rejectRevisionOp(id: string): EditOperation {
  return { op: "reject", at: `revision:${id}` };
}

/** Builds an operation accepting all tracked revisions. */
export function acceptAllRevisionsOp(): EditOperation {
  return { op: "accept", at: "revisions" };
}

/** Builds an operation rejecting all tracked revisions. */
export function rejectAllRevisionsOp(): EditOperation {
  return { op: "reject", at: "revisions" };
}

/** Builds an operation adding a threaded reply to an existing comment ID. */
export function replyCommentOp(
  parentId: string,
  text: string,
  author: string,
): EditOperation {
  return {
    op: "add",
    at: `comment:${parentId}`,
    comment: { author, value: text },
  };
}

/** Builds an operation resolving or reopening a comment thread. */
export function toggleResolveCommentOp(
  id: string,
  resolved: boolean,
): EditOperation {
  return {
    op: "replace",
    at: `comment:${id}`,
    resolved,
  };
}

/** Builds an operation deleting a comment (and its descendant replies if root). */
export function deleteCommentOp(id: string): EditOperation {
  return {
    op: "remove",
    at: `comment:${id}`,
  };
}

/** Applies review edit operations via `@f-office/docs` (`@f-office/core` WASM) and returns updated DOCX bytes. */
export async function applyReviewOperations(
  docx: Uint8Array,
  operations: readonly EditOperation[],
  wasmSource?: WasmInitSource,
): Promise<Uint8Array> {
  await init(wasmSource);
  const result = applyEdits(docx, [...operations]);
  return result.docx;
}
