---
slug: ""
title: "クイックスタート"
description: "F-Office をインストールし、1 分以内に Microsoft Word（.docx）ドキュメントの変換・検査・編集を始めましょう。"
section: "はじめに"
order: 1
---

F-Office は、Microsoft Word（`.docx`）ドキュメントを開き、編集し、Microsoft Word と同じ改ページ・改行位置で PDF、ページ画像、ブラウザキャンバスへレンダリングします。MIT ライセンスで提供される無料のオープンソースソフトウェアであり、Microsoft のライセンスや Windows 環境は不要です。

## CLI をインストール

お使いのプラットフォームまたはパッケージマネージャーに合わせて選択してください。

### macOS & Linux

```sh
curl -LsSf https://f-office.org/install.sh | sh
```

### Windows（PowerShell）

```powershell
iex (irm https://f-office.org/install.ps1)
```

### Rust（`cargo-binstall` または `cargo`）

```sh
cargo binstall f-office-cli
# またはソースからビルド:
cargo install f-office-cli
```

## 最初の 60 秒

空のドキュメントを作成し、ブロックアドレスを読み取り、PDF や PNG に変換して構造を検証します。

```sh
# 1. 空の .docx ファイルを作成
foffice new report.docx --page letter

# 2. 段落や表をアドレス付きで一覧表示（p1, t1/r1/c1/p1, ...）
foffice read report.docx

# 3. PDF またはページ PNG としてレンダリング
foffice convert report.docx --to pdf --outdir out
foffice convert report.docx --to png --pages 1 --dpi 144 --outdir out

# 4. OOXML の構造と参照整合性を検証
foffice check report.docx
```

## 用途に合った連携方法を選ぶ

| インターフェース         | パッケージ / コマンド                    | 最適な用途                                                                 |
| ------------------------ | ---------------------------------------- | -------------------------------------------------------------------------- |
| **CLI**                  | `foffice`                                | `.docx` の PDF/PNG 変換、スクリプトによる編集、視覚的差分比較、CI での検証 |
| **コーディングエージェント（MCP）** | `foffice mcp --allow .`                  | Claude Code、Cursor、Codex に構造化された Word の読み取り・編集・レンダリングツールを提供 |
| **Rust ライブラリ**      | `cargo add f-office`                     | レイアウト、PDF エクスポート、DOCX 編集を Rust サービスに直接組み込む      |
| **ブラウザ & React**     | `@f-office/docs-react`, `@f-office/core` | WebAssembly を使いブラウザ上で `.docx` ファイルをローカルにレンダリング    |
| **機能マトリクス**       | [機能カバレッジ](https://f-office.org/dev/features) | Word 機能、グラフ、数式、各種文字体系の対応状況を詳しく確認                |

## Microsoft Word との比較検証

特定の `.docx` ファイルが Windows 版 Microsoft Word と比べて F-Office でどうレンダリングされるか確認したい場合は、[Fidelity Check](https://f-office.org/check) にファイルをドロップしてページ単位のピクセル比較を行えます。また、[F-Office Docs](https://f-office.org/docs) でブラウザ上のローカルレンダリングを試すこともできます。
