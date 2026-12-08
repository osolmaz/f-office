---
slug: ""
title: "Hızlı Başlangıç"
description: "F-Office'i kurun ve ilk Microsoft Word (.docx) belgenizi bir dakikadan kısa sürede dönüştürün, inceleyin veya düzenleyin."
section: "Başlangıç"
order: 1
---

F-Office, Microsoft Word (`.docx`) belgelerini Microsoft Word'ün kendi sayfalama ve satır sonu düzeniyle açar, düzenler ve PDF'lere, sayfa görüntülerine ve tarayıcı tuvallerine işler. MIT lisansı altında ücretsiz ve açık kaynaklıdır; Microsoft lisansı veya Windows kurulumu gerektirmez.

## CLI Kurulumu

Platformunuzu veya paket yöneticinizi seçin:

### macOS ve Linux

```sh
curl -LsSf https://f-office.org/install.sh | sh
```

### Windows (PowerShell)

```powershell
iex (irm https://f-office.org/install.ps1)
```

### Rust (`cargo-binstall` veya `cargo`)

```sh
cargo binstall f-office-cli
# veya kaynaktan derleyin:
cargo install f-office-cli
```

## İlk 60 saniyeniz

Boş bir belge oluşturun, blok adreslerini okuyun, PDF ve PNG'ye dönüştürün ve değişiklikleri karşılaştırın:

```sh
# 1. Boş bir .docx dosyası oluşturun
foffice new report.docx --page letter

# 2. Paragrafları ve tabloları adresleriyle listeleyin (p1, t1/r1/c1/p1, ...)
foffice read report.docx

# 3. PDF'ye veya sayfa PNG'lerine işleyin
foffice convert report.docx --to pdf --outdir out
foffice convert report.docx --to png --pages 1 --dpi 144 --outdir out

# 4. OOXML yapısını ve referanslarını doğrulayın
foffice check report.docx
```

## Entegrasyonunuzu seçin

| Yüzey                    | Paket / Komut                            | En uygun kullanım                                                              |
| ------------------------ | ---------------------------------------- | ------------------------------------------------------------------------------ |
| **CLI**                  | `foffice`                                | `.docx` dosyalarını PDF/PNG'ye dönüştürme, betikli düzenleme, görsel fark, CI doğrulama |
| **Kodlama ajanları (MCP)** | `foffice mcp --allow .`                | Claude Code, Cursor veya Codex'e yapılandırılmış Word okuma/düzenleme/işleme araçları verme |
| **Rust kütüphanesi**     | `cargo add f-office`                     | Mizanpaj, PDF dışa aktarma ve DOCX düzenlemeyi doğrudan Rust servislerine gömme |
| **Tarayıcı ve React**    | `@f-office/docs-react`, `@f-office/core` | `.docx` dosyalarını WebAssembly ile doğrudan tarayıcıda yerel olarak işleme    |
| **Özellik matrisi**      | [Özellik Kapsamı](https://f-office.org/dev/features) | Word özellikleri, grafikler, denklemler ve yazı sistemleri için kesin desteği kontrol etme |

## Microsoft Word ile doğrulayın

F-Office'in belirli bir `.docx` dosyasını Windows için Microsoft Word'e kıyasla nasıl işlediğini görmek ister misiniz? Yan yana, piksel piksel sayfa karşılaştırması için dosyayı [Fidelity Check](https://f-office.org/check) aracına bırakın veya [F-Office Docs](https://f-office.org/docs) ile doğrudan tarayıcınızda yerel olarak işlemeyi deneyin.
