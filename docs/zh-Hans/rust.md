---
slug: "rust"
title: "Rust 库"
description: "在 Rust 服务中嵌入 F-Office，实现 Word 文档排版、检查警告以及导出 PDF 或光栅页面图像。"
section: "SDK"
order: 5
---

`f-office` crate 让 Rust 应用能够直接调用 Word 排版、PDF 导出和文档编辑能力，零 C 语言依赖，也无需安装外部办公套件。

## 安装

```sh
cargo add f-office
```

## 打开文档、检查警告并写出 PDF

该库不内置字体文件——请按优先级顺序将本地字体或 Compatifont 字体文件加载到 `FontDatabase` 中：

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

## 不可信输入与安全限制

处理来自外部用户上传的 `.docx` 文件时，应收紧 `Options.limits`，确保超大文档包或过深嵌套的 XML 能够立即中止并返回清晰错误：

```rust
use f_office::Options;

let mut options = Options::default();
options.limits.max_total_size = 64 << 20; // 64 MiB 未压缩文档包上限
options.limits.xml.max_depth = 64;
```

## 字体解析优先级

在 `FontDatabase` 中，当两个字体具有相同的字重和倾斜样式时，先加载的文件优先匹配。如果你希望在保持一致行宽的前提下实现自动回退，请先添加已获授权的 Windows 或企业字体，再添加开源的 Compatifont 字体。
