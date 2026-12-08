/** Word document extensions accepted for conversion. */
export const ACCEPTED_EXTENSIONS = [".docx", ".dotx", ".docm"] as const;

const ACCEPTED_EXT_SET = new Set<string>(ACCEPTED_EXTENSIONS);

// Characters illegal on Windows / NTFS / FAT filesystems plus ASCII control chars.
// eslint-disable-next-line no-control-regex
const ILLEGAL_FILENAME_CHARS = /[<>:"/\\|?*\x00-\x1f]/g;

// Windows reserved device basenames (case-insensitive).
const RESERVED_WINDOWS_NAMES = /^(con|prn|aux|nul|com[1-9]|lpt[1-9])$/i;

/** Returns the lower-cased extension including the leading dot, or `""` if none. */
export function fileExtension(name: string): string {
  const base = name.split(/[/\\]/).pop() ?? name;
  const dot = base.lastIndexOf(".");
  if (dot <= 0) {
    return "";
  }
  return base.slice(dot).toLowerCase();
}

/** Returns `true` when `name` ends with `.docx`, `.dotx`, or `.docm` (case-insensitive). */
export function isSupportedExtension(name: string): boolean {
  return ACCEPTED_EXT_SET.has(fileExtension(name));
}

/**
 * Sanitizes a single path segment so it is safe on Windows, macOS, Linux, and ZIP archives.
 * Replaces illegal characters with `_`, trims trailing dots/spaces, and avoids reserved names.
 */
export function sanitizeFilenameSegment(segment: string): string {
  let clean = segment
    .replace(ILLEGAL_FILENAME_CHARS, "_")
    .replace(/[. ]+$/g, "")
    .trim();
  if (clean.length === 0 || clean === "." || clean === "..") {
    return "document";
  }
  const dot = clean.lastIndexOf(".");
  const stem = dot > 0 ? clean.slice(0, dot) : clean;
  const ext = dot > 0 ? clean.slice(dot) : "";
  if (RESERVED_WINDOWS_NAMES.test(stem)) {
    clean = `${stem}_${ext}`;
  }
  return clean;
}

/**
 * Converts an input Word filename (`report.docx`, `template.dotx`, `macro.docm`, etc.)
 * into a sanitized `.pdf` filename (`report.pdf`).
 */
export function toPdfFilename(inputName: string): string {
  const base = inputName.split(/[/\\]/).pop() ?? inputName;
  const ext = fileExtension(base);
  const rawStem = ext.length > 0 ? base.slice(0, -ext.length) : base;
  const stem = sanitizeFilenameSegment(rawStem);
  return `${stem}.pdf`;
}

/**
 * Sanitizes a relative folder path (e.g. `"Q4/2026:final/report.docx"` -> `"Q4/2026_final/report.pdf"`),
 * removing leading slashes and traversal segments (`"."`, `".."`).
 */
export function sanitizeRelativePdfPath(
  relativePath: string | null | undefined,
  fallbackInputName: string,
): { outputName: string; outputPath: string } {
  if (!relativePath) {
    const outputName = toPdfFilename(fallbackInputName);
    return { outputName, outputPath: outputName };
  }
  const rawParts = relativePath
    .replace(/\\/g, "/")
    .split("/")
    .map((part) => part.trim())
    .filter((part) => part.length > 0 && part !== "." && part !== "..");
  if (rawParts.length === 0) {
    const outputName = toPdfFilename(fallbackInputName);
    return { outputName, outputPath: outputName };
  }
  const filePart = rawParts[rawParts.length - 1] ?? fallbackInputName;
  const dirParts = rawParts.slice(0, -1).map(sanitizeFilenameSegment);
  const outputName = toPdfFilename(filePart);
  const outputPath =
    dirParts.length > 0 ? `${dirParts.join("/")}/${outputName}` : outputName;
  return { outputName, outputPath };
}

/**
 * Allocates a collision-free `{ outputName, outputPath }` against `usedPathsLower`
 * (mutating `usedPathsLower` to reserve the chosen path).
 *
 * Collisions receive Windows/macOS-style numeric suffixes: `report.pdf` -> `report (2).pdf`.
 */
export function allocateUniqueOutputPath(
  inputName: string,
  relativePath: string | null | undefined,
  usedPathsLower: Set<string>,
): { outputName: string; outputPath: string } {
  const base = sanitizeRelativePdfPath(relativePath, inputName);
  if (!usedPathsLower.has(base.outputPath.toLowerCase())) {
    usedPathsLower.add(base.outputPath.toLowerCase());
    return base;
  }

  const slash = base.outputPath.lastIndexOf("/");
  const dirPrefix = slash >= 0 ? base.outputPath.slice(0, slash + 1) : "";
  const stem = base.outputName.toLowerCase().endsWith(".pdf")
    ? base.outputName.slice(0, -4)
    : base.outputName;

  for (let suffix = 2; ; suffix += 1) {
    const candidateName = `${stem} (${suffix}).pdf`;
    const candidatePath = `${dirPrefix}${candidateName}`;
    const key = candidatePath.toLowerCase();
    if (!usedPathsLower.has(key)) {
      usedPathsLower.add(key);
      return { outputName: candidateName, outputPath: candidatePath };
    }
  }
}

/** Returns the default batch ZIP filename `f-office-pdfs-YYYY-MM-DD.zip`. */
export function defaultZipFilename(date: Date = new Date()): string {
  const y = String(date.getFullYear());
  const m = String(date.getMonth() + 1).padStart(2, "0");
  const d = String(date.getDate()).padStart(2, "0");
  return `f-office-pdfs-${y}-${m}-${d}.zip`;
}
