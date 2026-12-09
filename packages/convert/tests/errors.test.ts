import { describe, expect, it } from "vitest";
import {
  checkBrowserSupport,
  classifyFileHeader,
  classifyRuntimeError,
  hasOleMagic,
  hasZipMagic,
  OLE_MAGIC,
  ZIP_MAGIC,
} from "../src/errors.js";

function utf16le(text: string): Uint8Array {
  const out = new Uint8Array(text.length * 2);
  for (let i = 0; i < text.length; i += 1) {
    out[i * 2] = text.charCodeAt(i);
    out[i * 2 + 1] = 0;
  }
  return out;
}

describe("errors", () => {
  it("detects OLE and ZIP magic bytes", () => {
    expect(hasOleMagic(OLE_MAGIC)).toBe(true);
    expect(hasOleMagic(new Uint8Array([0xd0, 0xcf, 0x11, 0xe0]))).toBe(true);
    expect(hasOleMagic(ZIP_MAGIC)).toBe(false);
    expect(hasOleMagic(new Uint8Array([0xd0, 0xcf]))).toBe(false);

    expect(hasZipMagic(ZIP_MAGIC)).toBe(true);
    expect(hasZipMagic(new Uint8Array([0x50, 0x4b, 0x05, 0x06]))).toBe(true);
    expect(hasZipMagic(OLE_MAGIC)).toBe(false);
  });

  it("classifies legacy .doc vs password-protected OOXML via OLE magic", async () => {
    const legacyDoc = new Blob([OLE_MAGIC, new Uint8Array(64)]);
    const legacyErr = await classifyFileHeader(legacyDoc, "old-letter.doc");
    expect(legacyErr?.kind).toBe("old-doc");
    expect(legacyErr?.retryable).toBe(false);

    const encryptedPayload = new Uint8Array(128);
    encryptedPayload.set(OLE_MAGIC, 0);
    encryptedPayload.set(utf16le("EncryptedPackage"), 32);
    const encryptedDocx = new Blob([encryptedPayload]);
    const encErr = await classifyFileHeader(encryptedDocx, "secret.docx");
    expect(encErr?.kind).toBe("password-protected");
    expect(encErr?.retryable).toBe(false);

    // Renamed OLE file with .docx extension also classifies as password-protected / old-doc
    const renamedOle = new Blob([OLE_MAGIC, new Uint8Array(32)]);
    const renamedErr = await classifyFileHeader(renamedOle, "mystery.docx");
    expect(renamedErr?.kind).toBe("password-protected");
  });

  it("classifies empty, unsupported, non-ZIP damaged, and valid ZIP headers", async () => {
    const emptyErr = await classifyFileHeader(new Blob([]), "empty.docx");
    expect(emptyErr?.kind).toBe("damaged");

    const rtfErr = await classifyFileHeader(
      new Blob(["{\\rtf1 hello}"]),
      "notes.rtf",
    );
    expect(rtfErr?.kind).toBe("unsupported-format");

    const badDocxErr = await classifyFileHeader(
      new Blob(["not a zip at all"]),
      "corrupt.docx",
    );
    expect(badDocxErr?.kind).toBe("damaged");

    const fakeDoc = new Blob(["plain text"]);
    const docExtErr = await classifyFileHeader(fakeDoc, "letter.doc");
    expect(docExtErr?.kind).toBe("old-doc");

    const validZip = new Blob([ZIP_MAGIC, new Uint8Array(32)]);
    expect(await classifyFileHeader(validZip, "report.docx")).toBeNull();
    expect(await classifyFileHeader(validZip, "template.dotx")).toBeNull();
    expect(await classifyFileHeader(validZip, "macro.docm")).toBeNull();
  });

  it("classifies runtime errors accurately", () => {
    expect(
      classifyRuntimeError(
        new Error("package breaks the limit on the total size"),
        "big.docx",
      ),
    ).toMatchObject({ kind: "too-large", retryable: false });

    expect(
      classifyRuntimeError(
        new RangeError("WebAssembly.Memory(): could not allocate memory"),
        "huge.docx",
      ),
    ).toMatchObject({ kind: "out-of-memory", retryable: true });

    expect(
      classifyRuntimeError(
        new Error("Conversion timed out after 120s"),
        "slow.docx",
      ),
    ).toMatchObject({ kind: "timeout", retryable: true });

    for (const message of [
      "corrupt ZIP package: its central directory does not read, as when the file is cut short",
      "not a ZIP package",
      "corrupt OLE compound file: its directory does not read",
    ]) {
      expect(
        classifyRuntimeError(new Error(message), "bad.docx"),
      ).toMatchObject({
        kind: "damaged",
        retryable: false,
      });
    }

    expect(
      classifyRuntimeError(
        new Error(
          "the document is encrypted with a password (an OLE compound file that holds the encrypted package)",
        ),
        "locked.docx",
      ),
    ).toMatchObject({ kind: "password-protected", retryable: false });

    expect(
      classifyRuntimeError(new DOMException("Aborted", "AbortError"), "a.docx"),
    ).toMatchObject({ kind: "cancelled", retryable: true });

    expect(classifyRuntimeError("unexpected failure", "x.docx")).toMatchObject({
      kind: "unknown",
      retryable: true,
    });

    // Preserves already-classified ConversionError objects
    const preclassified = {
      kind: "old-doc" as const,
      message: "old doc",
      retryable: false,
    };
    expect(classifyRuntimeError(preclassified, "a.doc")).toBe(preclassified);
  });

  it("checks WebAssembly SIMD128 and Web Worker browser support", () => {
    const FakeWorker = function FakeWorker() {} as unknown as typeof Worker;
    expect(
      checkBrowserSupport({
        WebAssembly: { validate: () => true } as unknown as typeof WebAssembly,
        Worker: FakeWorker,
      }),
    ).toBeNull();

    expect(
      checkBrowserSupport({
        WebAssembly: { validate: () => false } as unknown as typeof WebAssembly,
        Worker: FakeWorker,
      })?.kind,
    ).toBe("unsupported-browser");

    expect(checkBrowserSupport({})?.kind).toBe("unsupported-browser");
  });
});
