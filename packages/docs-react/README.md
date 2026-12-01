# `@f-office/docs-react`

React 19 components and composable Google Docs-style UI for F-Office Docs, backed by `@f-office/docs` and `@f-office/core`.

## Install

```sh
npm install @f-office/docs-react @f-office/docs @f-office/core react react-dom
```

## Full UI (`<DocsApp />`)

`<DocsApp />` and `<DocsCanvas />` stream long documents from Page 1, show a top progress bar (`role="progressbar"`) while loading, and display the growing page count (`Page 1 of N…`) until layout finishes:

```tsx
import { DocsApp } from "@f-office/docs-react";
import "@f-office/docs-react/styles.css";

export function Page() {
  return (
    <div style={{ height: "100dvh" }}>
      <DocsApp syncDocumentTitle />
    </div>
  );
}
```

## Custom header & navigation (`<DocsProvider>`)

Compose your own header (brand links, Next.js / React Router `<Link>`, site navigation) using `<DocsProvider>` and the exported header primitives (add `<DocsFidelityBanner />` below your `<header>` to show the dismissible banner when fonts fall back or content is degraded; `<DocsTitle />` includes the header fidelity indicator automatically):

```tsx
import {
  DocsCanvas,
  DocsDialogs,
  DocsFidelityBanner,
  DocsMark,
  DocsOpenButton,
  DocsOutlineButton,
  DocsPageControls,
  DocsProvider,
  DocsThemeButton,
  DocsTitle,
} from "@f-office/docs-react";
import "@f-office/docs-react/styles.css";

export function DocsRoute() {
  return (
    <div style={{ height: "100dvh" }}>
      <DocsProvider syncDocumentTitle>
        <header className="flex h-16 shrink-0 items-center gap-3 px-4">
          <a href="/" aria-label="Home">
            <DocsMark />
          </a>
          <DocsOutlineButton />
          <DocsTitle />
          <DocsPageControls />
          <DocsThemeButton />
          <DocsOpenButton />
        </header>
        <DocsFidelityBanner />
        <DocsCanvas />
        <DocsDialogs />
      </DocsProvider>
    </div>
  );
}
```

## Headless React 19 wrapper (`<FOfficeDocs />`)

For zero UI chrome (no header, menus, floating outline button, dialogs, or stylesheet required; pass `outlineButton` if you want the floating outline toggle), with optional `onProgress`, `onPagesChange`, and `onFidelityChange` callbacks:

```tsx
import { FOfficeDocs } from "@f-office/docs-react";

export function EmbeddedDoc({ file }: { file: File }) {
  return (
    <div style={{ height: "80vh" }}>
      <FOfficeDocs
        source={file}
        zoom="fit-width"
        onProgress={(p) => console.log(p.stage, p.fraction, p.pagesReady)}
        onPagesChange={({ pageCount, complete }) =>
          console.log(`${pageCount}${complete ? "" : "…"} pages`)
        }
        onFidelityChange={(report) => console.log(report?.level)}
      />
    </div>
  );
}
```

## License

Licensed under `Apache-2.0`.
