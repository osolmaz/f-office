---
slug: "browser"
title: "ブラウザ & React"
description: "@f-office/docs-react、@f-office/docs、@f-office/core と WebAssembly で Microsoft Word（.docx）をブラウザ上で直接レンダリングします。"
section: "SDK"
order: 6
---

F-Office は WebAssembly にコンパイルされるため、Web アプリはサーバーへのアップロードなしで `.docx` ファイルの読み込み・検索・レンダリング・エクスポートをすべてクライアント側で完結できます。[Word から PDF への変換ツール](https://f-office.org/ja/word-to-pdf)で実際の動作を試せます。

## パッケージ

| パッケージ             | 用途                                                                                                                    |
| ---------------------- | ----------------------------------------------------------------------------------------------------------------------- |
| `@f-office/docs-react` | フル機能の React 19 ビューア（`<DocsApp />`）、組み合わせ可能なプリミティブ（`<DocsProvider>`）、ヘッドレス `<FOfficeDocs />` |
| `@f-office/docs`       | フレームワーク非依存の `<f-office-docs>` Web コンポーネント                                                             |
| `@f-office/core`       | 低レベル WebAssembly レンダラー（`Renderer`、Web Worker クライアント、PDF エクスポート、テキスト検索）                  |

## React 19 フルビューア（`<DocsApp />`）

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

## ヘッドレス React ラッパー（`<FOfficeDocs />`）

メニューやツールバーなしでドキュメントキャンバスだけを埋め込めます。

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

## 低レベルエンジン（`@f-office/core`）

ブラウザや Node.js 20+ で `@f-office/core` を直接利用するか、`@f-office/core/worker` を使ってメインスレッド外で実行できます。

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

## Vite バンドラーと CSP 設定

Vite が `.wasm` アセット URL を正しく保持できるよう、`vite.config.ts` の依存関係事前バンドルから `@f-office/core` を除外してください。

```ts
export default {
  optimizeDeps: { exclude: ["@f-office/core"] },
};
```

厳格な Content Security Policy（CSP）環境でアプリを動かす場合は、次を設定します。

```text
script-src 'self' 'wasm-unsafe-eval';
worker-src 'self' blob:;
connect-src 'self' https://cdn.compatifont.com;
```

## ブラウザ要件

WebAssembly SIMD128 が必要です（Chrome 91+、Firefox 89+、Safari 16.4+、Node.js 20+）。スマートフォンや省メモリ環境では `{ limits: "mobile" }` を指定してファイルを開き、`@f-office/core/worker` の `createRecyclableWorkerRenderer` を使うことで、ドキュメントを閉じた際に WebAssembly メモリを OS へ返却できます。
