---
slug: "browser"
title: "Browser & React"
description: "Render Microsoft Word (.docx) documents directly in the browser with WebAssembly using @f-office/docs-react, @f-office/docs, and @f-office/core."
section: "SDKs"
order: 6
---

F-Office compiles to WebAssembly so web apps can open, search, render, and export `.docx` files completely client-side with zero server uploads. Try it live in the [Word to PDF converter](https://f-office.org/word-to-pdf).

## Packages

| Package                | Purpose                                                                                                        |
| ---------------------- | -------------------------------------------------------------------------------------------------------------- |
| `@f-office/docs-react` | Full React 19 viewer (`<DocsApp />`), composable primitives (`<DocsProvider>`), and headless `<FOfficeDocs />` |
| `@f-office/docs`       | Framework-agnostic `<f-office-docs>` web component                                                             |
| `@f-office/core`       | Low-level WebAssembly renderer (`Renderer`, Web Worker client, PDF export, text search)                        |

## React 19 full viewer (`<DocsApp />`)

```sh
npm install @f-office/docs-react @f-office/docs @f-office/core react react-dom
```

```tsx
import { DocsApp } from "@f-office/docs-react";
import "@f-office/docs-react/styles.css";

export function ViewerPage() {
  return (
    <div style={{ height: "100dvh" }}>
      <DocsApp syncDocumentTitle />
    </div>
  );
}
```

## Headless React wrapper (`<FOfficeDocs />`)

Embed a document canvas without menus or toolbar chrome:

```tsx
import { FOfficeDocs } from "@f-office/docs-react";

export function EmbeddedDoc({ file }: { file: File }) {
  return (
    <div style={{ height: "80vh" }}>
      <FOfficeDocs
        source={file}
        zoom="fit-width"
        onPagesChange={({ pageCount, complete }) =>
          console.log(`${pageCount}${complete ? "" : "…"} pages`)
        }
      />
    </div>
  );
}
```

## Low-level engine (`@f-office/core`)

Use `@f-office/core` directly in browsers or Node.js 20+, or run it off the main thread with `@f-office/core/worker`:

```ts
import { init, Renderer, loadFontsFor } from "@f-office/core";

await init();

const renderer = new Renderer();
await loadFontsFor(renderer, docxBytes, async (family) => {
  return fetchFontFamily(family);
});

using doc = renderer.openDocx(docxBytes);
using page = doc.renderPage(0, 96 * (globalThis.devicePixelRatio ?? 1));
canvasCtx.putImageData(page.toImageData(), 0, 0);

const pdfBytes = doc.writePdf();
```

## Vite bundler & CSP configuration

Exclude `@f-office/core` from dependency pre-bundling in `vite.config.ts` so Vite preserves the `.wasm` asset URL:

```ts
export default {
  optimizeDeps: { exclude: ["@f-office/core"] },
};
```

For apps running under a strict Content Security Policy:

```text
script-src 'self' 'wasm-unsafe-eval';
worker-src 'self' blob:;
connect-src 'self' https://cdn.compatifont.com;
```

## Browser requirements

Requires WebAssembly SIMD128 (Chrome 91+, Firefox 89+, Safari 16.4+, Node.js 20+). For phones or low-RAM tabs, open files with `{ limits: "mobile" }` and use `createRecyclableWorkerRenderer` from `@f-office/core/worker` so WebAssembly memory is returned to the OS when documents close.
