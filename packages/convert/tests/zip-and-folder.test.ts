import { describe, expect, it, vi } from "vitest";
import { collectDroppedFiles } from "../src/drop.js";
import {
  downloadBlob,
  pickAndSavePdfsToDirectory,
  savePdfsToDirectory,
  supportsDirectoryPicker,
} from "../src/folder-save.js";
import { buildPdfZipBlob, createPdfZipStream } from "../src/zip.js";

describe("zip and folder-save helpers", () => {
  const pdfA = new Blob(["%PDF-1.7\nA\n%%EOF\n"], { type: "application/pdf" });
  const pdfB = new Blob(["%PDF-1.7\nB\n%%EOF\n"], { type: "application/pdf" });

  it("builds a valid ZIP archive preserving folder paths", async () => {
    const zipBlob = await buildPdfZipBlob(
      [
        { outputPath: "report.pdf", pdfBlob: pdfA },
        { outputPath: "Q4/nested/summary.pdf", pdfBlob: pdfB },
      ],
      { lastModified: new Date("2026-12-07T00:00:00Z") },
    );

    const bytes = new Uint8Array(await zipBlob.arrayBuffer());
    // Local file header magic PK\x03\x04
    expect(bytes.slice(0, 4)).toEqual(new Uint8Array([0x50, 0x4b, 0x03, 0x04]));
    const ascii = new TextDecoder("latin1").decode(bytes);
    expect(ascii).toContain("report.pdf");
    expect(ascii).toContain("Q4/nested/summary.pdf");
    expect(ascii).toContain("%PDF-1.7\nA\n%%EOF\n");
    expect(ascii).toContain("%PDF-1.7\nB\n%%EOF\n");

    // Stream API produces identical bytes
    const stream = createPdfZipStream(
      [
        { outputPath: "report.pdf", pdfBlob: pdfA },
        { outputPath: "Q4/nested/summary.pdf", pdfBlob: pdfB },
      ],
      { lastModified: new Date("2026-12-07T00:00:00Z") },
    );
    const streamed = new Uint8Array(await new Response(stream).arrayBuffer());
    expect(streamed).toEqual(bytes);
  });

  it("throws when zipping with no completed PDFs", async () => {
    await expect(buildPdfZipBlob([])).rejects.toThrow("No finished PDFs");
    expect(() => createPdfZipStream([])).toThrow("No finished PDFs");
  });

  it("writes PDFs into nested directories via File System Access handles", async () => {
    const writtenFiles = new Map<string, Blob>();

    function makeDir(prefix: string): FileSystemDirectoryHandle {
      return {
        kind: "directory",
        name: prefix,
        getDirectoryHandle: vi.fn((name: string) =>
          Promise.resolve(makeDir(prefix ? `${prefix}/${name}` : name)),
        ),
        getFileHandle: vi.fn((name: string) => {
          const full = prefix ? `${prefix}/${name}` : name;
          return Promise.resolve({
            kind: "file",
            name,
            createWritable: vi.fn(() =>
              Promise.resolve({
                write: vi.fn((data: Blob) => {
                  writtenFiles.set(full, data);
                  return Promise.resolve();
                }),
                close: vi.fn(() => Promise.resolve()),
              }),
            ),
          });
        }),
      } as unknown as FileSystemDirectoryHandle;
    }

    const root = makeDir("");
    const result = await savePdfsToDirectory(root, [
      { outputPath: "root.pdf", pdfBlob: pdfA },
      { outputPath: "Q4/finances/budget.pdf", pdfBlob: pdfB },
    ]);

    expect(result).toEqual({
      written: 2,
      paths: ["root.pdf", "Q4/finances/budget.pdf"],
    });
    expect(writtenFiles.get("root.pdf")).toBe(pdfA);
    expect(writtenFiles.get("Q4/finances/budget.pdf")).toBe(pdfB);

    expect(supportsDirectoryPicker({})).toBe(false);
    expect(
      supportsDirectoryPicker({
        showDirectoryPicker: () => Promise.resolve(root),
      }),
    ).toBe(true);

    // Picker cancellation returns null cleanly
    expect(
      await pickAndSavePdfsToDirectory(
        [{ outputPath: "root.pdf", pdfBlob: pdfA }],
        {
          showDirectoryPicker: () =>
            Promise.reject(new DOMException("User cancelled", "AbortError")),
        },
      ),
    ).toBeNull();

    // Picker success delegates to savePdfsToDirectory
    const picked = await pickAndSavePdfsToDirectory(
      [{ outputPath: "picked.pdf", pdfBlob: pdfA }],
      { showDirectoryPicker: () => Promise.resolve(root) },
    );
    expect(picked?.written).toBe(1);
    expect(writtenFiles.get("picked.pdf")).toBe(pdfA);

    // Unsupported browser throws clear error
    await expect(
      pickAndSavePdfsToDirectory(
        [{ outputPath: "picked.pdf", pdfBlob: pdfA }],
        {},
      ),
    ).rejects.toThrow("Directory picker is not supported");

    // Non-abort picker error propagates
    await expect(
      pickAndSavePdfsToDirectory(
        [{ outputPath: "picked.pdf", pdfBlob: pdfA }],
        {
          showDirectoryPicker: () =>
            Promise.reject(new Error("permission denied")),
        },
      ),
    ).rejects.toThrow("permission denied");

    // Skips items with null pdfBlob or empty path
    const skipped = await savePdfsToDirectory(root, [
      { outputPath: "ok.pdf", pdfBlob: pdfA },
      { outputPath: "../..", pdfBlob: pdfA },
    ]);
    expect(skipped.written).toBe(1);
  });

  it("triggers browser download and revokes object URL", () => {
    vi.useFakeTimers();
    const createObjectURL = vi.fn(() => "blob:mock-url");
    const revokeObjectURL = vi.fn();
    vi.stubGlobal("URL", {
      ...URL,
      createObjectURL,
      revokeObjectURL,
    });
    const clickSpy = vi
      .spyOn(HTMLAnchorElement.prototype, "click")
      .mockImplementation(() => {});

    downloadBlob(pdfA, "report.pdf");
    expect(createObjectURL).toHaveBeenCalledWith(pdfA);
    expect(clickSpy).toHaveBeenCalledTimes(1);

    vi.advanceTimersByTime(60_000);
    expect(revokeObjectURL).toHaveBeenCalledWith("blob:mock-url");

    clickSpy.mockRestore();
    vi.unstubAllGlobals();
    vi.useRealTimers();
  });

  it("recursively collects dropped folders via webkitGetAsEntry", async () => {
    const file1 = new File(["a"], "alpha.docx");
    const file2 = new File(["b"], "beta.dotx");
    let readCount = 0;

    const dirEntry = {
      isFile: false,
      isDirectory: true,
      name: "Q4",
      createReader: () => ({
        readEntries: (cb: (entries: unknown[]) => void) => {
          if (readCount === 0) {
            readCount += 1;
            cb([
              {
                isFile: true,
                isDirectory: false,
                name: "beta.dotx",
                file: (ok: (f: File) => void) => ok(file2),
              },
              {
                isFile: true,
                isDirectory: false,
                name: "alpha.docx",
                file: (ok: (f: File) => void) => ok(file1),
              },
            ]);
          } else {
            cb([]);
          }
        },
      }),
    };

    const collected = await collectDroppedFiles({
      items: [
        {
          kind: "file",
          webkitGetAsEntry: () => dirEntry,
        },
      ],
    });

    expect(collected).toEqual({
      fromFolder: true,
      inputs: [
        { file: file1, name: "alpha.docx", relativePath: "Q4/alpha.docx" },
        { file: file2, name: "beta.dotx", relativePath: "Q4/beta.dotx" },
      ],
    });

    // Handles null/empty DataTransfer, getAsFile fallback, and FileList fallback
    expect(await collectDroppedFiles(null)).toEqual({
      fromFolder: false,
      inputs: [],
    });
    expect(await collectDroppedFiles({})).toEqual({
      fromFolder: false,
      inputs: [],
    });

    const fromGetAsFile = await collectDroppedFiles({
      items: [{ kind: "string" }, { kind: "file", getAsFile: () => file1 }],
    });
    expect(fromGetAsFile).toEqual({
      fromFolder: false,
      inputs: [{ file: file1, name: "alpha.docx", relativePath: null }],
    });

    const fromFilesList = await collectDroppedFiles({
      files: [file2],
    });
    expect(fromFilesList).toEqual({
      fromFolder: false,
      inputs: [{ file: file2, name: "beta.dotx", relativePath: null }],
    });
  });
});
