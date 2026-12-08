---
slug: "rust"
title: "Rust Kütüphanesi"
description: "Word belgelerini mizanpajlamak, uyarıları incelemek ve PDF veya raster sayfa görüntüleri dışa aktarmak için F-Office'i Rust servislerine gömün."
section: "SDK'ler"
order: 5
---

`f-office` paketi, Rust uygulamalarına sıfır C bağımlılığı ve harici bir ofis paketi gerektirmeden Word mizanpajı, PDF dışa aktarma ve belge düzenleme özelliklerine doğrudan erişim sağlar.

## Kurulum

```sh
cargo add f-office
```

## Açma, uyarıları inceleme ve PDF yazma

Kütüphane yazı tipi dosyalarını paketlemez — yerel veya Compatifont yazı tipi dosyalarınızı öncelik sırasına göre `FontDatabase` içine yükleyin:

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

## Güvenilmeyen girdiler ve güvenlik sınırları

Dış kullanıcılardan gelen `.docx` yüklemelerini işlerken, aşırı büyük paketlerin veya çok derin iç içe geçmiş XML'lerin net bir hatayla anında durması için `Options.limits` ayarlarını sıkılaştırın:

```rust
use f_office::Options;

let mut options = Options::default();
options.limits.max_total_size = 64 << 20; // Sıkıştırılmamış paket için 64 MiB sınırı
options.limits.xml.max_depth = 64;
```

## Yazı tipi çözümleme önceliği

`FontDatabase` içinde iki yazı tipi aynı stil ağırlığına ve eğime sahip olduğunda daha önce eklenen dosyalar öncelik kazanır. Eşleşen satır genişlikleriyle otomatik geri dönüş istiyorsanız, lisanslı Windows veya kurumsal yazı tiplerini ilk sıraya, açık Compatifont yazı tiplerini ikinci sıraya ekleyin.
