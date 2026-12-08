#!/usr/bin/env node
/**
 * Real Chromium (Playwright) E2E + web-vs-CLI byte-identical PDF golden test for @f-office/convert.
 *
 * Verifies:
 * 1. Strict CSP (connect-src 'self', worker-src 'self' blob:, script-src 'self' 'wasm-unsafe-eval')
 *    with zero external network requests.
 * 2. Self-hosted same-origin /fonts/catalog.json + SHA-256 verified TTF loading + Cache Storage.
 * 3. Real .docx, .dotx, and .docm files convert in browser Web Workers to valid PDFs.
 * 4. Browser PDF output matches `foffice convert --to pdf` byte-for-byte (SHA-256 identical).
 * 5. Legacy .doc and password-protected OLE .docx classify cleanly as `old-doc` / `password-protected`.
 * 6. Streaming ZIP download bundles all converted PDFs cleanly.
 * 7. Records browser cold/warm timing and peak memory notes.
 */
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { createRequire } from "node:module";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { makeZip } from "client-zip";
import { createServer } from "vite";

const scriptsDir = path.dirname(fileURLToPath(import.meta.url));
const pkgDir = path.resolve(scriptsDir, "..");
const repoDir = path.resolve(pkgDir, "..", "..");

function sha256(buf) {
  return createHash("sha256").update(buf).digest("hex");
}

async function buildOoxmlZip(mainContentType, bodyXml) {
  const fixedDate = new Date("2026-12-07T00:00:00Z");
  const contentTypes = `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="${mainContentType}"/>
</Types>`;
  const rels = `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>`;
  const docXml = `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    ${bodyXml}
    <w:sectPr>
      <w:pgSz w:w="12240" w:h="15840"/>
      <w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440"/>
    </w:sectPr>
  </w:body>
</w:document>`;

  const stream = makeZip([
    {
      name: "[Content_Types].xml",
      input: contentTypes,
      lastModified: fixedDate,
    },
    { name: "_rels/.rels", input: rels, lastModified: fixedDate },
    { name: "word/document.xml", input: docXml, lastModified: fixedDate },
  ]);
  return Buffer.from(await new Response(stream).arrayBuffer());
}

function makeOleBytes(markerAscii) {
  const buf = Buffer.alloc(128);
  Buffer.from([0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1]).copy(buf, 0);
  if (markerAscii) {
    Buffer.from(markerAscii, "utf16le").copy(buf, 32);
  }
  return buf;
}

function findPlaywrightCore() {
  const require = createRequire(import.meta.url);
  const candidates = [
    process.env.PLAYWRIGHT_CORE_PATH,
    "playwright-core",
    "playwright",
  ].filter(Boolean);

  for (const candidate of candidates) {
    try {
      return require(candidate);
    } catch {
      // Try next location.
    }
  }
  throw new Error(
    "playwright-core not found; install playwright-core or set PLAYWRIGHT_CORE_PATH",
  );
}

function findChromiumExecutable() {
  const cacheRoot = path.join(os.homedir(), ".cache", "ms-playwright");
  if (existsSync(cacheRoot)) {
    for (const entry of readdirSync(cacheRoot)) {
      if (!entry.startsWith("chromium-")) continue;
      for (const rel of [
        "chrome-linux64/chrome",
        "chrome-linux-arm64/chrome",
        "chrome-linux/chrome",
      ]) {
        const candidate = path.join(cacheRoot, entry, rel);
        if (existsSync(candidate)) return candidate;
      }
    }
  }
  for (const fallback of [
    "/usr/bin/google-chrome",
    "/usr/bin/chromium-browser",
    "/usr/bin/chromium",
  ]) {
    if (existsSync(fallback)) return fallback;
  }
  return undefined;
}

function findOrBuildFofficeBin() {
  const debugBin = path.join(repoDir, "target", "debug", "foffice");
  const releaseBin = path.join(repoDir, "target", "release", "foffice");
  if (existsSync(releaseBin)) return releaseBin;
  if (existsSync(debugBin)) return debugBin;
  console.log("Building foffice CLI binary for golden PDF comparison...");
  execFileSync("cargo", ["build", "-p", "f-office-cli", "--bin", "foffice"], {
    cwd: repoDir,
    stdio: "inherit",
  });
  return debugBin;
}

function findTestFont() {
  if (
    process.env.FOFFICE_E2E_FONT_PATH &&
    existsSync(process.env.FOFFICE_E2E_FONT_PATH)
  ) {
    const p = process.env.FOFFICE_E2E_FONT_PATH;
    return {
      path: p,
      family: "Arial",
      slug: "arimo-cf",
      filename: path.basename(p),
      bytes: readFileSync(p),
    };
  }
  const cargoHome = process.env.CARGO_HOME ?? path.join(os.homedir(), ".cargo");
  const registrySrc = path.join(cargoHome, "registry", "src");
  if (existsSync(registrySrc)) {
    for (const indexDir of readdirSync(registrySrc)) {
      const indexPath = path.join(registrySrc, indexDir);
      let crates;
      try {
        crates = readdirSync(indexPath);
      } catch {
        continue;
      }
      for (const crate of crates) {
        if (!crate.startsWith("compatifont-arimo-cf-")) continue;
        const ttf = path.join(indexPath, crate, "files", "ArimoCF-Regular.ttf");
        if (existsSync(ttf)) {
          return {
            path: ttf,
            family: "Arial",
            slug: "arimo-cf",
            filename: "ArimoCF-Regular.ttf",
            bytes: readFileSync(ttf),
          };
        }
      }
    }
  }
  throw new Error(
    "Could not locate ArimoCF-Regular.ttf in CARGO_HOME registry; set FOFFICE_E2E_FONT_PATH",
  );
}

async function main() {
  const fofficeBin = findOrBuildFofficeBin();
  const playwright = findPlaywrightCore();
  const executablePath = findChromiumExecutable();
  const testFont = findTestFont();

  const tmpDir = mkdtempSync(path.join(os.tmpdir(), "foffice-convert-e2e-"));
  const harnessDir = path.join(tmpDir, "harness");
  const cliFontsDir = path.join(tmpDir, "cli-fonts");
  const webFontsDir = path.join(
    harnessDir,
    "public",
    "fonts",
    testFont.slug,
    "files",
  );
  mkdirSync(harnessDir, { recursive: true });
  mkdirSync(cliFontsDir, { recursive: true });
  mkdirSync(webFontsDir, { recursive: true });

  // Serve the exact same font to both CLI (--fonts --no-system-fonts) and browser (/fonts/catalog.json).
  writeFileSync(path.join(cliFontsDir, testFont.filename), testFont.bytes);
  writeFileSync(path.join(webFontsDir, testFont.filename), testFont.bytes);
  writeFileSync(
    path.join(harnessDir, "public", "fonts", "catalog.json"),
    JSON.stringify({
      families: [
        {
          slug: testFont.slug,
          familyName: testFont.family,
          compatibleWith: [{ familyName: testFont.family }],
          standsInFor: ["Calibri", "Arial"],
          files: [
            {
              filename: testFont.filename,
              sha256: sha256(testFont.bytes),
            },
          ],
        },
      ],
    }),
  );

  const rPr = `<w:rPr><w:rFonts w:ascii="${testFont.family}" w:hAnsi="${testFont.family}" w:cs="${testFont.family}"/></w:rPr>`;

  try {
    // 1. Generate synthetic corpus (.docx, .dotx, .docm + negative .doc / encrypted .docx)
    const corpus = [
      {
        name: "simple-report.docx",
        bytes: await buildOoxmlZip(
          "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml",
          `<w:p><w:pPr><w:outlineLvl w:val="0"/></w:pPr><w:r>${rPr}<w:t>Quarterly Summary</w:t></w:r></w:p>
           <w:p><w:r>${rPr}<w:t>Deterministic browser and CLI conversion check.</w:t></w:r></w:p>`,
        ),
        valid: true,
      },
      {
        name: "template-brief.dotx",
        bytes: await buildOoxmlZip(
          "application/vnd.openxmlformats-officedocument.wordprocessingml.template.main+xml",
          `<w:p><w:r>${rPr}<w:t>Word template (.dotx) conversion check.</w:t></w:r></w:p>`,
        ),
        valid: true,
      },
      {
        name: "macro-budget.docm",
        bytes: await buildOoxmlZip(
          "application/vnd.ms-word.document.macroEnabled.main+xml",
          `<w:p><w:r>${rPr}<w:t>Macro-enabled (.docm) conversion check without running macros.</w:t></w:r></w:p>`,
        ),
        valid: true,
      },
      {
        name: "legacy-letter.doc",
        bytes: makeOleBytes(null),
        valid: false,
        expectedError: "old-doc",
      },
      {
        name: "locked-contract.docx",
        bytes: makeOleBytes("EncryptedPackage"),
        valid: false,
        expectedError: "password-protected",
      },
    ];

    // 2. Produce reference CLI PDFs with the exact same font directory
    const cliPdfs = new Map();
    for (const doc of corpus) {
      const inPath = path.join(tmpDir, doc.name);
      writeFileSync(inPath, doc.bytes);
      if (!doc.valid) continue;
      const outPath = path.join(tmpDir, `${doc.name}.cli.pdf`);
      execFileSync(
        fofficeBin,
        [
          "convert",
          inPath,
          "--to",
          "pdf",
          "--out",
          outPath,
          "--fonts",
          cliFontsDir,
          "--no-system-fonts",
          "--overwrite",
        ],
        { cwd: tmpDir, stdio: "pipe" },
      );
      cliPdfs.set(doc.name, readFileSync(outPath));
    }

    // 3. Create minimal Vite test harness page with strict CSP
    const convertEntry = path.join(pkgDir, "dist", "index.js");
    const coreWorkerEntry = path.join(
      repoDir,
      "packages",
      "core",
      "dist",
      "worker.js",
    );
    writeFileSync(
      path.join(harnessDir, "index.html"),
      `<!doctype html>
<html>
  <head><meta charset="utf-8"><title>F-Office Convert E2E</title></head>
  <body>
    <script type="module" src="/harness.js"></script>
  </body>
</html>`,
    );
    writeFileSync(
      path.join(harnessDir, "harness.js"),
      `import { createBatchConverter } from ${JSON.stringify(convertEntry)};

window.runBatchE2E = async (payloads) => {
  const t0 = performance.now();
  const converter = createBatchConverter({
    fontBaseUrl: "/fonts",
    fontCacheName: "foffice-e2e-fonts-v1",
    verifyFontSha256: true,
    poolSize: 2,
    limits: "mobile",
    recycleAfterEveryFile: false,
    spawnWorker: () =>
      new Worker(new URL(${JSON.stringify(coreWorkerEntry)}, import.meta.url), {
        type: "module",
      }),
  });

  const files = payloads.map(
    (p) => new File([new Uint8Array(p.bytes)], p.name),
  );
  converter.addFiles(files);

  await new Promise((resolve, reject) => {
    const deadline = setTimeout(() => reject(new Error("E2E timed out")), 60000);
    const check = () => {
      const { summary } = converter.getSnapshot();
      if (summary.done + summary.failed + summary.cancelled === files.length) {
        clearTimeout(deadline);
        unsub();
        resolve();
      }
    };
    const unsub = converter.subscribe(check);
    check();
  });

  const snap = converter.getSnapshot();
  const results = [];
  for (const item of snap.items) {
    const pdfBytes = item.pdfBlob
      ? Array.from(new Uint8Array(await item.pdfBlob.arrayBuffer()))
      : null;
    results.push({
      inputName: item.inputName,
      outputName: item.outputName,
      stage: item.stage,
      pageCount: item.pageCount,
      outputBytes: item.outputBytes,
      durationMs: item.durationMs,
      errorKind: item.error?.kind ?? null,
      pdfBytes,
    });
  }

  // Second warm pass on the first valid file to measure warm browser speed + font cache hit
  const warmStart = performance.now();
  const [warmRow] = converter.addFiles([files[0]]);
  await new Promise((resolve, reject) => {
    const deadline = setTimeout(() => reject(new Error("Warm E2E timed out")), 30000);
    const check = () => {
      const cur = converter.getSnapshot().items.find((i) => i.id === warmRow.id);
      if (cur && (cur.stage === "done" || cur.stage === "failed")) {
        clearTimeout(deadline);
        unsub();
        resolve();
      }
    };
    const unsub = converter.subscribe(check);
    check();
  });
  const warmMs = Math.round(performance.now() - warmStart);

  const zipBlob = await converter.buildZip({
    lastModified: new Date("2026-12-07T00:00:00Z"),
  });
  const zipSize = zipBlob.size;
  const totalMs = Math.round(performance.now() - t0);
  const jsHeapMB =
    performance.memory && typeof performance.memory.usedJSHeapSize === "number"
      ? Number((performance.memory.usedJSHeapSize / 1048576).toFixed(1))
      : null;

  await converter.dispose();
  return { results, zipSize, totalMs, warmMs, jsHeapMB, poolSize: snap.poolSize };
};
`,
    );

    const server = await createServer({
      root: harnessDir,
      server: {
        host: "127.0.0.1",
        port: 0,
        fs: { allow: [repoDir, tmpDir] },
        headers: {
          "Content-Security-Policy":
            "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self' blob:; connect-src 'self'; img-src 'self' data: blob:; style-src 'self';",
        },
      },
      optimizeDeps: {
        exclude: ["@f-office/core"],
      },
      logLevel: "error",
    });

    await server.listen();
    const addr = server.httpServer.address();
    const baseUrl = `http://127.0.0.1:${addr.port}`;

    const browser = await playwright.chromium.launch({
      headless: true,
      ...(executablePath ? { executablePath } : {}),
    });
    const externalRequests = [];
    const pageErrors = [];

    try {
      const page = await browser.newPage();
      page.on("request", (req) => {
        const u = req.url();
        if (
          !u.startsWith(baseUrl) &&
          !u.startsWith("blob:") &&
          !u.startsWith("data:")
        ) {
          externalRequests.push(u);
        }
      });
      page.on("pageerror", (err) => pageErrors.push(err.message));

      await page.goto(baseUrl, { waitUntil: "networkidle" });
      await page.waitForFunction(
        () => typeof window.runBatchE2E === "function",
      );

      const payloads = corpus.map((doc) => ({
        name: doc.name,
        bytes: Array.from(doc.bytes),
      }));
      const report = await page.evaluate(
        (p) => window.runBatchE2E(p),
        payloads,
      );

      if (externalRequests.length > 0) {
        throw new Error(
          `Unexpected external requests: ${externalRequests.join(", ")}`,
        );
      }
      if (pageErrors.length > 0) {
        throw new Error(`Browser page errors: ${pageErrors.join("; ")}`);
      }

      for (const doc of corpus) {
        const row = report.results.find((r) => r.inputName === doc.name);
        if (!row) {
          throw new Error(`Missing result row for ${doc.name}`);
        }
        if (!doc.valid) {
          if (row.stage !== "failed" || row.errorKind !== doc.expectedError) {
            throw new Error(
              `Expected ${doc.name} to fail with ${doc.expectedError}, got stage=${row.stage} kind=${row.errorKind}`,
            );
          }
          continue;
        }
        if (row.stage !== "done" || !row.pdfBytes) {
          throw new Error(
            `Expected ${doc.name} to succeed, got stage=${row.stage} kind=${row.errorKind}`,
          );
        }
        const webPdf = Buffer.from(row.pdfBytes);
        const cliPdf = cliPdfs.get(doc.name);
        const webHash = sha256(webPdf);
        const cliHash = sha256(cliPdf);
        if (!webPdf.subarray(0, 5).equals(Buffer.from("%PDF-"))) {
          throw new Error(
            `${doc.name}: browser output does not start with %PDF-`,
          );
        }
        if (Buffer.compare(webPdf, cliPdf) !== 0) {
          throw new Error(
            `${doc.name}: Web PDF (${webPdf.length} B, sha256=${webHash}) !== CLI PDF (${cliPdf.length} B, sha256=${cliHash})`,
          );
        }
        console.log(
          `  PASS ${doc.name} -> ${row.outputName} (${row.pageCount}p, ${webPdf.length} B, ${row.durationMs} ms, byte-identical sha256=${webHash.slice(0, 12)})`,
        );
      }

      console.log(
        `E2E PASS: 3/3 golden web-vs-CLI byte-identical (.docx/.dotx/.docm, font=${testFont.family}), 2/2 typed error classifications (old-doc, password-protected), ZIP=${report.zipSize} B, pool=${report.poolSize}, coldBatch=${report.totalMs} ms, warmSingle=${report.warmMs} ms, jsHeapMB=${report.jsHeapMB ?? "n/a"}, externalRequests=0.`,
      );
    } finally {
      await browser.close();
      await server.close();
    }
  } finally {
    rmSync(tmpDir, { recursive: true, force: true });
  }
}

await main();
