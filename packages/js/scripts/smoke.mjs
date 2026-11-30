#!/usr/bin/env node
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { deflateRawSync } from "node:zlib";

const scriptsDir = path.dirname(fileURLToPath(import.meta.url));
const pkgDir = path.resolve(scriptsDir, "..");
const repoDir = path.resolve(pkgDir, "..", "..");

const { init, Renderer, createMemorySource, wasmMemoryBytes } = await import(
  path.join(pkgDir, "dist", "index.js")
);

function crc32(buf) {
  let c = 0xffffffff;
  for (const byte of buf) {
    c ^= byte;
    for (let k = 0; k < 8; k++) {
      c = (c >>> 1) ^ (c & 1 ? 0xedb88320 : 0);
    }
  }
  return (c ^ 0xffffffff) >>> 0;
}

function makeZip(entries) {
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

const sampleDocx = makeZip([
  [
    "[Content_Types].xml",
    '<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>',
  ],
  [
    "_rels/.rels",
    '<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>',
  ],
  [
    "word/document.xml",
    '<?xml version="1.0" encoding="UTF-8"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/><w:sz w:val="48"/></w:rPr><w:t>Hello F-Office</w:t></w:r></w:p></w:body></w:document>',
  ],
]);

await init();
assert.ok(wasmMemoryBytes() > 0, "expected wasmMemoryBytes() > 0 after init()");
const targets = Renderer.targets();
assert.deepEqual(targets, ["word-win"], `expected only stable target word-win, got ${targets}`);

const needs = Renderer.fontsNeeded(sampleDocx, "word-win");
assert.ok(needs.length >= 1, "expected at least one font need");

const renderer = new Renderer();
try {
  const carlito = readFileSync(path.join(repoDir, "tests", "fonts", "Carlito-Regular.ttf"));
  assert.equal(renderer.addFont(new Uint8Array(carlito)), 1);

  const doc = renderer.openDocx(sampleDocx, { target: "word-win", limits: "mobile" });
  try {
    assert.equal(doc.pageCount(), 1);
    assert.equal(doc.pageSizes().length, 1);
    const page = doc.renderPage(0, 72);
    try {
      assert.ok(page.width > 0 && page.height > 0);
      assert.equal(page.pixels.length, page.width * page.height * 4);
    } finally {
      page.free();
    }
    const tile = doc.renderRegion(0, { x: 16, y: 16, width: 64, height: 64 }, 72);
    try {
      assert.equal(tile.width, 64);
      assert.equal(tile.height, 64);
      assert.equal(tile.pixels.length, 64 * 64 * 4);
    } finally {
      tile.free();
    }
    const pdf = doc.writePdf();
    assert.equal(Buffer.from(pdf.subarray(0, 5)).toString("ascii"), "%PDF-");

    // Verify streaming writePdfTo matches writePdf byte-for-byte.
    const streamedChunks = [];
    const pdfWarnings = doc.writePdfTo((chunk) => {
      streamedChunks.push(Buffer.from(chunk));
    });
    assert.deepEqual(pdfWarnings, []);
    assert.ok(streamedChunks.length >= 1, "expected at least one PDF chunk");
    const streamedPdf = Buffer.concat(streamedChunks);
    assert.deepEqual(streamedPdf, Buffer.from(pdf));
  } finally {
    doc.free();
  }

  // Verify zero-copy random-access ByteSource path (fontsNeededSource + openDocxSource).
  let readCalls = 0;
  const memSource = createMemorySource(sampleDocx);
  const countingSource = {
    byteLength: memSource.byteLength,
    readAt(offset, length) {
      readCalls += 1;
      return memSource.readAt(offset, length);
    },
  };
  const sourceNeeds = Renderer.fontsNeededSource(countingSource, "word-win");
  assert.deepEqual(sourceNeeds, needs);
  assert.ok(readCalls > 0, "expected random-access readAt calls");

  const docFromSource = renderer.openDocxSource(countingSource, {
    target: "word-win",
    limits: "mobile",
  });
  try {
    assert.equal(docFromSource.pageCount(), 1);
    const pdfFromSource = docFromSource.writePdf();
    assert.equal(
      Buffer.from(pdfFromSource.subarray(0, 5)).toString("ascii"),
      "%PDF-",
    );
  } finally {
    docFromSource.free();
  }
} finally {
  renderer.free();
}

console.log(`@f-office/wasm Node smoke test passed (wasmMemoryBytes=${wasmMemoryBytes()}).`);
