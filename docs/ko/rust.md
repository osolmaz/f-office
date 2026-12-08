---
slug: "rust"
title: "Rust 라이브러리"
description: "Rust 서비스에 F-Office를 임베드해 Word 문서를 레이아웃하고, 경고를 검사하며, PDF 또는 래스터 페이지 이미지로 내보냅니다."
section: "SDK"
order: 5
---

`f-office` 크레이트는 C 의존성이나 외부 오피스 제품군 없이 Rust 애플리케이션에서 Word 레이아웃, PDF 내보내기, 문서 편집 기능에 직접 접근할 수 있게 해줍니다.

## 설치

```sh
cargo add f-office
```

## 문서 열기, 경고 검사 및 PDF 쓰기

라이브러리에는 폰트 파일이 포함되어 있지 않으므로, 로컬 폰트나 Compatifont 폰트 파일을 우선순위대로 `FontDatabase`에 로드합니다.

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

## 신뢰할 수 없는 입력과 안전 제한

외부 사용자가 업로드한 `.docx` 파일을 처리할 때는 `Options.limits`를 강화해 과도하게 큰 패키지나 깊게 중첩된 XML을 명확한 오류와 함께 즉시 중단하세요.

```rust
use f_office::Options;

let mut options = Options::default();
options.limits.max_total_size = 64 << 20; // 압축 해제 패키지 크기 상한 64 MiB
options.limits.xml.max_depth = 64;
```

## 폰트 해석 우선순위

`FontDatabase`에서는 굵기와 기울기가 동일한 서체가 여럿 있을 때 먼저 추가된 파일이 우선합니다. 줄 너비를 일치시키면서 자동 폴백을 적용하려면 라이선스가 있는 Windows 또는 기업 폰트를 먼저 추가하고, 오픈 Compatifont 폰트를 그다음에 추가하세요.
