import type { ConversionInput } from "./types.js";

interface FileSystemEntryLike {
  readonly isFile: boolean;
  readonly isDirectory: boolean;
  readonly name: string;
  readonly fullPath?: string;
}

interface FileSystemFileEntryLike extends FileSystemEntryLike {
  readonly isFile: true;
  file(
    successCallback: (file: File) => void,
    errorCallback?: (error: DOMException) => void,
  ): void;
}

interface FileSystemDirectoryReaderLike {
  readEntries(
    successCallback: (entries: FileSystemEntryLike[]) => void,
    errorCallback?: (error: DOMException) => void,
  ): void;
}

interface FileSystemDirectoryEntryLike extends FileSystemEntryLike {
  readonly isDirectory: true;
  createReader(): FileSystemDirectoryReaderLike;
}

interface DataTransferItemWithEntry {
  readonly kind?: string;
  webkitGetAsEntry?: () => FileSystemEntryLike | null;
  getAsFile?: () => File | null;
}

export interface DataTransferLike {
  readonly items?: ArrayLike<DataTransferItemWithEntry> | null;
  readonly files?: ArrayLike<File> | null;
}

/** Result returned by `collectDroppedFiles()`. */
export interface DroppedFilesResult {
  readonly inputs: ConversionInput[];
  /** `true` when at least one dropped item was a folder (or carried a folder relative path). */
  readonly fromFolder: boolean;
}

function readAllDirectoryEntries(
  dir: FileSystemDirectoryEntryLike,
): Promise<FileSystemEntryLike[]> {
  return new Promise((resolve, reject) => {
    const reader = dir.createReader();
    const collected: FileSystemEntryLike[] = [];
    const readBatch = (): void => {
      reader.readEntries(
        (batch) => {
          if (batch.length === 0) {
            resolve(collected);
            return;
          }
          collected.push(...batch);
          readBatch();
        },
        (err) => reject(err),
      );
    };
    readBatch();
  });
}

function readEntryFile(entry: FileSystemFileEntryLike): Promise<File> {
  return new Promise((resolve, reject) => {
    entry.file(
      (file) => resolve(file),
      (err) => reject(err),
    );
  });
}

async function walkEntry(
  entry: FileSystemEntryLike,
  prefix: string,
  out: ConversionInput[],
): Promise<void> {
  if (entry.isFile) {
    const file = await readEntryFile(entry as FileSystemFileEntryLike);
    const relativePath =
      prefix.length > 0 ? `${prefix}/${entry.name}` : entry.name;
    out.push({
      file,
      name: file.name || entry.name,
      relativePath: prefix.length > 0 ? relativePath : null,
    });
    return;
  }
  if (entry.isDirectory) {
    const nextPrefix =
      prefix.length > 0 ? `${prefix}/${entry.name}` : entry.name;
    const children = await readAllDirectoryEntries(
      entry as FileSystemDirectoryEntryLike,
    );
    children.sort((a, b) => a.name.localeCompare(b.name));
    for (const child of children) {
      await walkEntry(child, nextPrefix, out);
    }
  }
}

/**
 * Extracts files (and recursively traverses dropped folders via `webkitGetAsEntry()`)
 * from a drag-and-drop or clipboard paste `DataTransfer`, preserving relative folder
 * paths so ZIP and Chromium folder saves mirror the dropped directory tree.
 */
export async function collectDroppedFiles(
  dataTransfer: DataTransferLike | null | undefined,
): Promise<DroppedFilesResult> {
  if (!dataTransfer) {
    return { inputs: [], fromFolder: false };
  }

  const out: ConversionInput[] = [];
  let fromFolder = false;
  const items = dataTransfer.items;

  if (items && items.length > 0) {
    const entries: FileSystemEntryLike[] = [];
    const fallbackFiles: File[] = [];

    for (let i = 0; i < items.length; i += 1) {
      const item = items[i];
      if (!item || (item.kind !== undefined && item.kind !== "file")) {
        continue;
      }
      const entry =
        typeof item.webkitGetAsEntry === "function"
          ? item.webkitGetAsEntry()
          : null;
      if (entry) {
        if (entry.isDirectory) {
          fromFolder = true;
        }
        entries.push(entry);
      } else if (typeof item.getAsFile === "function") {
        const file = item.getAsFile();
        if (file) {
          fallbackFiles.push(file);
        }
      }
    }

    for (const entry of entries) {
      await walkEntry(entry, "", out);
    }
    for (const file of fallbackFiles) {
      const rel = (file as File & { webkitRelativePath?: string })
        .webkitRelativePath;
      if (rel && rel.includes("/")) {
        fromFolder = true;
      }
      out.push({
        file,
        name: file.name,
        relativePath: rel && rel.length > 0 ? rel : null,
      });
    }
    if (out.length > 0) {
      return { inputs: out, fromFolder };
    }
  }

  const files = dataTransfer.files;
  if (files && files.length > 0) {
    for (let i = 0; i < files.length; i += 1) {
      const file = files[i];
      if (!file) {
        continue;
      }
      const rel = (file as File & { webkitRelativePath?: string })
        .webkitRelativePath;
      if (rel && rel.includes("/")) {
        fromFolder = true;
      }
      out.push({
        file,
        name: file.name,
        relativePath: rel && rel.length > 0 ? rel : null,
      });
    }
  }

  return { inputs: out, fromFolder };
}
