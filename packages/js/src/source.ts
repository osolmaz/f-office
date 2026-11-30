import type { ByteSource } from "./types.js";

/** Minimal synchronous FileReaderSync interface available inside Dedicated Web Workers. */
interface SyncFileReader {
  readAsArrayBuffer(blob: Blob): ArrayBuffer;
}

/** Minimal synchronous OPFS handle interface available inside Dedicated Web Workers. */
export interface OpfsSyncAccessHandle {
  getSize(): number;
  read(buffer: ArrayBufferView, options?: { at?: number }): number;
  close(): void;
}

/**
 * Wraps a browser `File` or `Blob` in a synchronous random-access `ByteSource` backed by
 * `FileReaderSync` + `Blob.slice()`.
 *
 * Must be called inside a Dedicated Web Worker (where `FileReaderSync` is available). Opening a
 * DOCX through this source reads only the ZIP central directory and requested parts, avoiding
 * copying the entire archive into WebAssembly linear memory.
 */
export function createBlobSource(blob: Blob): ByteSource {
  const ReaderCtor = (
    globalThis as unknown as { FileReaderSync?: new () => SyncFileReader }
  ).FileReaderSync;
  if (typeof ReaderCtor !== "function") {
    throw new Error(
      "createBlobSource requires FileReaderSync (call inside a Dedicated Web Worker)",
    );
  }
  const reader = new ReaderCtor();
  const byteLength = blob.size;
  return {
    byteLength,
    readAt(offset: number, length: number): Uint8Array {
      if (offset >= byteLength || length <= 0) {
        return new Uint8Array(0);
      }
      const end = Math.min(byteLength, offset + length);
      const buffer = reader.readAsArrayBuffer(blob.slice(offset, end));
      return new Uint8Array(buffer);
    },
  };
}

/**
 * Wraps an Origin Private File System `FileSystemSyncAccessHandle` in a zero-copy synchronous
 * random-access `ByteSource`.
 *
 * Must be called inside a Dedicated Web Worker. Callers remain responsible for calling
 * `handle.close()` after the opened `Document` has been freed.
 */
export function createOpfsSource(handle: OpfsSyncAccessHandle): ByteSource {
  const byteLength = handle.getSize();
  return {
    byteLength,
    readAt(offset: number, length: number): Uint8Array {
      if (offset >= byteLength || length <= 0) {
        return new Uint8Array(0);
      }
      const toRead = Math.min(length, byteLength - offset);
      const out = new Uint8Array(toRead);
      const n = handle.read(out, { at: offset });
      return n === toRead ? out : out.subarray(0, n);
    },
  };
}

/**
 * Wraps an in-memory `Uint8Array` in a `ByteSource` (useful for tests or custom adapters).
 */
export function createMemorySource(bytes: Uint8Array): ByteSource {
  return {
    byteLength: bytes.byteLength,
    readAt(offset: number, length: number): Uint8Array {
      if (offset >= bytes.byteLength || length <= 0) {
        return new Uint8Array(0);
      }
      const end = Math.min(bytes.byteLength, offset + length);
      return bytes.subarray(offset, end);
    },
  };
}
