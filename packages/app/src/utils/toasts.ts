import { formatClientName } from "./disambiguate.js";

export type ToastLevel = "info" | "warning" | "error";

/** A button of a toast; the app maps each to its command. */
export type ToastAction = "undo" | "redo" | "compare";

export interface ToastItem {
  /** Stable for the toast's life: a coalesced edit toast keeps its id while it counts up. */
  readonly id: string;
  /** Toasts with the same key merge into one; null for a toast that never merges. */
  readonly key: string | null;
  readonly level: ToastLevel;
  readonly title: string;
  readonly meta: string | null;
  readonly docId: string | null;
  /** How many events the toast stands for. */
  readonly count: number;
  readonly actions: readonly ToastAction[];
  /** Epoch milliseconds when the toast closes by itself, or null when it stays until closed. */
  readonly expiresAt: number | null;
}

/** At most this many toasts show; the oldest goes first. */
export const TOAST_LIMIT = 3;

/** How long a toast stays after its last event, by level; null stays until closed. */
export const TOAST_LIFETIME_MS: Readonly<Record<ToastLevel, number | null>> = {
  info: 5_000,
  warning: 8_000,
  error: null,
};

/** The level of a server toast; unknown levels count as info. */
export function toastLevel(raw: string): ToastLevel {
  return raw === "warning" || raw === "error" ? raw : "info";
}

/** One change of a document, as `last_change` reports it. */
export interface EditEvent {
  readonly docId: string;
  readonly docName: string;
  /** `agent`, `cli`, `disk`, `undo`, `redo` or `restore`. */
  readonly source: string;
  readonly summary: string;
  /** Who made the change, such as "Claude Code", or null when unknown. */
  readonly actor: string | null;
}

/** Sources whose changes merge into one toast while it shows. */
const COALESCED_SOURCES: ReadonlySet<string> = new Set(["agent", "cli", "disk"]);

/** What a toast offers after a change of each source. */
const ACTIONS_BY_SOURCE: Readonly<Record<string, readonly ToastAction[]>> = {
  agent: ["undo", "compare"],
  cli: ["undo", "compare"],
  disk: [],
  undo: ["redo"],
  redo: ["undo"],
  restore: ["undo"],
};

/** The merge key of an edit's toast, or null when edits of its source never merge. */
export function editToastKey(edit: Pick<EditEvent, "docId" | "source">): string | null {
  return COALESCED_SOURCES.has(edit.source) ? `edit:${edit.docId}:${edit.source}` : null;
}

/**
 * The toast for `edit`. With `prev`, the toast of the same key that still shows, the edit merges
 * into it: the count goes up, the title says how many edits there were, and the time starts again.
 */
export function editToast(
  prev: ToastItem | undefined,
  edit: EditEvent,
  now: number,
  newId: string,
): ToastItem {
  const key = editToastKey(edit);
  const merged = key !== null && prev !== undefined && prev.key === key ? prev : undefined;
  const count = merged ? merged.count + 1 : 1;
  const who = edit.actor ?? edit.docName;
  const lifetime = TOAST_LIFETIME_MS.info;
  return {
    id: merged?.id ?? newId,
    key,
    level: "info",
    title: count === 1 ? edit.summary : `${String(count)} edits`,
    meta: count === 1 ? who : `${who} · Latest: ${edit.summary}`,
    docId: edit.docId,
    count,
    actions: ACTIONS_BY_SOURCE[edit.source] ?? [],
    expiresAt: lifetime === null ? null : now + lifetime,
  };
}

/** A toast that never merges, such as a server message or an error. */
export function plainToast(
  input: {
    readonly level: ToastLevel;
    readonly title: string;
    readonly meta?: string | null;
    readonly docId?: string | null;
    readonly actions?: readonly ToastAction[];
  },
  now: number,
  newId: string,
): ToastItem {
  const lifetime = TOAST_LIFETIME_MS[input.level];
  return {
    id: newId,
    key: null,
    level: input.level,
    title: input.title,
    meta: input.meta ?? null,
    docId: input.docId ?? null,
    count: 1,
    actions: input.actions ?? [],
    expiresAt: lifetime === null ? null : now + lifetime,
  };
}

/** Adds `toast`, or replaces the toast of its id, as the newest; keeps the newest `limit`. */
export function upsertToast(
  list: readonly ToastItem[],
  toast: ToastItem,
  limit = TOAST_LIMIT,
): ToastItem[] {
  const next = [...list.filter((item) => item.id !== toast.id), toast];
  return next.slice(-limit);
}

/** The toast of `key` that still shows. */
export function findToast(list: readonly ToastItem[], key: string | null): ToastItem | undefined {
  return key === null ? undefined : list.find((item) => item.key === key);
}

/** The toasts whose time has not run out at `now`. */
export function pruneToasts(list: readonly ToastItem[], now: number): ToastItem[] {
  return list.filter((item) => item.expiresAt === null || item.expiresAt > now);
}

/** The first time at which a toast closes by itself, or null. */
export function nextExpiry(list: readonly ToastItem[]): number | null {
  let soonest: number | null = null;
  for (const item of list) {
    if (item.expiresAt !== null && (soonest === null || item.expiresAt < soonest)) {
      soonest = item.expiresAt;
    }
  }
  return soonest;
}

/** Moves every closing time `ms` later: the time that the toasts were paused under the pointer. */
export function delayToasts(list: readonly ToastItem[], ms: number): ToastItem[] {
  if (ms <= 0) {
    return [...list];
  }
  return list.map((item) =>
    item.expiresAt === null ? item : { ...item, expiresAt: item.expiresAt + ms },
  );
}

/** The part of an agent that names who edits which document. */
export interface AgentLike {
  readonly client_name: string;
  readonly doc_id: string | null;
  readonly state: string;
}

/** Who made a change: its own client name, the foffice command, or the agent at work on it. */
export function editActor(
  change: { readonly source: string; readonly client_name: string | null },
  agents: readonly AgentLike[],
  docId: string,
): string | null {
  if (change.client_name) {
    return formatClientName(change.client_name);
  }
  if (change.source === "cli") {
    return "foffice edit";
  }
  if (change.source !== "agent") {
    return null;
  }
  const onDoc = agents.filter((agent) => agent.doc_id === docId);
  const author =
    onDoc.find((agent) => agent.state === "editing") ??
    onDoc[0] ??
    (agents.length === 1 ? agents[0] : undefined);
  return author ? formatClientName(author.client_name) : "Agent";
}
