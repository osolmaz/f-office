import { fileExtension, isSupportedExtension } from "./filenames.js";
import {
  conversionErrorSchema,
  type ConversionError,
  type ConversionErrorKind,
} from "./types.js";

/** OLE Compound File Binary (CFBF) magic bytes (`D0 CF 11 E0 A1 B1 1A E1`). */
export const OLE_MAGIC = new Uint8Array([
  0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1,
]);

/** ZIP local file header magic bytes (`PK\x03\x04`). */
export const ZIP_MAGIC = new Uint8Array([0x50, 0x4b, 0x03, 0x04]);

// Minimal valid WebAssembly module containing a v128.const SIMD128 instruction.
const WASM_SIMD128_PROBE = new Uint8Array([
  0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x01, 0x60, 0x00,
  0x01, 0x7b, 0x03, 0x02, 0x01, 0x00, 0x0a, 0x0a, 0x01, 0x08, 0x00, 0x41, 0x00,
  0xfd, 0x0f, 0x0b,
]);

function makeError(
  kind: ConversionErrorKind,
  message: string,
  retryable: boolean,
  detail?: string,
): ConversionError {
  return conversionErrorSchema.parse(
    detail === undefined
      ? { kind, message, retryable }
      : { kind, message, retryable, detail },
  );
}

/** Returns `true` if `bytes` starts with the OLE Compound File prefix `D0 CF 11 E0`. */
export function hasOleMagic(bytes: Uint8Array): boolean {
  return (
    bytes.byteLength >= 4 &&
    bytes[0] === OLE_MAGIC[0] &&
    bytes[1] === OLE_MAGIC[1] &&
    bytes[2] === OLE_MAGIC[2] &&
    bytes[3] === OLE_MAGIC[3]
  );
}

/** Returns `true` if `bytes` starts with a ZIP signature (`PK\x03\x04`, `PK\x05\x06`, or `PK\x07\x08`). */
export function hasZipMagic(bytes: Uint8Array): boolean {
  if (bytes.byteLength < 4 || bytes[0] !== 0x50 || bytes[1] !== 0x4b) {
    return false;
  }
  const b2 = bytes[2];
  const b3 = bytes[3];
  return (
    (b2 === 0x03 && b3 === 0x04) ||
    (b2 === 0x05 && b3 === 0x06) ||
    (b2 === 0x07 && b3 === 0x08)
  );
}

/** Checks for UTF-16LE `EncryptedPackage` or `EncryptionInfo` inside an OLE header slice. */
function containsUtf16Marker(bytes: Uint8Array, ascii: string): boolean {
  const needleLen = ascii.length * 2;
  if (bytes.byteLength < needleLen) {
    return false;
  }
  outer: for (let i = 0; i <= bytes.byteLength - needleLen; i += 1) {
    for (let j = 0; j < ascii.length; j += 1) {
      if (
        bytes[i + j * 2] !== ascii.charCodeAt(j) ||
        bytes[i + j * 2 + 1] !== 0
      ) {
        continue outer;
      }
    }
    return true;
  }
  return false;
}

/**
 * Inspects the first bytes of a `File` or `Blob` before sending it to WebAssembly so
 * legacy `.doc`, password-protected OOXML (which uses an OLE container), empty files,
 * and unsupported formats fail immediately with clear, typed errors.
 */
export async function classifyFileHeader(
  file: Blob,
  inputName: string,
): Promise<ConversionError | null> {
  const ext = fileExtension(inputName);

  if (file.size === 0) {
    return makeError(
      "damaged",
      `We couldn't open ${inputName}. It appears to be empty or damaged. Try opening and saving it again in Word.`,
      false,
      "empty file (0 bytes)",
    );
  }

  const headSize = Math.min(file.size, 65_536);
  const head = new Uint8Array(await file.slice(0, headSize).arrayBuffer());

  if (hasOleMagic(head)) {
    const looksEncryptedOoxml =
      containsUtf16Marker(head, "EncryptedPackage") ||
      containsUtf16Marker(head, "EncryptionInfo");

    if (ext === ".doc" && !looksEncryptedOoxml) {
      return makeError(
        "old-doc",
        `${inputName} is an older Word format that isn't supported yet. In Word choose File, Save As, Word Document (.docx), then add it again.`,
        false,
        "OLE Compound File (.doc)",
      );
    }

    return makeError(
      "password-protected",
      "This file looks password-protected, or it is an old .doc. Remove the password in Word, save as .docx and add it again.",
      false,
      looksEncryptedOoxml
        ? "OLE EncryptedPackage container"
        : "OLE container with OOXML extension",
    );
  }

  if (ext === ".doc") {
    return makeError(
      "old-doc",
      `${inputName} is an older Word format that isn't supported yet. In Word choose File, Save As, Word Document (.docx), then add it again.`,
      false,
      ".doc extension",
    );
  }

  if (!isSupportedExtension(inputName)) {
    return makeError(
      "unsupported-format",
      `${inputName} is not a supported Word file. Please add .docx, .dotx, or .docm files.`,
      false,
      ext.length > 0
        ? `unsupported extension ${ext}`
        : "missing file extension",
    );
  }

  if (!hasZipMagic(head)) {
    return makeError(
      "damaged",
      `We couldn't open ${inputName}. It may be damaged. Try opening and saving it again in Word.`,
      false,
      "missing ZIP header",
    );
  }

  return null;
}

/**
 * Classifies an error thrown during worker initialization, layout, or PDF export into a
 * typed `ConversionError` with consistent `retryable` guidance.
 */
export function classifyRuntimeError(
  error: unknown,
  inputName: string,
): ConversionError {
  if (
    typeof error === "object" &&
    error !== null &&
    "kind" in error &&
    conversionErrorSchema.safeParse(error).success
  ) {
    return error as ConversionError;
  }

  const raw = error instanceof Error ? error.message : String(error);
  const lower = raw.toLowerCase();

  if (
    lower.includes("cancel") ||
    lower.includes("abort") ||
    (error instanceof DOMException && error.name === "AbortError")
  ) {
    return makeError("cancelled", "Conversion was cancelled.", true, raw);
  }

  if (lower.includes("timed out") || lower.includes("timeout")) {
    return makeError(
      "timeout",
      `Converting ${inputName} took too long and was stopped. Try converting it on its own.`,
      true,
      raw,
    );
  }

  if (
    lower.includes("breaks the limit") ||
    lower.includes("too large") ||
    lower.includes("max_part_size") ||
    lower.includes("max_total_size") ||
    lower.includes("compression ratio")
  ) {
    return makeError(
      "too-large",
      `${inputName} is too large for the browser. The free command-line tool handles bigger files: foffice convert ${inputName} --to pdf`,
      false,
      raw,
    );
  }

  if (
    error instanceof RangeError ||
    lower.includes("out of memory") ||
    lower.includes("oom") ||
    lower.includes("memory access out of bounds") ||
    lower.includes("could not allocate") ||
    lower.includes("allocation failed") ||
    lower.includes("wasm memory")
  ) {
    return makeError(
      "out-of-memory",
      "This device ran out of memory on this file. Try it on its own, or on a computer.",
      true,
      raw,
    );
  }

  if (
    !lower.includes("corrupt") &&
    (lower.includes("encrypted with a password") ||
      lower.includes("ole compound file"))
  ) {
    return makeError(
      "password-protected",
      "This file looks password-protected, or it is an old .doc. Remove the password in Word, save as .docx and add it again.",
      false,
      raw,
    );
  }

  if (
    lower.includes("zip package") ||
    lower.includes("bad relationships") ||
    lower.includes("no main document") ||
    lower.includes("not a docx") ||
    lower.includes("xml") ||
    lower.includes("corrupt") ||
    lower.includes("invalid archive")
  ) {
    return makeError(
      "damaged",
      `We couldn't open ${inputName}. It may be damaged. Try opening and saving it again in Word.`,
      false,
      raw,
    );
  }

  return makeError(
    "unknown",
    `We couldn't convert ${inputName}. Please try again.`,
    true,
    raw,
  );
}

/**
 * Checks whether the current browser supports Web Workers, WebAssembly, and WASM SIMD128.
 * Returns `null` when supported, or an `"unsupported-browser"` `ConversionError` otherwise.
 */
export function checkBrowserSupport(
  env: {
    WebAssembly?: typeof WebAssembly;
    Worker?: typeof Worker;
  } = globalThis,
): ConversionError | null {
  const wasm = env.WebAssembly;
  if (
    typeof wasm !== "object" ||
    typeof wasm.validate !== "function" ||
    typeof env.Worker !== "function"
  ) {
    return makeError(
      "unsupported-browser",
      "This converter needs a newer browser. Try the latest Chrome, Firefox, Edge or Safari 16.4 or later.",
      false,
      "missing WebAssembly or Web Worker support",
    );
  }

  try {
    if (!wasm.validate(WASM_SIMD128_PROBE)) {
      return makeError(
        "unsupported-browser",
        "This converter needs a newer browser. Try the latest Chrome, Firefox, Edge or Safari 16.4 or later.",
        false,
        "missing WebAssembly SIMD128 support",
      );
    }
  } catch {
    return makeError(
      "unsupported-browser",
      "This converter needs a newer browser. Try the latest Chrome, Firefox, Edge or Safari 16.4 or later.",
      false,
      "missing WebAssembly SIMD128 support",
    );
  }

  return null;
}
