---
slug: "browser"
title: "Navegador y React"
description: "Renderiza documentos de Microsoft Word (.docx) en el navegador con WebAssembly usando @f-office/docs-react, @f-office/docs y @f-office/core."
section: "SDK"
order: 6
---

F-Office se compila a WebAssembly para que las aplicaciones web puedan abrir, buscar, renderizar y exportar archivos `.docx` íntegramente en el cliente, sin subir archivos a ningún servidor. Pruébalo en directo en el [conversor de Word a PDF](https://f-office.org/es/word-to-pdf).

## Paquetes

| Paquete                | Propósito                                                                                                        |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------- |
| `@f-office/docs-react` | Visor completo para React 19 (`<DocsApp />`), primitivas componibles (`<DocsProvider>`) y `<FOfficeDocs />` sin interfaz |
| `@f-office/docs`       | Componente web `<f-office-docs>` independiente de framework                                                      |
| `@f-office/core`       | Motor de renderizado WebAssembly de bajo nivel (`Renderer`, cliente Web Worker, exportación a PDF y búsqueda de texto) |

## Visor completo para React 19 (`<DocsApp />`)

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

## Envoltorio sin interfaz para React (`<FOfficeDocs />`)

Incrusta un lienzo de documento sin menús ni barras de herramientas:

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

## Motor de bajo nivel (`@f-office/core`)

Usa `@f-office/core` directamente en navegadores o en Node.js 20+, o ejecútalo fuera del hilo principal con `@f-office/core/worker`:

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

## Configuración de Vite y CSP

Excluye `@f-office/core` del preempaquetado de dependencias en `vite.config.ts` para que Vite conserve la URL del recurso `.wasm`:

```ts
export default {
  optimizeDeps: { exclude: ["@f-office/core"] },
};
```

Para aplicaciones que se ejecutan bajo una Content Security Policy estricta:

```text
script-src 'self' 'wasm-unsafe-eval';
worker-src 'self' blob:;
connect-src 'self' https://cdn.compatifont.com;
```

## Requisitos del navegador

Requiere WebAssembly SIMD128 (Chrome 91+, Firefox 89+, Safari 16.4+, Node.js 20+). En teléfonos o pestañas con poca memoria RAM, abre los archivos con `{ limits: "mobile" }` y usa `createRecyclableWorkerRenderer` de `@f-office/core/worker` para que la memoria de WebAssembly se devuelva al sistema operativo al cerrar los documentos.
