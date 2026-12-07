#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import zlib from "node:zlib";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const distDir = path.join(root, "dist");
const outDir = path.resolve(root, "../../crates/f-office-cli/assets/app");
const checkOnly = process.argv.includes("--check");

function walkFiles(dir) {
  const out = [];
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      out.push(...walkFiles(full));
    } else {
      out.push(full);
    }
  }
  return out;
}

// Guard: packages/app must never drag WebAssembly or dictionary payloads into the CLI binary.
const emitted = walkFiles(distDir);
const forbidden = emitted.filter((f) => /\.(wasm|postcard)$/i.test(f));
if (forbidden.length > 0) {
  console.error(
    `ERROR: forbidden Wasm/dictionary payload emitted in packages/app/dist: ${forbidden.join(", ")}`,
  );
  process.exit(1);
}

const files = [
  { src: path.join(distDir, "index.html"), dst: "index.html.gz" },
  { src: path.join(distDir, "assets/app.js"), dst: "app.js.gz" },
  { src: path.join(distDir, "assets/app.css"), dst: "app.css.gz" },
  {
    src: path.resolve(root, "../docs-react/src/assets/mark.svg"),
    dst: "favicon.svg.gz",
  },
];

fs.mkdirSync(outDir, { recursive: true });
let totalGz = 0;

for (const { src, dst } of files) {
  const raw = fs.readFileSync(src);
  const gz = zlib.gzipSync(raw, { level: 9 });
  // Zero the 4-byte gzip mtime header (bytes 4..8) so output is deterministic across runs.
  gz[4] = 0;
  gz[5] = 0;
  gz[6] = 0;
  gz[7] = 0;
  // Standard Unix OS byte (3) for cross-platform determinism.
  gz[9] = 3;
  const target = path.join(outDir, dst);
  if (checkOnly) {
    if (!fs.existsSync(target) || !fs.readFileSync(target).equals(gz)) {
      console.error(`ERROR: embedded CLI asset ${dst} is out of date; run pnpm --dir packages/app sync-cli`);
      process.exit(1);
    }
  } else {
    fs.writeFileSync(target, gz);
  }
  totalGz += gz.length;
  console.log(`${checkOnly ? "verified" : "synced"} ${dst}: ${gz.length} bytes (raw ${raw.length})`);
}

console.log(`total embedded app gzipped: ${(totalGz / 1024).toFixed(1)} KiB (zero Wasm verified)`);
