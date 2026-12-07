import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { deflateRawSync } from "node:zlib";
import { beforeAll, describe, expect, it } from "vitest";

const testsDir = path.dirname(fileURLToPath(import.meta.url));
const pkgDir = path.resolve(testsDir, "..");
const repoDir = path.resolve(pkgDir, "..", "..");

const {
  init,
  Renderer,
  Session,
  applyEdits,
  redline,
  wasmMemoryBytes,
} = await import(path.join(pkgDir, "dist", "node.js"));

function crc32(buf) {
  let c = 0xffffffff;
  for (const byte of buf) {
    c ^= byte;
    for (let k = 0; k < 8; k += 1) {
      c = (c >>> 1) ^ (c & 1 ? 0xedb88320 : 0);
    }
  }
  return (c ^ 0xffffffff) >>> 0;
}

function makeDocx(paragraphs) {
  const body = paragraphs
    .map(
      (text) =>
        `<w:p><w:r><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/><w:sz w:val="24"/></w:rPr><w:t xml:space="preserve">${text}</w:t></w:r></w:p>`,
    )
    .join("");
  const entries = [
    [
      "[Content_Types].xml",
      '<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>',
    ],
    [
      "_rels/.rels",
      '<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>',
    ],
    [
      "word/document.xml",
      `<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>${body}<w:sectPr><w:pgSz w:w="12240" w:h="15840"/><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440"/></w:sectPr></w:body></w:document>`,
    ],
  ];
  const locals = [];
  const centrals = [];
  let offset = 0;
  for (const [name, content] of entries) {
    const nameBuf = Buffer.from(name, "utf8");
    const raw = Buffer.from(content, "utf8");
    const comp = deflateRawSync(raw);
    const crc = crc32(raw);

    const local = Buffer.alloc(30);
    local.writeUInt32LE(0x04034b50, 0);
    local.writeUInt16LE(20, 4);
    local.writeUInt16LE(8, 8);
    local.writeUInt32LE(crc, 14);
    local.writeUInt32LE(comp.length, 18);
    local.writeUInt32LE(raw.length, 22);
    local.writeUInt16LE(nameBuf.length, 26);
    locals.push(local, nameBuf, comp);

    const central = Buffer.alloc(46);
    central.writeUInt32LE(0x02014b50, 0);
    central.writeUInt16LE(20, 4);
    central.writeUInt16LE(20, 6);
    central.writeUInt16LE(8, 10);
    central.writeUInt32LE(crc, 16);
    central.writeUInt32LE(comp.length, 20);
    central.writeUInt32LE(raw.length, 24);
    central.writeUInt16LE(nameBuf.length, 28);
    central.writeUInt32LE(offset, 42);
    centrals.push(central, nameBuf);

    offset += local.length + nameBuf.length + comp.length;
  }
  const centralSize = centrals.reduce((sum, b) => sum + b.length, 0);
  const eocd = Buffer.alloc(22);
  eocd.writeUInt32LE(0x06054b50, 0);
  eocd.writeUInt16LE(entries.length, 8);
  eocd.writeUInt16LE(entries.length, 10);
  eocd.writeUInt32LE(centralSize, 12);
  eocd.writeUInt32LE(offset, 16);
  return new Uint8Array(Buffer.concat([...locals, ...centrals, eocd]));
}

function pagePixels(renderer, docx, markupMode) {
  const doc = renderer.openDocx(docx, { target: "word-win", markupMode });
  try {
    const img = doc.renderPage(0, 72);
    try {
      return {
        width: img.width,
        height: img.height,
        pixels: new Uint8ClampedArray(img.pixels),
        revisions: doc.revisions(),
        comments: doc.comments(),
        pdf: doc.exportPdf(),
      };
    } finally {
      img.free();
    }
  } finally {
    doc.free();
  }
}

function pixelsEqual(a, b) {
  if (a.length !== b.length) return false;
  for (let i = 0; i < a.length; i += 1) {
    if (a[i] !== b[i]) return false;
  }
  return true;
}

describe("@f-office/core redlining, comments, and markupMode", () => {
  let carlito;

  beforeAll(async () => {
    await init();
    carlito = new Uint8Array(
      readFileSync(path.join(repoDir, "tests", "fonts", "Carlito-Regular.ttf")),
    );
  });

  it("supports tracked applyEdits, multi-round comments, accept/reject, and all 4 markup modes", () => {
    const v1 = makeDocx([
      "Payment shall be made within 30 days of invoice receipt.",
      "Governing law shall be the State of New York.",
    ]);

    // Round 1: tracked replacement + root comment
    const round1 = applyEdits(
      v1,
      [
        { op: "replace", at: "p1", text: "30 days", value: "45 business days" },
        {
          op: "add",
          at: "p2",
          text: "New York",
          comment: { author: "Alice", initials: "AL", value: "Prefer Delaware?" },
        },
      ],
      {
        trackChanges: {
          author: "Alice",
          date: "2026-12-07T09:00:00Z",
          enableInSettings: true,
        },
      },
    );
    expect(round1.docx.byteLength).toBeGreaterThan(0);

    // Round 2: reply to comment, resolve thread, then reopen
    const round2 = applyEdits(round1.docx, [
      {
        op: "add",
        at: "comment:0",
        comment: { author: "Bob", initials: "BO", value: "Agreed, let us keep NY." },
      },
      { op: "replace", at: "comment:0", resolved: true },
    ]);

    const renderer = new Renderer();
    try {
      renderer.addFont(carlito);

      const noMarkup = pagePixels(renderer, round2.docx, "no-markup");
      const simpleMarkup = pagePixels(renderer, round2.docx, "simple-markup");
      const allMarkup = pagePixels(renderer, round2.docx, "all-markup");
      const original = pagePixels(renderer, round2.docx, "original");

      // Revisions & comments inspection
      expect(allMarkup.revisions.length).toBe(2);
      expect(allMarkup.revisions.map((r) => r.kind).sort()).toEqual([
        "delete",
        "insert",
      ]);
      expect(allMarkup.revisions[0].author).toBe("Alice");
      expect(allMarkup.revisions[0].boxes.length).toBeGreaterThan(0);

      expect(allMarkup.comments.length).toBe(2);
      const rootComment = allMarkup.comments.find((c) => c.parentId === null);
      const replyComment = allMarkup.comments.find((c) => c.parentId !== null);
      expect(rootComment).toBeDefined();
      expect(replyComment).toBeDefined();
      expect(rootComment.resolved).toBe(true);
      expect(replyComment.parentId).toBe(rootComment.id);
      expect(rootComment.anchorText).toBe("New York");

      // Distinct visual output across the 4 markup modes
      expect(pixelsEqual(noMarkup.pixels, simpleMarkup.pixels)).toBe(false);
      expect(pixelsEqual(noMarkup.pixels, allMarkup.pixels)).toBe(false);
      expect(pixelsEqual(noMarkup.pixels, original.pixels)).toBe(false);

      // exportPdf() respects active markup mode
      expect(Buffer.from(allMarkup.pdf.subarray(0, 5)).toString("ascii")).toBe(
        "%PDF-",
      );
      expect(Buffer.from(noMarkup.pdf.subarray(0, 5)).toString("ascii")).toBe(
        "%PDF-",
      );
      expect(pixelsEqual(allMarkup.pdf, noMarkup.pdf)).toBe(false);

      // Accept All removes all revisions/comments cleanly; accepted all-markup === accepted no-markup
      // and matches direct edit pixels identically.
      const accepted = applyEdits(round2.docx, [
        { op: "accept", at: "revisions" },
        { op: "remove", at: "comment:0" },
      ]);
      const direct = applyEdits(v1, [
        { op: "replace", at: "p1", text: "30 days", value: "45 business days" },
      ]);
      const acceptedDoc = pagePixels(renderer, accepted.docx, "all-markup");
      const acceptedNoMarkup = pagePixels(renderer, accepted.docx, "no-markup");
      const directDoc = pagePixels(renderer, direct.docx, "no-markup");
      expect(acceptedDoc.revisions).toEqual([]);
      expect(acceptedDoc.comments).toEqual([]);
      expect(pixelsEqual(acceptedDoc.pixels, acceptedNoMarkup.pixels)).toBe(true);
      expect(pixelsEqual(acceptedNoMarkup.pixels, directDoc.pixels)).toBe(true);

      const rejected = applyEdits(round2.docx, [
        { op: "reject", at: "revisions" },
      ]);
      const rejectedDoc = pagePixels(renderer, rejected.docx, "no-markup");
      expect(rejectedDoc.revisions).toEqual([]);
      expect(pixelsEqual(rejectedDoc.pixels, original.pixels)).toBe(true);
    } finally {
      renderer.free();
    }
  });

  it("computes deterministic redline(v1, v2) with AcceptAll==v2 and RejectAll==v1 duality", () => {
    const v1 = makeDocx([
      "The vendor shall deliver goods within 15 days.",
      "Liability is capped at $100,000.",
    ]);
    const v2 = makeDocx([
      "The vendor shall deliver goods within 30 business days.",
      "Liability is capped at $250,000.",
    ]);

    const diff = redline(v1, v2, {
      author: "Legal AI",
      date: "2026-12-07T10:00:00Z",
      enableInSettings: true,
    });
    const accepted = applyEdits(diff.docx, [{ op: "accept", at: "revisions" }]);
    const rejected = applyEdits(diff.docx, [{ op: "reject", at: "revisions" }]);

    const renderer = new Renderer();
    try {
      renderer.addFont(carlito);
      const docV1 = pagePixels(renderer, v1, "no-markup");
      const docV2 = pagePixels(renderer, v2, "no-markup");
      const docRed = pagePixels(renderer, diff.docx, "all-markup");
      const docAcc = pagePixels(renderer, accepted.docx, "no-markup");
      const docRej = pagePixels(renderer, rejected.docx, "no-markup");

      expect(docRed.revisions.length).toBeGreaterThanOrEqual(4);
      expect(pixelsEqual(docAcc.pixels, docV2.pixels)).toBe(true);
      expect(pixelsEqual(docRej.pixels, docV1.pixels)).toBe(true);
    } finally {
      renderer.free();
    }
  });

  it("supports Session.setMarkupMode(), revisions(), and comments()", () => {
    const v1 = makeDocx(["Confidentiality lasts 2 years."]);
    const v2 = makeDocx(["Confidentiality lasts 5 years."]);
    const diff = redline(v1, v2, { author: "Counsel" });

    const session = new Session();
    try {
      session.addFont(carlito);
      session.setMarkupMode("all-markup");
      session.open(diff.docx, "word-win");
      const revs = JSON.parse(session.revisions());
      expect(revs.length).toBe(2);
      expect(JSON.parse(session.comments())).toEqual([]);
      session.setMarkupMode("original");
      const revsOrig = JSON.parse(session.revisions());
      expect(revsOrig.length).toBe(2);
    } finally {
      session.free();
    }
  });

  it("rejects invalid operations cleanly and avoids unbounded memory growth across repeated edits", () => {
    const v1 = makeDocx(["Term is 30 days."]);
    expect(() =>
      applyEdits(v1, [{ op: "accept", at: "revision:9999" }]),
    ).toThrow();
    expect(() =>
      applyEdits(v1, [{ op: "replace", at: "p99", text: "x", value: "y" }]),
    ).toThrow();

    const memBefore = wasmMemoryBytes();
    let current = v1;
    for (let i = 0; i < 20; i += 1) {
      const next = applyEdits(
        current,
        [{ op: "replace", at: "p1", text: `${30 + i} days`, value: `${31 + i} days` }],
        { trackChanges: { author: "Stress" } },
      );
      current = applyEdits(next.docx, [{ op: "accept", at: "revisions" }]).docx;
    }
    const memAfter = wasmMemoryBytes();
    expect(memAfter - memBefore).toBeLessThan(64 * 1024 * 1024);
  });
});
