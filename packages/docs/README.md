# `@f-office/docs`

Drop-in browser **F-Office Docs** (`F-Docs`) component (`<f-office-docs>` and `FOfficeDocs`) built on `@f-office/core`: virtualized page scrolling, HiDPI tiled rendering with a bounded LRU tile cache, zoom/fit modes, selectable text layer, automatic Web Worker memory recycling, streaming PDF export, and on-demand `@compatifont/fonts` loading.

Defaults to `readOnly: true` while view-only so interactive editing lands additively with no breaking API changes.

## Install

```sh
npm install @f-office/docs @f-office/core @compatifont/fonts
```

## Quickstart (TypeScript / JavaScript)

```ts
import { FOfficeDocs } from "@f-office/docs";
import { createFontFetcher } from "@compatifont/fonts";

const docs = new FOfficeDocs(document.getElementById("doc-host")!, {
  readOnly: true,
  fontFetcher: createFontFetcher(),
  zoom: "fit-width",
  limits: "mobile",
  onPageChange: (page, total) => console.log(`Page ${page + 1} / ${total}`),
});

// Zero-copy File/Blob (File.slice()), Uint8Array, ArrayBuffer, or { opfsPath }
await docs.open(file);

// Whole-document search over the compact TextMap + lazy highlight overlay
const matches = await docs.search("agreement", { wholeWord: true });
docs.setHighlights(
  matches.map((m, i) => ({
    id: `hit-${i}`,
    page: m.page,
    rects: m.rects,
    kind: i === 0 ? "active" : "search",
  })),
);
if (matches[0]) {
  docs.scrollTo(matches[0].page, matches[0].rects[0], { behavior: "smooth" });
}

// Stream directly to a PDF Blob without holding a full WASM buffer
const pdfBlob = await docs.exportPdf();

// Clean up worker, canvases, and observers when done
await docs.destroy();
```

## Web Component (`<f-office-docs>`)

```ts
import { defineFOfficeDocsElement } from "@f-office/docs/element";
defineFOfficeDocsElement();
```

```html
<f-office-docs
  src="/contracts/sample.docx"
  zoom="fit-width"
  limits="mobile"
  read-only="true"
  style="height: 80vh"
></f-office-docs>
```

## Bundlers (Vite)

Exclude `@f-office/core` from Vite's dependency pre-bundler so the `.wasm` asset and module worker URL resolve intact:

```ts
export default {
  optimizeDeps: { exclude: ["@f-office/core"] },
};
```

## Content Security Policy (CSP)

When serving `<f-office-docs>` under a strict Content Security Policy:

```text
script-src 'self' 'wasm-unsafe-eval';
worker-src 'self' blob:;
connect-src 'self' https://cdn.compatifont.com;
```

- `'wasm-unsafe-eval'` allows WebAssembly compilation without JavaScript `'unsafe-eval'`.
- `worker-src` allows spawning the `@f-office/core/worker` module worker.
- `connect-src` should allow your font host (`https://cdn.compatifont.com` or `'self'` if self-hosted via `npx @compatifont/fonts sync`).

## License

Licensed under `Apache-2.0`.
