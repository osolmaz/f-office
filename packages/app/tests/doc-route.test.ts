import { describe, expect, it } from "vitest";
import type { AppState, DocState, FolderState } from "../src/store/types.js";
import {
  buildDocRouteIndex,
  claimLeadTab,
  decodeDocPath,
  docHref,
  encodeDocPath,
  isLeadTab,
  locationWithDoc,
  neighbourDoc,
  opensElsewhere,
  readDocParam,
  readDocRoute,
  resolveDocRoute,
} from "../src/utils/doc-route.js";

function makeDoc(doc_id: string, name: string, dir_label = ""): DocState {
  return {
    doc_id,
    name,
    dir_label,
    rev: "rev1",
    size_bytes: 100,
    modified_at: "2026-12-06T00:00:00Z",
    page_count: 1,
    pages: [{ width_pt: 612, height_pt: 792 }],
    status: "ready",
    error: null,
    fidelity: { level: "exact", warning_count: 0 },
    undo: [],
    redo: [],
    last_change: null,
    unread_update: false,
    selection: null,
    annotations: {},
    pinned: null,
  };
}

function makeState(
  folders: Readonly<Record<string, FolderState>>,
  docs: Readonly<Record<string, DocState>> = {},
): AppState {
  return {
    server: {
      version: "0.4.2",
      protocol_version: 1,
      session: "default",
      pid: 1,
      base_url: "http://127.0.0.1:4190",
      mcp_url: "http://127.0.0.1:4190/mcp",
      discovery_label: "local",
      network_mode: "loopback",
      allowed_roots: [],
    },
    workspace: {
      tab_order: Object.keys(docs),
      active_doc_id: Object.keys(docs)[0] ?? null,
      recent: [],
    },
    folders,
    docs,
    agents: {},
  };
}

describe("doc-route helpers", () => {
  it("encodes and decodes readable /d/<path> routes and supports legacy ?doc= links", () => {
    expect(encodeDocPath("q4/My Report (v2).docx")).toBe("q4/My%20Report%20(v2).docx");
    expect(decodeDocPath("q4/My%20Report%20(v2).docx")).toBe("q4/My Report (v2).docx");

    expect(readDocParam("")).toBeNull();
    expect(readDocParam("?doc=")).toBeNull();
    expect(readDocParam("?foo=1&doc=abc123")).toBe("abc123");

    expect(readDocRoute({ pathname: "/", search: "", hash: "" })).toBeNull();
    expect(readDocRoute({ pathname: "/d/q4/My%20Report.docx", search: "", hash: "" })).toEqual({
      kind: "path",
      path: "q4/My Report.docx",
    });
    expect(readDocRoute({ pathname: "/d/~abc123", search: "", hash: "" })).toEqual({
      kind: "id",
      docId: "abc123",
    });
    expect(readDocRoute({ pathname: "/", search: "?doc=abc123", hash: "" })).toEqual({
      kind: "id",
      docId: "abc123",
    });
  });

  it("maps single-folder and multi-folder workspaces to clean GitHub/Jupyter URLs", () => {
    const folderA: FolderState = {
      folder_id: "f111111111111111",
      name: "foffice-demo",
      path_label: "/tmp/foffice-demo",
      status: "ready",
      truncated: false,
      files: {
        "q4/quarterly-report.docx": {
          doc_id: "e10877f7c641263c",
          name: "quarterly-report.docx",
          rel_path: "q4/quarterly-report.docx",
          modified_at: "2026-12-06T00:00:00Z",
          size_bytes: 100,
        },
        "untitled.docx": {
          doc_id: "171b75611c3528d1",
          name: "untitled.docx",
          rel_path: "untitled.docx",
          modified_at: "2026-12-06T00:00:00Z",
          size_bytes: 100,
        },
      },
    };
    const singleState = makeState({ [folderA.folder_id]: folderA });

    const loc = { pathname: "/", search: "?foo=1", hash: "#bootstrap=secret" };
    // Single folder omits the folder name prefix, keeps query params, drops bootstrap hash.
    expect(docHref(loc, "e10877f7c641263c", singleState)).toBe("/d/q4/quarterly-report.docx?foo=1");
    expect(docHref(loc, "171b75611c3528d1", singleState)).toBe("/d/untitled.docx?foo=1");
    expect(locationWithDoc(loc, "e10877f7c641263c", singleState)).toBe(
      "/d/q4/quarterly-report.docx?foo=1#bootstrap=secret",
    );
    expect(locationWithDoc({ pathname: "/d/untitled.docx", search: "?doc=old", hash: "" }, null, singleState)).toBe(
      "/",
    );

    // Resolves both unprefixed and folder-prefixed bookmarks cleanly.
    expect(resolveDocRoute({ kind: "path", path: "q4/quarterly-report.docx" }, singleState)).toBe(
      "e10877f7c641263c",
    );
    expect(resolveDocRoute({ kind: "path", path: "foffice-demo/q4/quarterly-report.docx" }, singleState)).toBe(
      "e10877f7c641263c",
    );

    // Two mounted folders prefix by folder name, while keeping unique unprefixed aliases working.
    const folderB: FolderState = {
      folder_id: "f222222222222222",
      name: "contracts",
      path_label: "/tmp/contracts",
      status: "ready",
      truncated: false,
      files: {
        "nda.docx": {
          doc_id: "aaaa1111bbbb2222",
          name: "nda.docx",
          rel_path: "nda.docx",
          modified_at: "2026-12-06T00:00:00Z",
          size_bytes: 100,
        },
      },
    };
    const multiState = makeState({ [folderA.folder_id]: folderA, [folderB.folder_id]: folderB });
    expect(docHref({ pathname: "/", search: "", hash: "" }, "e10877f7c641263c", multiState)).toBe(
      "/d/foffice-demo/q4/quarterly-report.docx",
    );
    expect(docHref({ pathname: "/", search: "", hash: "" }, "aaaa1111bbbb2222", multiState)).toBe(
      "/d/contracts/nda.docx",
    );
    expect(resolveDocRoute({ kind: "path", path: "q4/quarterly-report.docx" }, multiState)).toBe(
      "e10877f7c641263c",
    );
  });

  it("disambiguates standalone files with colliding names and falls back cleanly before state loads", () => {
    const state = makeState(
      {},
      {
        d111111111111111: makeDoc("d111111111111111", "notes.docx", "alpha"),
        d222222222222222: makeDoc("d222222222222222", "notes.docx", "beta"),
        d333333333333333: makeDoc("d333333333333333", "unique.docx", "gamma"),
      },
    );
    const index = buildDocRouteIndex(state);
    expect(index.pathByDocId.get("d111111111111111")).toBe("alpha/notes.docx");
    expect(index.pathByDocId.get("d222222222222222")).toBe("beta/notes.docx");
    expect(index.pathByDocId.get("d333333333333333")).toBe("unique.docx");

    // Fallback before state is loaded uses /d/~<doc_id>.
    expect(docHref({ pathname: "/", search: "", hash: "" }, "abc123", null)).toBe("/d/~abc123");
  });

  it("detects clicks that open in a new browser tab or window", () => {
    expect(opensElsewhere({ button: 0, metaKey: false, ctrlKey: false, shiftKey: false })).toBe(false);
    expect(opensElsewhere({ button: 1, metaKey: false, ctrlKey: false, shiftKey: false })).toBe(true);
    expect(opensElsewhere({ button: 0, metaKey: true, ctrlKey: false, shiftKey: false })).toBe(true);
    expect(opensElsewhere({ button: 0, metaKey: false, ctrlKey: true, shiftKey: false })).toBe(true);
    expect(opensElsewhere({ button: 0, metaKey: false, ctrlKey: false, shiftKey: true })).toBe(true);
  });

  it("tracks the lead browser tab and wraps neighbour document cycling", () => {
    const map = new Map<string, string>();
    const storage = {
      getItem: (k: string) => map.get(k) ?? null,
      setItem: (k: string, v: string) => {
        map.set(k, v);
      },
    };
    expect(isLeadTab(storage, "tab-a")).toBe(true);
    claimLeadTab(storage, "tab-a");
    expect(isLeadTab(storage, "tab-a")).toBe(true);
    expect(isLeadTab(storage, "tab-b")).toBe(false);

    expect(neighbourDoc(["d1"], "d1", 1)).toBeNull();
    expect(neighbourDoc(["d1", "d2", "d3"], "d1", -1)).toBe("d3");
    expect(neighbourDoc(["d1", "d2", "d3"], "d3", 1)).toBe("d1");
  });
});
