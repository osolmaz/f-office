---
slug: "rust"
title: "Rust ライブラリ"
description: "Rust サービスに F-Office を組み込み、Word ドキュメントのレイアウト、警告の検査、PDF やラスタ画像の書き出しを行います。"
section: "SDK"
order: 5
---

`f-office` クレートを使うと、C ライブラリへの依存や外部オフィススイートなしで、Rust アプリケーションから Word レイアウト、PDF エクスポート、ドキュメント編集を直接利用できます。

## インストール

```sh
cargo add f-office
```

## ドキュメントを開き、警告を確認して PDF を書き出す

ライブラリにはフォントファイルが同梱されていないため、ローカルフォントや Compatifont のフォントファイルを優先順位どおりに `FontDatabase` へ読み込んでください。

```rust
use f_office::{Document, FontDatabase, Options, Warned};
use std::error::Error;

fn render_to_pdf(docx_path: &str, pdf_path: &str) -> Result<(), Box<dyn Error>> {
    let mut fonts = FontDatabase::new();
    fonts.add_files(&[
        "/path/to/fonts/CelebornCF-Regular.ttf".into(),
        "/path/to/fonts/CelebornCF-Bold.ttf".into(),
    ])?;

    let docx = std::fs::read(docx_path)?;
    let Warned {
        value: document,
        warnings,
    } = Document::open(&docx, &fonts, &Options::default())?;

    for (warning, count) in warnings.iter() {
        eprintln!("{warning} ({count} times)");
    }

    for page in document.pages() {
        println!("{:?} by {:?}", page.width, page.height);
    }

    let pdf = document.write_pdf(&fonts)?.value;
    std::fs::write(pdf_path, pdf)?;
    Ok(())
}
```

## 信頼できない入力と安全上限

外部ユーザーからアップロードされた `.docx` を処理する際は、`Options.limits` を厳しく設定し、過大なパッケージや深くネストされた XML を明確なエラーで即座に停止させてください。

```rust
use f_office::Options;

let mut options = Options::default();
options.limits.max_total_size = 64 << 20; // 非圧縮パッケージの上限を 64 MiB に設定
options.limits.xml.max_depth = 64;
```

## フォント解決の優先順位

`FontDatabase` では、同じウェイトと傾きを持つ書体が複数ある場合、先に追加されたファイルが優先されます。行幅を一致させながら自動フォールバックさせたい場合は、ライセンス済みの Windows フォントや企業フォントを先頭に追加し、その後にオープンな Compatifont フォントを追加してください。
