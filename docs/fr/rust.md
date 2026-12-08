---
slug: "rust"
title: "Bibliothèque Rust"
description: "Intégrez F-Office dans vos services Rust pour mettre en page des documents Word, inspecter les avertissements et exporter en PDF ou en images."
section: "SDK"
order: 5
---

La crate `f-office` offre aux applications Rust un accès direct à la mise en page Word, à l'export PDF et à l'édition de documents, sans aucune dépendance C ni suite bureautique externe.

## Installation

```sh
cargo add f-office
```

## Ouvrir un document, inspecter les avertissements et écrire un PDF

La bibliothèque n'embarque pas de fichiers de polices — chargez vos polices locales ou Compatifont dans `FontDatabase` par ordre de priorité :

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

## Entrées non fiables et limites de sécurité

Lorsque vous traitez des fichiers `.docx` envoyés par des utilisateurs externes, resserrez `Options.limits` afin que les paquets surdimensionnés ou le XML profondément imbriqué s'arrêtent immédiatement avec une erreur claire :

```rust
use f_office::Options;

let mut options = Options::default();
options.limits.max_total_size = 64 << 20; // Plafond de 64 Mio pour le paquet décompressé
options.limits.xml.max_depth = 64;
```

## Priorité de résolution des polices

Dans `FontDatabase`, les premiers fichiers ajoutés l'emportent lorsque deux fontes ont la même graisse et la même inclinaison. Ajoutez d'abord les polices Windows ou d'entreprise sous licence, puis les polices libres Compatifont en second si vous souhaitez un repli automatique conservant les largeurs de ligne.
