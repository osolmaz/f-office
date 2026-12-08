#!/usr/bin/env node
import { execFileSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  rmSync,
  symlinkSync,
} from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const scriptsDir = path.dirname(fileURLToPath(import.meta.url));
const pkgDir = path.resolve(scriptsDir, "..");
const repoDir = path.resolve(pkgDir, "..", "..");
const distDir = path.join(pkgDir, "dist");

// Link workspace @f-office/core locally when running outside npm registry install.
const scopeDir = path.join(pkgDir, "node_modules", "@f-office");
mkdirSync(scopeDir, { recursive: true });
const coreLink = path.join(scopeDir, "core");
const coreTarget = path.join(repoDir, "packages", "core");
if (!existsSync(coreLink) && existsSync(coreTarget)) {
  symlinkSync(coreTarget, coreLink, "dir");
}

rmSync(distDir, { recursive: true, force: true });

for (const name of ["LICENSE", "NOTICE"]) {
  const src = path.join(repoDir, name);
  if (existsSync(src)) {
    copyFileSync(src, path.join(pkgDir, name));
  }
}

const bin = (name) => {
  const local = path.join(pkgDir, "node_modules", ".bin", name);
  return existsSync(local) ? local : name;
};

console.log("Compiling @f-office/convert ESM and TypeScript declarations...");
execFileSync(bin("tsc"), ["-p", path.join(pkgDir, "tsconfig.build.json")], {
  cwd: pkgDir,
  stdio: "inherit",
});

console.log("Build complete.");
