import { describe, expect, it } from "vitest";
import {
  docTooltip,
  formatClock,
  isApplePlatform,
  lastSegment,
  looksLikePath,
  modKey,
  portLabel,
  revisionAuthor,
  revisionLabel,
} from "../src/utils/format.js";

const AT_0131 = new Date(2026, 11, 6, 1, 31).toISOString();

describe("formatClock", () => {
  it("gives the local time as HH:MM", () => {
    expect(formatClock(AT_0131)).toBe("01:31");
  });

  it("gives nothing for a bad time", () => {
    expect(formatClock("not a time")).toBe("");
  });
});

describe("revisionAuthor", () => {
  it("names the client first, then the source", () => {
    expect(revisionAuthor({ source: "agent", client_name: "codex" })).toBe("Codex");
    expect(revisionAuthor({ source: "cli", client_name: null })).toBe("foffice edit");
    expect(revisionAuthor({ source: "disk", client_name: null })).toBe("On disk");
    expect(revisionAuthor({ source: "undo", client_name: null })).toBe("Undo");
    expect(revisionAuthor({ source: "redo", client_name: null })).toBe("Redo");
    expect(revisionAuthor({ source: "restore", client_name: null })).toBe("Restore");
    expect(revisionAuthor({ source: "agent", client_name: null })).toBe("Agent");
  });
});

describe("revisionLabel", () => {
  it("joins the time, the author and the summary", () => {
    expect(
      revisionLabel({ at: AT_0131, source: "agent", client_name: "claude-code", summary: "Replaced paragraph p12" }),
    ).toBe("01:31 · Claude Code · Replaced paragraph p12");
  });

  it("leaves out empty parts", () => {
    expect(revisionLabel({ at: "bad", source: "cli", client_name: null, summary: "" })).toBe("foffice edit");
  });
});

describe("lastSegment", () => {
  it("gives the last folder of a label", () => {
    expect(lastSegment("~/Documents/q4")).toBe("q4");
    expect(lastSegment("C:\\Users\\me\\docs\\")).toBe("docs");
    expect(lastSegment("q4")).toBe("q4");
  });

  it("gives the label itself when it has no segment", () => {
    expect(lastSegment("/")).toBe("/");
  });
});

describe("portLabel", () => {
  it("gives the port, or the host without one", () => {
    expect(portLabel("http://127.0.0.1:4190")).toBe(":4190");
    expect(portLabel("http://localhost/")).toBe("localhost");
  });

  it("gives nothing for no URL and the text for a bad one", () => {
    expect(portLabel(null)).toBe("");
    expect(portLabel(undefined)).toBe("");
    expect(portLabel("not a url")).toBe("not a url");
  });
});

describe("platform keys", () => {
  it("finds Apple platforms", () => {
    expect(isApplePlatform("Mozilla/5.0 (Macintosh; Intel Mac OS X 14_5)")).toBe(true);
    expect(isApplePlatform("Mozilla/5.0 (iPad; CPU OS 17_0 like Mac OS X)")).toBe(true);
    expect(isApplePlatform("Mozilla/5.0 (Windows NT 10.0; Win64; x64)")).toBe(false);
    expect(isApplePlatform("Mozilla/5.0 (X11; Linux x86_64)")).toBe(false);
  });

  it("names the command key for the platform", () => {
    expect(modKey("O", true)).toBe("⌘O");
    expect(modKey("O", false)).toBe("Ctrl+O");
  });
});

describe("looksLikePath", () => {
  it("knows absolute, home, relative, network and drive paths", () => {
    for (const path of ["/tmp/a.docx", "~/x", " ~/x ", "./a.docx", "../a.docx", "\\\\server\\share", "C:\\x", "c:/x"]) {
      expect(looksLikePath(path)).toBe(true);
    }
  });

  it("reads other text as a filter", () => {
    for (const text of ["report", "q4/notes", "", "c:x"]) {
      expect(looksLikePath(text)).toBe(false);
    }
  });
});

describe("docTooltip", () => {
  it("gives the full place and the trouble of a document", () => {
    expect(docTooltip({ name: "report.docx", dir_label: "~/Documents/q4", status: "ready" })).toBe(
      "~/Documents/q4/report.docx",
    );
    expect(docTooltip({ name: "report.docx", dir_label: "", status: "ready" })).toBe("report.docx");
    expect(docTooltip({ name: "a.docx", dir_label: "~/x", status: "missing" })).toBe(
      "~/x/a.docx\nMoved or deleted on disk",
    );
    expect(docTooltip({ name: "a.docx", dir_label: "~/x", status: "error" })).toBe(
      "~/x/a.docx\nThis file cannot be shown",
    );
  });
});
