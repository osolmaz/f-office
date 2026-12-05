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

Compose your own header (brand links, Next.js / React Router `<Link>`, site navigation) using `<DocsProvider>` and the exported header primitives (`<DocsTitle />` includes the quiet header fidelity indicator automatically):

```tsx
import {
  DocsCanvas,
  DocsDialogs,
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

## In-app Word comparison (`reportFidelity`)

`<DocsApp />` and `<DocsProvider>` include an opt-in **Compare with Word…** dialog inside the Document Fidelity popover and the **Help** menu. Nothing leaves the browser until the user confirms submission, and third-party embeds default to `private` visibility (30-day auto-delete with instant erase):

```tsx
// Hide reporting controls in air-gapped or enterprise deployments
<DocsApp reportFidelity={false} />

// Or route reports to your own handler or custom endpoint
<DocsApp
  reportFidelity={{
    defaultAccessMode: "private",
    onReport: async (ctx) => myUpload(ctx.name, ctx.bytes, ctx.note),
  }}
/>
```

## License

Licensed under `MIT`.
