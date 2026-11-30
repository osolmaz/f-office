import type { FromWorker } from "./protocol.js";
import type { Drawing, Session } from "./session-calls.js";

/** Random-access byte slice reader callback passed to `Session.openSource` / `fontsNeededSource`. */
export type ReadAt = (offset: number, length: number) => Uint8Array;

/** Drawing payload posted from worker to main thread. */
export type DrawnMessage = Extract<FromWorker, { kind: "drawing" }>;

/** Threshold above which a closed/reopening worker is recycled to reclaim WASM linear memory. */
export const RECYCLE_MEMORY_BYTES = 128 * 1024 * 1024;

type FileReaderSyncCtor = new () => {
  readAsArrayBuffer: (blob: Blob) => ArrayBuffer;
};

/** Creates a synchronous slice reader over `blob` inside a Web Worker, or null outside workers. */
export function blobReader(blob: Blob): ReadAt | null {
  const Ctor = (
    globalThis as unknown as { FileReaderSync?: FileReaderSyncCtor }
  ).FileReaderSync;
  if (typeof Ctor !== "function") {
    return null;
  }
  const reader = new Ctor();
  return (offset, length) =>
    new Uint8Array(reader.readAsArrayBuffer(blob.slice(offset, offset + length)));
}

/** Extracts an `ArrayBuffer` from `drawing` without redundant cloning when `takePixels` exists. */
export function rawPixelsBuffer(drawing: Drawing): ArrayBuffer {
  const raw = drawing.takePixels ? drawing.takePixels() : drawing.pixels;
  if (raw.byteOffset === 0 && raw.byteLength === raw.buffer.byteLength) {
    return raw.buffer as ArrayBuffer;
  }
  return raw.slice().buffer;
}

/** Encoded drawing payload and its transferable objects. */
export type EncodedDrawing = {
  readonly message: DrawnMessage;
  readonly transfer: Transferable[];
};

/**
 * Turns a rendered WASM `Drawing` into a transferable message: decodes into a GPU-ready
 * `ImageBitmap` inside the worker when supported (async), or transfers raw RGBA `ArrayBuffer`
 * synchronously otherwise.
 */
export function encodeDrawing(
  page: number,
  dpi: number,
  drawing: Drawing,
  useImageBitmap = false,
): EncodedDrawing | Promise<EncodedDrawing> {
  const { width, height } = drawing;
  const pixels = rawPixelsBuffer(drawing);
  drawing.free?.();
  if (
    useImageBitmap &&
    typeof createImageBitmap === "function" &&
    typeof ImageData === "function" &&
    width > 0 &&
    height > 0 &&
    pixels.byteLength === width * height * 4
  ) {
    const image = new ImageData(new Uint8ClampedArray(pixels), width, height);
    return createImageBitmap(image).then((bitmap) => ({
      message: { kind: "drawing", page, dpi, width, height, bitmap },
      transfer: [bitmap],
    }));
  }
  return {
    message: { kind: "drawing", page, dpi, width, height, pixels },
    transfer: [pixels],
  };
}

/**
 * Streams PDF bytes out of WASM via `session.writePdfTo` (64 KiB chunks outside WASM linear
 * memory) when available, falling back to `session.pdf()`.
 */
export function streamPdf(session: Session): ArrayBuffer {
  if (!session.writePdfTo) {
    return session.pdf().slice().buffer;
  }
  const chunks: Uint8Array[] = [];
  let total = 0;
  session.writePdfTo((chunk) => {
    const copy = chunk.slice();
    chunks.push(copy);
    total += copy.byteLength;
  });
  const out = new Uint8Array(total);
  let offset = 0;
  for (const chunk of chunks) {
    out.set(chunk, offset);
    offset += chunk.byteLength;
  }
  return out.buffer;
}
