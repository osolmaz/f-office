# `@f-office/docs`

Drop-in browser **F-Office Docs** Web Component (`<f-office-docs>` and `FOfficeDocs`) backed by the pure-Rust `f-office-docs` session engine and the unified `@f-office/core` WebAssembly module:

- Word-grade text selection, mobile touch handles, RTL/ligature/hyphenation hit-testing, lazy CJK/SE-Asian word-break dictionaries, hyperlinks, outline panel, accessible reading layer, and vector PDF export.
- HiDPI DPI cap (`MAX_PAGE_SIDE = 4096`, `MAX_PAGE_PIXELS = 12M`), 64M-pixel hot page budget, zero-blank downscaled scroll-back previews, `requestAnimationFrame`-coalesced scroll updates, and on-demand mobile-friendly print copies.
- Native-feeling 2-finger touch pinch and trackpad/Ctrl+wheel zoom.
- On-demand verified Compatifont CDN font loading (`https://cdn.compatifont.com/v0.1.2`) by default, or custom `FontFetcher` / `@compatifont/fonts`.

Defaults to `chrome="none"` and `readOnly: true` so embeds stay headless and interactive editing lands additively with no breaking API changes. For a full Google Docs–style React 19 UI (menus, toolbar, dialogs, composable provider), see [`@f-office/docs-react`](../docs-react/README.md).

## Install

```sh
npm install @f-office/docs @f-office/core
```

## Quickstart (TypeScript / JavaScript)

```ts
import { FOfficeDocs } from "@f-office/docs";

const docs = new FOfficeDocs(document.getElementById("doc-host")!, {
  readOnly: true,
  chrome: "none",
  zoom: "fit-width",
  onPageChange: (page, total) => console.log(`Page ${page + 1} / ${total}`),
  onZoomChange: (zoom) => console.log(`Zoom ${Math.round(zoom * 100)}%`),
});

await docs.open(file);

// Lazy per-page highlights + rect-targeted scroll
docs.setHighlights([
  {
    id: "note-1",
    page: 0,
    rects: [{ left: 72, top: 72, width: 120, height: 14 }],
    kind: "note",
  },
]);
docs.scrollTo(0, { left: 72, top: 72, width: 120, height: 14 }, { block: "center" });

// Export vector PDF
const pdfBlob = await docs.exportPdf();

// Clean up worker and DOM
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
  chrome="full"
  read-only="true"
  style="height: 80vh"
></f-office-docs>
```

## Headless React 19 snippet

```tsx
import { useEffect, useRef } from "react";
import { FOfficeDocs, type DocsSource } from "@f-office/docs";

export function DocCanvas({ source }: { source: DocsSource }) {
  const hostRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const host = hostRef.current;
    if (!host) return;
    const docs = new FOfficeDocs(host, { zoom: "fit-width" });
    void docs.open(source);
    return () => void docs.destroy();
  }, [source]);
  return <div ref={hostRef} style={{ height: "80vh" }} />;
}
```

For the full Google Docs–style React 19 UI (menus, toolbar, dialogs, `<DocsProvider>`), install `@f-office/docs-react`.

## Content Security Policy (CSP)

```text
script-src 'self' 'wasm-unsafe-eval';
worker-src 'self' blob:;
connect-src 'self' https://cdn.compatifont.com;
```

## License

Licensed under `Apache-2.0`.
