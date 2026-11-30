# @f-office/viewer

Drop-in browser DOCX viewer built on [`@f-office/wasm`](https://www.npmjs.com/package/@f-office/wasm).

Features:
- **Tiled viewport rendering** — renders only visible device-pixel tiles (`renderRegion`) with bounded LRU tile eviction so large documents stay smooth on desktop and mobile.
- **Zero-copy `File` / `Blob` / OPFS opening** — reads archives on demand inside a Web Worker via `File.slice()` or OPFS `FileSystemSyncAccessHandle` without copying the full file into WebAssembly linear memory.
- **Automatic Web Worker recycling** — reclaims WebAssembly linear memory when memory grows past a configurable threshold and transparently replays loaded fonts.
- **On-demand font loading** — fetches only fonts requested by the document (including glyph-fallback families) using a custom `FontFetcher` or optional [`@compatifont/fonts`](https://www.npmjs.com/package/@compatifont/fonts).
- **Zoom, fit modes, selectable text layer, outline, and streaming PDF export**.
- **Framework-agnostic** — use `createDocxViewer(container, options)` or the `<f-office-viewer>` custom element.

## Install

```bash
npm install @f-office/viewer @f-office/wasm @compatifont/fonts
```

## Quick start

```ts
import { createDocxViewer } from "@f-office/viewer";
import { createFontFetcher } from "@compatifont/fonts";

const viewer = createDocxViewer(document.getElementById("viewer")!, {
  fontFetcher: createFontFetcher(),
  zoom: "fit-width",
  limits: "mobile",
});

// Open a File from <input type="file"> with zero full-file copy into WASM:
const info = await viewer.open(file);
console.log(`Loaded ${info.pageCount} pages`);

// Export to PDF using streaming WASM output:
const pdfBlob = await viewer.exportPdf();
```

## Custom element

```ts
import { defineViewerElement } from "@f-office/viewer/element";

defineViewerElement();
```

```html
<f-office-viewer src="/docs/report.docx" zoom="fit-width" style="height: 80vh"></f-office-viewer>
```

## License

Apache-2.0. See `LICENSE` and `NOTICE`.
