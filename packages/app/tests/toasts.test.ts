import { describe, expect, it } from "vitest";
import {
  delayToasts,
  editActor,
  editToast,
  editToastKey,
  findToast,
  nextExpiry,
  plainToast,
  pruneToasts,
  TOAST_LIFETIME_MS,
  TOAST_LIMIT,
  toastLevel,
  upsertToast,
  type EditEvent,
  type ToastItem,
} from "../src/utils/toasts.js";

const AGENT_EDIT: EditEvent = {
  docId: "d1",
  docName: "report.docx",
  source: "agent",
  summary: "Replaced paragraph p12",
  actor: "Claude Code",
};

function toast(id: string, expiresAt: number | null, key: string | null = null): ToastItem {
  return { id, key, level: "info", title: id, meta: null, docId: null, count: 1, actions: [], expiresAt };
}

describe("toastLevel", () => {
  it("keeps warning and error and reads the rest as info", () => {
    expect(toastLevel("warning")).toBe("warning");
    expect(toastLevel("error")).toBe("error");
    expect(toastLevel("info")).toBe("info");
    expect(toastLevel("debug")).toBe("info");
  });
});

describe("editToastKey", () => {
  it("merges agent, CLI and disk edits per document and source", () => {
    expect(editToastKey({ docId: "d1", source: "agent" })).toBe("edit:d1:agent");
    expect(editToastKey({ docId: "d1", source: "cli" })).toBe("edit:d1:cli");
    expect(editToastKey({ docId: "d2", source: "disk" })).toBe("edit:d2:disk");
  });

  it("never merges undo, redo and restore", () => {
    expect(editToastKey({ docId: "d1", source: "undo" })).toBeNull();
    expect(editToastKey({ docId: "d1", source: "redo" })).toBeNull();
    expect(editToastKey({ docId: "d1", source: "restore" })).toBeNull();
  });
});

describe("editToast", () => {
  it("makes the first toast of an edit", () => {
    expect(editToast(undefined, AGENT_EDIT, 1_000, "t-1")).toEqual({
      id: "t-1",
      key: "edit:d1:agent",
      level: "info",
      title: "Replaced paragraph p12",
      meta: "Claude Code",
      docId: "d1",
      count: 1,
      actions: ["undo", "compare"],
      expiresAt: 1_000 + (TOAST_LIFETIME_MS.info ?? 0),
    });
  });

  it("merges later edits into the same toast and starts its time again", () => {
    const first = editToast(undefined, AGENT_EDIT, 1_000, "t-1");
    const second = editToast(first, { ...AGENT_EDIT, summary: "Inserted table t2" }, 3_000, "t-2");
    expect(second.id).toBe("t-1");
    expect(second.count).toBe(2);
    expect(second.title).toBe("2 edits");
    expect(second.meta).toBe("Claude Code · Latest: Inserted table t2");
    expect(second.expiresAt).toBe(3_000 + (TOAST_LIFETIME_MS.info ?? 0));
    const third = editToast(second, AGENT_EDIT, 4_000, "t-3");
    expect(third.title).toBe("3 edits");
    expect(third.id).toBe("t-1");
  });

  it("does not merge into a toast of another key", () => {
    const other = editToast(undefined, { ...AGENT_EDIT, docId: "d2" }, 1_000, "t-1");
    const next = editToast(other, AGENT_EDIT, 2_000, "t-2");
    expect(next.id).toBe("t-2");
    expect(next.count).toBe(1);
  });

  it("does not merge undo toasts and offers redo after an undo", () => {
    const undo = { ...AGENT_EDIT, source: "undo", summary: "Undid Replaced paragraph p12" };
    const first = editToast(undefined, undo, 1_000, "t-1");
    const second = editToast(first, undo, 2_000, "t-2");
    expect(first.key).toBeNull();
    expect(first.actions).toEqual(["redo"]);
    expect(second.id).toBe("t-2");
    expect(second.count).toBe(1);
  });

  it("gives each source its actions", () => {
    const actions = (source: string) => editToast(undefined, { ...AGENT_EDIT, source }, 0, "t").actions;
    expect(actions("cli")).toEqual(["undo", "compare"]);
    expect(actions("disk")).toEqual([]);
    expect(actions("redo")).toEqual(["undo"]);
    expect(actions("restore")).toEqual(["undo"]);
    expect(actions("unknown")).toEqual([]);
  });

  it("names the document when nobody is known", () => {
    expect(editToast(undefined, { ...AGENT_EDIT, actor: null }, 0, "t").meta).toBe("report.docx");
  });
});

describe("plainToast", () => {
  it("keeps an error until closed and a warning for its lifetime", () => {
    const error = plainToast({ level: "error", title: "The undo was not applied." }, 1_000, "t-1");
    expect(error.expiresAt).toBeNull();
    expect(error.key).toBeNull();
    expect(error.meta).toBeNull();
    expect(error.docId).toBeNull();
    expect(error.actions).toEqual([]);
    const warning = plainToast({ level: "warning", title: "Moved", docId: "d1" }, 1_000, "t-2");
    expect(warning.expiresAt).toBe(1_000 + (TOAST_LIFETIME_MS.warning ?? 0));
    expect(warning.docId).toBe("d1");
  });
});

describe("toast list", () => {
  it("keeps the newest toasts up to the limit", () => {
    let list: ToastItem[] = [];
    for (let i = 1; i <= TOAST_LIMIT + 1; i += 1) {
      list = upsertToast(list, toast(`t-${String(i)}`, null));
    }
    expect(list.map((item) => item.id)).toEqual(["t-2", "t-3", "t-4"]);
  });

  it("replaces a toast of the same id and moves it to the newest place", () => {
    const list = [toast("a", 10), toast("b", 20)];
    const next = upsertToast(list, { ...toast("a", 50), title: "new" });
    expect(next.map((item) => item.id)).toEqual(["b", "a"]);
    expect(next[1]?.title).toBe("new");
  });

  it("finds a toast by key", () => {
    const list = [toast("a", 10, "edit:d1:agent"), toast("b", 20)];
    expect(findToast(list, "edit:d1:agent")?.id).toBe("a");
    expect(findToast(list, "edit:d2:agent")).toBeUndefined();
    expect(findToast(list, null)).toBeUndefined();
  });

  it("drops toasts whose time ran out and keeps those that stay", () => {
    const list = [toast("a", 100), toast("b", 200), toast("c", null)];
    expect(pruneToasts(list, 100).map((item) => item.id)).toEqual(["b", "c"]);
    expect(pruneToasts(list, 1_000).map((item) => item.id)).toEqual(["c"]);
  });

  it("gives the first closing time", () => {
    expect(nextExpiry([toast("a", 300), toast("b", 100), toast("c", null)])).toBe(100);
    expect(nextExpiry([toast("c", null)])).toBeNull();
    expect(nextExpiry([])).toBeNull();
  });

  it("moves closing times later by the paused time", () => {
    const delayed = delayToasts([toast("a", 100), toast("b", null)], 250);
    expect(delayed.map((item) => item.expiresAt)).toEqual([350, null]);
    expect(delayToasts([toast("a", 100)], 0).map((item) => item.expiresAt)).toEqual([100]);
  });
});

describe("editActor", () => {
  const claude = { client_name: "claude-code", doc_id: "d1", state: "editing" };
  const codex = { client_name: "codex", doc_id: "d2", state: "reading" };

  it("names the change's own client first", () => {
    expect(editActor({ source: "agent", client_name: "cursor" }, [claude], "d1")).toBe("Cursor");
  });

  it("names the CLI and nobody for other sources", () => {
    expect(editActor({ source: "cli", client_name: null }, [claude], "d1")).toBe("foffice edit");
    expect(editActor({ source: "disk", client_name: null }, [claude], "d1")).toBeNull();
    expect(editActor({ source: "undo", client_name: null }, [claude], "d1")).toBeNull();
  });

  it("names the agent that edits the document", () => {
    const idleOnDoc = { client_name: "pi", doc_id: "d1", state: "idle" };
    expect(editActor({ source: "agent", client_name: null }, [idleOnDoc, claude, codex], "d1")).toBe("Claude Code");
    expect(editActor({ source: "agent", client_name: null }, [codex, idleOnDoc], "d1")).toBe("Pi");
  });

  it("names the only agent, and else says Agent", () => {
    expect(editActor({ source: "agent", client_name: null }, [codex], "d1")).toBe("Codex");
    expect(editActor({ source: "agent", client_name: null }, [codex, { ...codex, client_name: "pi" }], "d1")).toBe(
      "Agent",
    );
    expect(editActor({ source: "agent", client_name: null }, [], "d1")).toBe("Agent");
  });
});
