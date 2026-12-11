#!/usr/bin/env node
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readdirSync, statSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const scriptsDir = path.dirname(fileURLToPath(import.meta.url));
const pkgDir = path.resolve(scriptsDir, "..");
const repoDir = path.resolve(pkgDir, "..", "..");
const distWasmDir = path.join(pkgDir, "dist", "wasm");

function run(cmd, args, opts = {}) {
  execFileSync(cmd, args, { stdio: "inherit", cwd: repoDir, ...opts });
}

function findWasmOpt(targetDir) {
  try {
    execFileSync("wasm-opt", ["--version"], { stdio: "ignore" });
    return "wasm-opt";
  } catch {
    // Fall back to cached Binaryen under target/tools/binaryen-*/bin/wasm-opt.
  }
  const toolsDir = path.join(targetDir, "tools");
  if (!existsSync(toolsDir)) return null;
  for (const entry of readdirSync(toolsDir)) {
    if (!entry.startsWith("binaryen-")) continue;
    const candidate = path.join(toolsDir, entry, "bin", "wasm-opt");
    if (existsSync(candidate)) return candidate;
  }
  return null;
}

mkdirSync(distWasmDir, { recursive: true });

// Use wasm-release when defined in Cargo.toml, otherwise fall back to release.
const useWasmRelease = process.env.F_OFFICE_WASM_PROFILE !== "release";
const profile = useWasmRelease ? "wasm-release" : "release";
const rustflags = [process.env.RUSTFLAGS, "-C target-feature=+simd128"]
  .filter(Boolean)
  .join(" ");

console.log(`Building f-office-wasm (profile=${profile})...`);
try {
  run(
    "cargo",
    [
      "build",
      "--profile",
      profile,
      "--target",
      "wasm32-unknown-unknown",
      "-p",
      "f-office-wasm",
    ],
    { env: { ...process.env, RUSTFLAGS: rustflags } },
  );
} catch (err) {
  if (profile === "wasm-release") {
    console.warn("Falling back to --release profile (wasm-release not defined in workspace Cargo.toml).");
    run(
      "cargo",
      [
        "build",
        "--release",
        "--target",
        "wasm32-unknown-unknown",
        "-p",
        "f-office-wasm",
      ],
      { env: { ...process.env, RUSTFLAGS: rustflags } },
    );
  } else {
    throw err;
  }
}

const targetDir = process.env.CARGO_TARGET_DIR
  ? path.resolve(repoDir, process.env.CARGO_TARGET_DIR)
  : path.join(repoDir, "target");
const rawWasm = path.join(
  targetDir,
  "wasm32-unknown-unknown",
  profile,
  "f_office_wasm.wasm",
);
const fallbackWasm = path.join(
  targetDir,
  "wasm32-unknown-unknown",
  "release",
  "f_office_wasm.wasm",
);
const builtWasm = (() => {
  try {
    statSync(rawWasm);
    return rawWasm;
  } catch {
    return fallbackWasm;
  }
})();

console.log("Running wasm-bindgen...");
run("wasm-bindgen", [
  "--target",
  "web",
  "--out-dir",
  distWasmDir,
  "--out-name",
  "f_office_wasm",
  builtWasm,
]);

const bgWasm = path.join(distWasmDir, "f_office_wasm_bg.wasm");
const beforeBytes = statSync(bgWasm).size;

const wasmOpt = findWasmOpt(targetDir);
if (wasmOpt) {
  console.log(`Optimizing WASM with ${wasmOpt} -Oz...`);
  run(wasmOpt, [
    "-Oz",
    "--enable-simd",
    "--enable-bulk-memory",
    "--enable-nontrapping-float-to-int",
    "--enable-sign-ext",
    "--enable-mutable-globals",
    "--enable-reference-types",
    "--enable-multivalue",
    "--strip-debug",
    "--strip-producers",
    bgWasm,
    "-o",
    bgWasm,
  ]);
  const afterBytes = statSync(bgWasm).size;
  console.log(
    `WASM size: ${(beforeBytes / 1048576).toFixed(2)} MiB -> ${(afterBytes / 1048576).toFixed(2)} MiB`,
  );
} else {
  console.warn(
    `wasm-opt not found; leaving unoptimized WASM (${(beforeBytes / 1048576).toFixed(2)} MiB).`,
  );
}

console.log("Compiling TypeScript wrapper...");
run("npx", ["tsc", "-p", path.join(pkgDir, "tsconfig.json")], { cwd: pkgDir });

// The instructions and the tool list of `foffice mcp`, whose base tools `callTool` runs.
copyFileSync(
  path.join(repoDir, "docs", "surface", "foffice-mcp.json"),
  path.join(pkgDir, "dist", "foffice-mcp.json"),
);

for (const name of ["LICENSE", "NOTICE"]) {
  const src = path.join(repoDir, name);
  if (existsSync(src)) {
    copyFileSync(src, path.join(pkgDir, name));
  }
}

console.log("Build complete.");
