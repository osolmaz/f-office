---
slug: "fonts"
title: "フォントとオープンフォント"
description: "F-Office によるフォント解決の仕組み、Compatifont による Microsoft Word 互換の改行再現、欠損フォントの通知について説明します。"
section: "ガイド"
order: 4
---

2 つのレンダラーがまったく同じ位置で改行・改ページを行うには、まったく同じグリフ幅を計測する必要があります。Microsoft Word の標準フォント（Calibri、Cambria、Aptos、Arial、Times New Roman など）は Windows および Office にのみ付属するため、F-Office は SIL Open Font License で提供される無料のメトリクス互換オープンフォントファミリーである [Compatifont](https://compatifont.com) と組み合わせて動作します。

## CLI におけるフォント読み込み順序

`foffice` がドキュメントを開く際、フォントは次の決定論的な優先順位で読み込まれます。

1. **明示的に指定されたフォルダ（`--fonts <DIR>`）：** 最優先です。サブフォルダもスキャンされます（シンボリックリンクはたどりません）。
2. **システムフォントフォルダ：** マシンに Microsoft Word のフォントがすでにインストールされている場合、F-Office は自動的にそれらを使用します。
3. **ドキュメント埋め込みフォント：** `.docx` 内部（`fontTable.xml`）に格納された難読化解除済みの OpenType/TrueType フォント。
4. **組み込み Compatifont オープンフォント：** 要求された Word フォントファミリーがマシンに存在しない場合に使用され、Word と同じ文字幅と改行位置を維持します。

```sh
# カスタムフォントやライセンス済み企業フォントを最優先で指定
foffice convert deck-brief.docx --to pdf --fonts ./company-fonts --outdir out
```

## 同梱の Compatifont オープンフォント

Compatifont は、主要な Microsoft Word フォントファミリーに対するメトリクス互換の SIL OFL 代替フォントを提供します。

| Word フォント                      | オープンフォント代替                        | 備考                                   |
| ---------------------------------- | ------------------------------------------- | -------------------------------------- |
| Calibri                            | Celeborn CF                                 | 同一の文字幅と改行位置                 |
| Cambria / Cambria Math             | Caladea CF / Cambria Math CF                | 本文および OMML 数式のメトリクス       |
| Arial / Arial Narrow / Arial Black | Arimo CF / Arimo Narrow CF / Arimo Black CF | サンセリフファミリーを網羅             |
| Times New Roman                    | Tinos CF                                    | セリフ本文のメトリクス                 |
| Aptos / Aptos Display              | Aptos-compatible CF                         | 最新 Office のデフォルトテーマフォント |
| Courier New                        | Liberation Mono / Cousine CF                | 等幅フォントの幅一致                   |
| Georgia, Segoe UI, Comic Sans MS   | Compatifont オープン代替フォント            | メトリクス互換書体                     |
| Symbol / Wingdings / Webdings      | オープンシンボル代替フォント                | 箇条書き記号やシンボルの送り幅を維持   |

## フォント置換の警告

F-Office は通知なしに暗黙でフォントを差し替えることはありません。ドキュメントが要求したフォントファミリーが利用できず別の書体にフォールバックした場合、CLI では `stderr` に、Rust ライブラリやブラウザ API では `Warned.warnings` 内に `font-substituted` 警告を出力します。

## Rust およびブラウザアプリでのフォント利用

- **Rust ライブラリ（`f-office`）：** コアクレートはフォントバイナリを同梱しません。独自のフォルダまたは Compatifont フォントファイルを優先順位どおりに `FontDatabase` へ読み込んでください。
- **ブラウザ（`@f-office/core` / `@f-office/docs`）：** ブラウザにはシステムフォントフォルダがありません。ビューアと `@compatifont/fonts`、セルフホストした `.ttf`/`.otf`/`.woff2` ファイル、または `https://cdn.compatifont.com` を組み合わせて使用してください。OpenType テーブルとカーニングを保つため、Web 用にサブセット化されたものではなくフルテーブルの WOFF2 ファイルを使用してください。
