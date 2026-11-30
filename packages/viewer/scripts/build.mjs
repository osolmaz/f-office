#!/usr/bin/env node
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, rmSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const scriptsDir = path.dirname(fileURLToPath(import.meta.url));
const pkgDir = path.resolve(scriptsDir, "..");
const repoDir = path.resolve(pkgDir, "..", "..");
const distDir = path.join(pkgDir, "dist");

rmSync(distDir, { recursive: true, force: true });

for (const name of ["LICENSE", "NOTICE"]) {
  const src = path.join(repoDir, name);
  if (existsSync(src)) {
    copyFileSync(src, path.join(pkgDir, name));
  }
}

const tscCandidates = [
  path.join(pkgDir, "node_modules", ".bin", "tsc"),
  path.join(repoDir, "packages", "js", "node_modules", ".bin", "tsc"),
];
const tscBin = tscCandidates.find((p) => existsSync(p)) ?? "tsc";

console.log("Compiling @f-office/viewer TypeScript...");
execFileSync(tscBin, ["-p", path.join(pkgDir, "tsconfig.json")], {
  cwd: pkgDir,
  stdio: "inherit",
});

console.log("Build complete.");
