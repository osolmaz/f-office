---
slug: "browser"
title: "Browser & React"
description: "Rendern Sie Microsoft-Word-Dokumente (.docx) per WebAssembly direkt im Browser mit @f-office/docs-react, @f-office/docs und @f-office/core."
section: "SDKs"
order: 6
---

F-Office kompiliert zu WebAssembly, sodass Webanwendungen `.docx`-Dateien vollständig clientseitig öffnen, durchsuchen, rendern und exportieren können – ohne Server-Uploads. Probieren Sie es live im [Word-zu-PDF-Konverter](https://f-office.org/de/word-to-pdf) aus.

## Pakete

| Paket                  | Zweck                                                                                                                  |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `@f-office/docs-react` | Vollständiger React-19-Viewer (`<DocsApp />`), kombinierbare Bausteine (`<DocsProvider>`) und Headless-Komponente `<FOfficeDocs />` |
| `@f-office/docs`       | Framework-unabhängige Web Component `<f-office-docs>`                                                                  |
| `@f-office/core`       | Low-Level-WebAssembly-Renderer (`Renderer`, Web-Worker-Client, PDF-Export, Textsuche)                                  |

## Vollständiger React-19-Viewer (`<DocsApp />`)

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

## Headless-React-Wrapper (`<FOfficeDocs />`)

Betten Sie einen Dokument-Canvas ohne Menüs oder Werkzeugleisten ein:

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

## Low-Level-Engine (`@f-office/core`)

Nutzen Sie `@f-office/core` direkt im Browser oder in Node.js 20+, oder führen Sie die Engine mit `@f-office/core/worker` außerhalb des Main-Threads aus:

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

## Vite-Bundler- & CSP-Konfiguration

Schließen Sie `@f-office/core` in `vite.config.ts` vom Dependency-Pre-Bundling aus, damit Vite die `.wasm`-Asset-URL beibehält:

```ts
export default {
  optimizeDeps: { exclude: ["@f-office/core"] },
};
```

Für Anwendungen unter einer strikten Content Security Policy:

```text
script-src 'self' 'wasm-unsafe-eval';
worker-src 'self' blob:;
connect-src 'self' https://cdn.compatifont.com;
```

## Browser-Anforderungen

Erfordert WebAssembly SIMD128 (Chrome 91+, Firefox 89+, Safari 16.4+, Node.js 20+). Auf Smartphones oder in Tabs mit wenig Arbeitsspeicher öffnen Sie Dateien mit `{ limits: "mobile" }` und nutzen `createRecyclableWorkerRenderer` aus `@f-office/core/worker`, damit WebAssembly-Speicher beim Schließen von Dokumenten an das Betriebssystem zurückgegeben wird.
