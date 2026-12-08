import { downloadZip, makeZip } from "client-zip";
import type { ConversionItem, ZipBuildOptions } from "./types.js";

/** Minimum subset of a conversion row required to include it in a ZIP archive. */
export interface ZipPdfEntry {
  readonly outputPath: string;
  readonly pdfBlob: Blob;
}

function toZipEntries(
  items: readonly (ConversionItem | ZipPdfEntry)[],
): ZipPdfEntry[] {
  const entries: ZipPdfEntry[] = [];
  for (const item of items) {
    if (item.pdfBlob !== null) {
      entries.push({ outputPath: item.outputPath, pdfBlob: item.pdfBlob });
    }
  }
  return entries;
}

/**
 * Returns a streaming `ReadableStream<Uint8Array>` containing a store-only ZIP archive
 * of all completed PDFs, preserving each item's `outputPath` (including folder structure).
 *
 * Uses `client-zip` store mode (`lastModified` + raw PDF bytes) because PDFs contain
 * Flate-compressed streams and barely benefit from extra ZIP deflate CPU overhead.
 */
export function createPdfZipStream(
  items: readonly (ConversionItem | ZipPdfEntry)[],
  options: ZipBuildOptions = {},
): ReadableStream<Uint8Array> {
  const entries = toZipEntries(items);
  if (entries.length === 0) {
    throw new Error("No finished PDFs are available to zip.");
  }
  const lastModified = options.lastModified ?? new Date();
  return makeZip(
    entries.map((entry) => ({
      name: entry.outputPath,
      input: entry.pdfBlob,
      lastModified,
    })),
  );
}

/**
 * Builds a `Blob` (`application/zip`) containing all completed PDFs using streaming `client-zip`.
 */
export async function buildPdfZipBlob(
  items: readonly (ConversionItem | ZipPdfEntry)[],
  options: ZipBuildOptions = {},
): Promise<Blob> {
  const entries = toZipEntries(items);
  if (entries.length === 0) {
    throw new Error("No finished PDFs are available to zip.");
  }
  const lastModified = options.lastModified ?? new Date();
  const response = downloadZip(
    entries.map((entry) => ({
      name: entry.outputPath,
      input: entry.pdfBlob,
      lastModified,
    })),
  );
  return response.blob();
}
