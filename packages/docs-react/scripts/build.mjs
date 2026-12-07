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

// Link workspace @f-office packages locally when running outside npm registry install.
const scopeDir = path.join(pkgDir, "node_modules", "@f-office");
mkdirSync(scopeDir, { recursive: true });
for (const [name, target] of [
  ["core", path.join(repoDir, "packages", "core")],
  ["docs", path.join(repoDir, "packages", "docs")],
]) {
  const link = path.join(scopeDir, name);
  if (!existsSync(link) && existsSync(target)) {
    symlinkSync(target, link, "dir");
  }
}

// Keep bundled public SVG marks synced from assets/logo/.
const assetsDir = path.join(pkgDir, "src", "assets");
mkdirSync(assetsDir, { recursive: true });
for (const svg of ["mark.svg", "logo-mark.svg", "logo-mark-dark.svg"]) {
  const src = path.join(repoDir, "assets", "logo", svg);
  if (existsSync(src)) {
    copyFileSync(src, path.join(assetsDir, svg));
  }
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

console.log("Building @f-office/docs-react bundle and styles.css...");
execFileSync(bin("vite"), ["build"], { cwd: pkgDir, stdio: "inherit" });
rmSync(path.join(distDir, "styles.js"), { force: true });
copyFileSync(
  path.join(pkgDir, "src", "tokens.css"),
  path.join(distDir, "tokens.css"),
);

console.log("Emitting @f-office/docs-react TypeScript declarations...");
execFileSync(bin("tsc"), ["-p", path.join(pkgDir, "tsconfig.build.json")], {
  cwd: pkgDir,
  stdio: "inherit",
});

console.log("Build complete.");
