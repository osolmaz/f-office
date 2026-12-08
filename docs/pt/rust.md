---
slug: "rust"
title: "Biblioteca Rust"
description: "Incorpore o F-Office em serviços Rust para paginar documentos Word, inspecionar avisos e exportar PDF ou imagens raster de páginas."
section: "SDKs"
order: 5
---

O crate `f-office` oferece a aplicações Rust acesso direto a layout do Word, exportação de PDF e edição de documentos sem dependências em C e sem nenhuma suíte de escritório externa.

## Instalação

```sh
cargo add f-office
```

## Abrir, inspecionar avisos e gravar PDF

A biblioteca não embute arquivos de fontes — carregue suas fontes locais ou os arquivos da Compatifont no `FontDatabase` em ordem de prioridade:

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

## Entradas não confiáveis e limites de segurança

Ao processar uploads de `.docx` de usuários externos, restrinja `Options.limits` para que pacotes grandes demais ou XML profundamente aninhado parem imediatamente com um erro claro:

```rust
use f_office::Options;

let mut options = Options::default();
options.limits.max_total_size = 64 << 20; // limite de 64 MiB para o pacote descompactado
options.limits.xml.max_depth = 64;
```

## Prioridade de resolução de fontes

No `FontDatabase`, arquivos adicionados primeiro vencem quando duas fontes têm o mesmo peso e inclinação de estilo. Adicione primeiro fontes licenciadas do Windows ou corporativas e depois as fontes abertas da Compatifont se quiser fallback automático com as mesmas larguras de linha.
