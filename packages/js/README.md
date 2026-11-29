# `@f-office/wasm`

Render and convert DOCX documents to pixels and PDF with Microsoft Word's pagination in browsers and Node.js.

## Install

```sh
npm install @f-office/wasm
```

## Quickstart (Browser or Node.js)

```ts
import { init, Renderer, loadFontsFor } from "@f-office/wasm";

await init();

const renderer = new Renderer();
await loadFontsFor(renderer, docxBytes, async (family) => {
  // Fetch TTF/OTF bytes for `family` from @compatifont/fonts, your CDN, or local storage.
  return fetchFontFamily(family);
});

using doc = renderer.openDocx(docxBytes, { target: "word-win" });
console.log("pages:", doc.pageCount());

// Render page 0 at screen DPI
using page = doc.renderPage(0, 96 * (globalThis.devicePixelRatio ?? 1));
canvasCtx.putImageData(page.toImageData(), 0, 0);

// Export the entire document as a PDF
const pdfBytes = doc.writePdf();
```

If your environment does not support `using` (`Symbol.dispose`), call `page.free()`, `doc.free()`, and `renderer.free()` in `finally` blocks.

## Web Worker usage

Keep layout and rasterization off the main browser thread using `@f-office/wasm/worker`:

```ts
import { createWorkerRenderer } from "@f-office/wasm/worker";

const worker = new Worker(new URL("@f-office/wasm/worker", import.meta.url), {
  type: "module",
});
const client = createWorkerRenderer(worker);

await client.init();
await client.addFont(fontBytes);
const doc = await client.openDocx(docxBytes, { target: "word-win" });
const page = await client.renderPage(doc.id, 0, 96 * devicePixelRatio);
ctx.putImageData(new ImageData(page.pixels, page.width, page.height), 0, 0);
const pdf = await client.writePdf(doc.id);
await client.closeDocx(doc.id);
```

## Mobile & low-RAM guidance

WebAssembly linear memory can grow but never shrink. For phones and memory-constrained browser tabs:

- Open files with `{ limits: "mobile" }` to enforce bounded part, total, and XML node limits cleanly.
- Render only visible viewport tiles with `doc.renderRegion(pageIndex, { x, y, width, height }, dpi)` instead of full high-DPI pages.
- Use `createRecyclableWorkerRenderer(() => new Worker(...), { recycleAboveBytes: 128 * 1024 * 1024 })` from `@f-office/wasm/worker` so WASM linear memory is transparently returned to the OS when documents are closed.

## Bundler notes

- **Vite**: add `@f-office/wasm` to `optimizeDeps.exclude` in `vite.config.ts` so Vite preserves the `.wasm` asset URL:
  ```ts
  export default {
    optimizeDeps: { exclude: ["@f-office/wasm"] },
  };
  ```
- **Targets**: `"word-win"` (Microsoft Word for Windows) is the default and only stable target in v0.1. Preview `"word-mac"` and `"word-web"` targets remain in the repository behind Cargo's `preview-targets` feature and are not enabled in v0.1 builds.
- **Browser requirements**: WebAssembly SIMD128 (Chrome 91+, Firefox 89+, Safari 16.4+, Node.js 20+).
- **Fonts**: Browsers have no system font folder. Pair `@f-office/wasm` with the independent [Compatifont](https://github.com/osolmaz/compatifont) open fonts or your own font files.

## License

Dual-licensed under `MIT OR Apache-2.0`.
