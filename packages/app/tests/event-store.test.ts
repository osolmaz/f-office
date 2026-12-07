import { describe, expect, it, vi } from "vitest";
import { LocalEventStore } from "../src/store/event-store.js";
import type { AppState } from "../src/store/types.js";
import {
  disambiguateLabels,
  formatAddresses,
  formatClientName,
} from "../src/utils/disambiguate.js";

const SAMPLE_STATE: AppState = {
  server: {
    version: "0.4.2",
    protocol_version: 1,
    session: "default",
    pid: 1234,
    base_url: "http://127.0.0.1:4190",
    mcp_url: "http://127.0.0.1:4190/mcp",
    discovery_label: "~/.cache/foffice/sessions/default/server.json",
    network_mode: "localhost",
    allowed_roots: [],
  },
  workspace: {
    tab_order: ["d1"],
    active_doc_id: "d1",
    recent: [],
  },
  docs: {},
  folders: {},
  agents: {},
};

describe("LocalEventStore", () => {
  it("applies sequential patches and flags sequence gaps for resync", () => {
    const store = new LocalEventStore();
    store.handleSnapshot(10, SAMPLE_STATE);
    expect(store.getSnapshot().seq).toBe(10);
    expect(store.getSnapshot().connection).toBe("connected");

    // Duplicate/old seq is ignored safely.
    expect(store.handlePatch(10, [])).toBe(true);
    // Exact next seq applies cleanly.
    expect(
      store.handlePatch(11, [
        { op: "replace", path: "/workspace/active_doc_id", value: "d2" },
      ]),
    ).toBe(true);
    expect(store.getSnapshot().state?.workspace.active_doc_id).toBe("d2");
    // Gap seq=13 (missed 12) returns false so caller resnapshots.
    expect(store.handlePatch(13, [])).toBe(false);
  });

  it("fans out transient signals to subscribers", () => {
    const store = new LocalEventStore();
    const fn = vi.fn();
    const unsub = store.onSignal(fn);
    store.handleSignal({
      kind: "toast",
      level: "info",
      message: "Updated",
      doc_id: "d1",
    });
    expect(fn).toHaveBeenCalledTimes(1);
    unsub();
    store.handleSignal({
      kind: "toast",
      level: "info",
      message: "Ignored",
      doc_id: "d1",
    });
    expect(fn).toHaveBeenCalledTimes(1);
  });
});

describe("disambiguate and formatting", () => {
  it("computes minimal folder disambiguators only for duplicate filenames", () => {
    const labels = disambiguateLabels([
      { id: "1", name: "report.docx", dir_label: "~/work/a/q4" },
      { id: "2", name: "report.docx", dir_label: "~/work/b/q4" },
      { id: "3", name: "unique.docx", dir_label: "~/work/c" },
    ]);
    expect(labels).toEqual({
      "1": "a/q4",
      "2": "b/q4",
      "3": "",
    });
  });

  it("formats contiguous paragraph ranges and client names", () => {
    expect(formatAddresses(["p12", "p13", "p14"])).toBe("p12–p14");
    expect(formatAddresses(["p4", "t1/r2/c1/p1", "p9"])).toBe("p4, t1/r2/c1/p1 +1");
    expect(formatClientName("claude-code")).toBe("Claude Code");
    expect(formatClientName("")).toBe("Agent");
  });
});
