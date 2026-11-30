#!/usr/bin/env node
import assert from "node:assert/strict";
import { existsSync, mkdirSync, readFileSync, symlinkSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { deflateRawSync } from "node:zlib";

const scriptsDir = path.dirname(fileURLToPath(import.meta.url));
const pkgDir = path.resolve(scriptsDir, "..");
const repoDir = path.resolve(pkgDir, "..", "..");

// Link workspace @f-office/core into packages/docs/node_modules for local ESM resolution.
const scopeDir = path.join(pkgDir, "node_modules", "@f-office");
const coreLink = path.join(scopeDir, "core");
if (!existsSync(coreLink)) {
  mkdirSync(scopeDir, { recursive: true });
  symlinkSync(path.join(repoDir, "packages", "core"), coreLink, "dir");
}

const docsMod = await import(path.join(pkgDir, "dist", "index.js"));
const coreMod = await import(path.join(repoDir, "packages", "core", "dist", "node.js"));

const {
  FOfficeDocs,
  createFOfficeDocs,
  DOCS_TAG_NAME,
  FOfficeDocsElement,
  defineFOfficeDocsElement,
  computePageLayout,
  computeFitZoom,
  computeVisiblePages,
  computeCurrentPage,
  computeVisibleTiles,
  computeScrollTarget,
  groupHighlightsByPage,
  resolveHighlightColor,
  mountHighlightsLayer,
  LruTileCache,
  FontCache,
  openWithOnDemandFonts,
} = docsMod;

assert.equal(DOCS_TAG_NAME, "f-office-docs");
assert.equal(typeof FOfficeDocs, "function");
assert.equal(typeof createFOfficeDocs, "function");
assert.equal(typeof FOfficeDocsElement, "function");
assert.equal(typeof defineFOfficeDocsElement, "function");

// 1. Virtualized layout, fit zoom, binary-search visible page window, and tiled regions.
const pageSizes = Array.from({ length: 100 }, () => ({ width: 612, height: 792 }));
const fitW = computeFitZoom(pageSizes[0], 1000, 800, "fit-width", 16, 0.25, 4.0);
assert.ok(fitW > 1.0 && fitW < 1.3, `unexpected fit-width zoom: ${fitW}`);
const fitP = computeFitZoom(pageSizes[0], 1000, 800, "fit-page", 16, 0.25, 4.0);
assert.ok(fitP < fitW, "fit-page should be smaller than fit-width on landscape viewport");

const layout = computePageLayout(pageSizes, 1.0, 16, 16, 1000);
assert.equal(layout.pages.length, 100);
assert.ok(layout.totalHeight > 100_000);

const visTop = computeVisiblePages(layout, 0, 800, 200);
assert.deepEqual(visTop, { first: 0, last: 0 });

const midScroll = layout.pages[50].top;
const visMid = computeVisiblePages(layout, midScroll, 800, 200);
assert.ok(visMid.first <= 50 && visMid.last >= 50);
assert.equal(computeCurrentPage(layout, midScroll, 800), 50);

const page50 = layout.pages[50];
const tiles = computeVisibleTiles(
  page50,
  1.0,
  2.0,
  512,
  page50.top,
  page50.top + 400,
  page50.left,
  page50.left + page50.width,
);
assert.ok(tiles.length >= 4, `expected multiple HiDPI tiles, got ${tiles.length}`);
for (const tile of tiles) {
  assert.equal(tile.dpi, 192);
  assert.ok(tile.region.width > 0 && tile.region.width <= 512);
  assert.ok(tile.region.height > 0 && tile.region.height <= 512);
}

// 2. Bounded LRU tile cache eviction.
const evicted = [];
const lru = new LruTileCache(2, (k) => evicted.push(k));
lru.set("a", 1);
lru.set("b", 2);
assert.equal(lru.get("a"), 1); // touch "a" so "b" is oldest
lru.set("c", 3);
assert.deepEqual(evicted, ["b"]);
assert.equal(lru.size, 2);
lru.clear();
assert.equal(lru.size, 0);

// 3. End-to-end on-demand font loading + worker replay using real @f-office/core.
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
    '<?xml version="1.0" encoding="UTF-8"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/><w:sz w:val="32"/></w:rPr><w:t>Hello Viewer</w:t></w:r></w:p></w:body></w:document>',
  ],
]);

await coreMod.init();
const carlitoBytes = new Uint8Array(
  readFileSync(path.join(repoDir, "tests", "fonts", "Carlito-Regular.ttf")),
);

// In-process mock of WorkerRendererClient backed by real @f-office/core.
function makeLocalClient() {
  const renderer = new coreMod.Renderer();
  const docs = new Map();
  let nextId = 1;
  return {
    async init() {},
    async targets() { return coreMod.Renderer.targets(); },
    async fontsNeeded(docx, target) { return coreMod.Renderer.fontsNeeded(docx, target); },
    async fontsNeededFile() { return []; },
    async fontsNeededOpfs() { return []; },
    async addFont(data) { return renderer.addFont(data); },
    async addArtPictures(data) { return renderer.addArtPictures(data); },
    async openDocx(docx, opts) {
      const doc = renderer.openDocx(docx, opts);
      const id = nextId++;
      docs.set(id, doc);
      return {
        id,
        pageCount: doc.pageCount(),
        pageSizes: doc.pageSizes(),
        outline: doc.outline(),
        warnings: doc.warnings(),
        fontNeeds: doc.fontNeeds(),
      };
    },
    async openDocxFile() { throw new Error("unused"); },
    async openDocxOpfs() { throw new Error("unused"); },
    async renderPage(id, p, dpi) {
      const img = docs.get(id).renderPage(p, dpi);
      try { return { width: img.width, height: img.height, pixels: img.pixels, warnings: img.warnings() }; }
      finally { img.free(); }
    },
    async renderRegion(id, p, region, dpi) {
      const img = docs.get(id).renderRegion(p, region, dpi);
      try { return { width: img.width, height: img.height, pixels: img.pixels, warnings: img.warnings() }; }
      finally { img.free(); }
    },
    async writePdf(id) { return docs.get(id).writePdf(); },
    async writePdfBlob(id) {
      const chunks = [];
      docs.get(id).writePdfTo((c) => chunks.push(new Uint8Array(c)));
      return new Blob(chunks, { type: "application/pdf" });
    },
    async textRuns(id, p) { return docs.get(id).textRuns(p); },
    async search(id, query, opts) { return docs.get(id).search(query, opts); },
    async memoryBytes() { return coreMod.wasmMemoryBytes(); },
    async closeDocx(id) { docs.get(id)?.free(); docs.delete(id); },
    async dispose() {
      for (const d of docs.values()) d.free();
      docs.clear();
      renderer.free();
    },
  };
}

const fontCache = new FontCache();
const client = makeLocalClient();
try {
  const { info, newlyLoaded } = await openWithOnDemandFonts(
    client,
    sampleDocx,
    fontCache,
    async (family) =>
      family.toLowerCase() === "carlito" || family.toLowerCase() === "calibri"
        ? carlitoBytes
        : null,
    { target: "word-win", limits: "mobile" },
  );
  assert.equal(info.pageCount, 1);
  assert.ok(newlyLoaded.length >= 1, "expected on-demand font fetch");

  // Render a tile from the opened document and stream PDF Blob.
  const tileImg = await client.renderRegion(
    info.id,
    0,
    { x: 0, y: 0, width: 128, height: 128 },
    96,
  );
  assert.equal(tileImg.width, 128);
  assert.equal(tileImg.height, 128);

  // Verify worker-backed whole-document search, scrollTo target math, and lazy highlights grouping.
  const searchHits = await client.search(info.id, "viewer");
  assert.equal(searchHits.length, 1);
  assert.equal(searchHits[0].page, 0);
  assert.ok(searchHits[0].snippet.includes("Hello Viewer"));
  assert.equal(searchHits[0].rects.length, 1);

  const grouped = groupHighlightsByPage([
    { id: "hit-0", page: 0, rects: searchHits[0].rects, kind: "active" },
    { id: "note-1", page: 5, rects: [{ left: 72, top: 72, width: 100, height: 14 }], kind: "note" },
    { id: "empty", page: 2, rects: [] },
  ]);
  assert.equal(grouped.size, 2);
  assert.equal(grouped.get(0)?.length, 1);
  assert.equal(grouped.get(5)?.length, 1);
  assert.equal(grouped.has(2), false);
  assert.ok(resolveHighlightColor({ page: 0, rects: [], kind: "active" }).includes("249"));
  assert.equal(
    resolveHighlightColor({ page: 0, rects: [], color: "rgba(1,2,3,0.5)" }),
    "rgba(1,2,3,0.5)",
  );

  const target = computeScrollTarget(
    layout.pages[50],
    { left: 72, top: 144, width: 80, height: 16 },
    { scrollTop: 0, scrollLeft: 0, width: 1000, height: 800 },
    16,
    "center",
  );
  assert.ok(target.top > layout.pages[50].top - 400 && target.top < layout.pages[50].top + 400);

  // Verify mountHighlightsLayer renders scaled highlight divs into a minimal mock DOM layer.
  const children = [];
  const mockLayer = {
    ownerDocument: {
      createElement(tag) {
        return { tag, dataset: {}, style: {} };
      },
    },
    replaceChildren() {
      children.length = 0;
    },
    appendChild(el) {
      children.push(el);
    },
  };
  mountHighlightsLayer(mockLayer, grouped.get(0), layout.pages[0]);
  assert.equal(children.length, 1);
  assert.equal(children[0].dataset.highlightKind, "active");
  assert.equal(children[0].dataset.highlightId, "hit-0");
  assert.equal(children[0].style.pointerEvents, "none");

  const pdfBlob = await client.writePdfBlob(info.id);
  const pdfHead = new TextDecoder().decode(
    new Uint8Array(await pdfBlob.slice(0, 5).arrayBuffer()),
  );
  assert.equal(pdfHead, "%PDF-");

  // Verify FontCache replay into a fresh recycled worker.
  const fresh = makeLocalClient();
  try {
    await fontCache.replayInto(fresh);
    const reopened = await fresh.openDocx(sampleDocx, { target: "word-win" });
    assert.equal(reopened.pageCount, 1);
    await fresh.closeDocx(reopened.id);
  } finally {
    await fresh.dispose();
  }
} finally {
  await client.dispose();
}

console.log("@f-office/docs Node smoke test passed.");
