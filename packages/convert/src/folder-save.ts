import type { ConversionItem, FolderSaveResult } from "./types.js";
import type { ZipPdfEntry } from "./zip.js";

interface DirectoryPickerGlobal {
  showDirectoryPicker?: (options?: {
    mode?: "read" | "readwrite";
  }) => Promise<FileSystemDirectoryHandle>;
}

/** Returns `true` when the browser exposes the File System Access directory picker (Chromium). */
export function supportsDirectoryPicker(
  env: DirectoryPickerGlobal = globalThis as DirectoryPickerGlobal,
): boolean {
  return typeof env.showDirectoryPicker === "function";
}

/**
 * Writes every completed PDF into `dirHandle`, recreating nested subdirectories from
 * each item's `outputPath` so large folder batches can skip building a ZIP archive.
 */
export async function savePdfsToDirectory(
  dirHandle: FileSystemDirectoryHandle,
  items: readonly (ConversionItem | ZipPdfEntry)[],
): Promise<FolderSaveResult> {
  const writtenPaths: string[] = [];

  for (const item of items) {
    if (item.pdfBlob === null) {
      continue;
    }
    const parts = item.outputPath
      .split("/")
      .filter(
        (segment) => segment.length > 0 && segment !== "." && segment !== "..",
      );
    if (parts.length === 0) {
      continue;
    }

    const fileName = parts[parts.length - 1];
    if (!fileName) {
      continue;
    }

    let currentDir = dirHandle;
    for (let i = 0; i < parts.length - 1; i += 1) {
      const dirName = parts[i];
      if (!dirName) {
        continue;
      }
      currentDir = await currentDir.getDirectoryHandle(dirName, {
        create: true,
      });
    }

    const fileHandle = await currentDir.getFileHandle(fileName, {
      create: true,
    });
    const writable = await fileHandle.createWritable();
    try {
      await writable.write(item.pdfBlob);
    } finally {
      await writable.close();
    }
    writtenPaths.push(parts.join("/"));
  }

  return { written: writtenPaths.length, paths: writtenPaths };
}

/**
 * Prompts the user to choose a destination folder via `window.showDirectoryPicker` (Chromium)
 * and writes every completed PDF into it. Returns `null` if the user cancels the picker.
 */
export async function pickAndSavePdfsToDirectory(
  items: readonly (ConversionItem | ZipPdfEntry)[],
  env: DirectoryPickerGlobal = globalThis as DirectoryPickerGlobal,
): Promise<FolderSaveResult | null> {
  if (typeof env.showDirectoryPicker !== "function") {
    throw new Error(
      "Directory picker is not supported in this browser; use ZIP download instead.",
    );
  }
  let dirHandle: FileSystemDirectoryHandle;
  try {
    dirHandle = await env.showDirectoryPicker({ mode: "readwrite" });
  } catch (err: unknown) {
    if (err instanceof DOMException && err.name === "AbortError") {
      return null;
    }
    throw err;
  }
  return savePdfsToDirectory(dirHandle, items);
}

/**
 * Triggers a standard browser file download for a PDF or ZIP `Blob` and revokes the
 * temporary object URL after the click is dispatched.
 */
export function downloadBlob(blob: Blob, filename: string): void {
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = filename;
  link.rel = "noopener";
  link.style.display = "none";
  document.body.appendChild(link);
  try {
    link.click();
  } finally {
    link.remove();
    setTimeout(() => {
      URL.revokeObjectURL(url);
    }, 60_000);
  }
}
