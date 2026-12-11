# `@f-office/docs`

Drop-in browser **F-Office Docs** Web Component (`<f-office-docs>` and `FOfficeDocs`) backed by the pure-Rust `f-office-docs` session engine and the unified `@f-office/core` WebAssembly module:

- Progressive Page-1-first loading: parses the DOCX once, renders Page 1 immediately while laying out remaining pages in short non-blocking worker slices, and emits structured `progress` and `pageschange` updates (including automatic invalidation when multi-pass fields like `NUMPAGES` resolve).
- Word-grade text selection, mobile touch handles, RTL/ligature/hyphenation hit-testing, lazy CJK/SE-Asian word-break dictionaries, hyperlinks, outline panel, accessible reading layer, and vector PDF export.
- HiDPI DPI cap (`MAX_PAGE_SIDE = 4096`, `MAX_PAGE_PIXELS = 12M`), 64M-pixel hot page budget, zero-blank downscaled scroll-back previews, `requestAnimationFrame`-coalesced scroll updates, and on-demand mobile-friendly print copies.
- Native-feeling 2-finger touch pinch and trackpad/Ctrl+wheel zoom.
- On-demand verified Compatifont CDN font loading (`https://cdn.compatifont.com/v0.3.0`) by default, or custom `FontFetcher` / `@compatifont/fonts`.

Defaults to `chrome="none"` (hiding both the built-in header bar and the floating outline toggle button; set `outline-button` / `outlineButton: true` to show only the floating outline toggle) and `readOnly: true` so embeds stay headless and interactive editing lands additively with no breaking API changes. For a full Google Docs–style React 19 UI (menus, toolbar, dialogs, composable provider), see [`@f-office/docs-react`](../docs-react/README.md).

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
  onProgress: (p) => console.log(p.stage, p.fraction, `${p.pagesReady} pages ready`),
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

### Progressive loading events

`<f-office-docs>` opens as soon as Page 1 is laid out and continues streaming remaining pages in the background:

- `open`: fires when Page 1 is ready (`detail: { pageCount, zoomSteps, headings, complete, empty }`).
- `pageschange`: fires as more pages arrive (`detail: { pageCount, headings, complete, empty }`).

`empty` is `true` once the layout is complete and no page draws anything, as in a new document
with one empty paragraph.

### A hint over an empty document

While the open document is empty, the element shows its child with `slot="empty-document"` over
the first page, and hides it as soon as the document has content. The hint is not part of the
document: it never reaches the file, its text or its PDF. Its box is the first page, with a
padding of one inch and grey 11-point text by default, and the CSS variable `--f-office-pt` is
one point of the page at the current zoom, so that a style can scale with the page:

```html
<f-office-docs src="/new.docx">
  <p slot="empty-document">This is a new document. Your agent writes in it.</p>
</f-office-docs>
```
- `progress`: fires across `engine`, `scan`, `fonts`, `layout`, and `render` stages (`detail: OpenProgress` with `stage`, `loaded`, `total`, `fraction`, `pagesReady`, and `complete`).
- `fidelitychange`: fires when layout finishes with a typed `FidelityReport` (`exact` | `approximate` | `degraded`, per-font match status, missing-glyph groups, and render omissions) or `null` when closed (also readable via `el.fidelity` / `docs.fidelity`).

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

Licensed under `MIT`.
