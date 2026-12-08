---
slug: "fonts"
title: "Fontes e fontes abertas"
description: "Como o F-Office resolve fontes, reproduz quebras de linha do Microsoft Word com fontes abertas Compatifont e avisa sobre fontes ausentes."
section: "Guias"
order: 4
---

Dois renderizadores só conseguem quebrar linhas e páginas exatamente nos mesmos pontos quando medem exatamente as mesmas larguras de glifo. Como as fontes principais do Microsoft Word (Calibri, Cambria, Aptos, Arial, Times New Roman e outras) vêm apenas com o Windows e o Office, o F-Office atua em conjunto com a [Compatifont](https://compatifont.com) — uma família gratuita de fontes abertas com métricas compatíveis sob a licença SIL Open Font License.

## Ordem de carregamento de fontes na CLI

Quando o `foffice` abre um documento, ele carrega as fontes em uma ordem determinística de prioridade:

1. **Pastas explícitas (`--fonts <DIR>`):** prioridade máxima; subpastas são percorridas (links simbólicos não são seguidos).
2. **Pastas de fontes do sistema:** se as fontes do Microsoft Word já estiverem instaladas na sua máquina, o F-Office as utiliza automaticamente.
3. **Fontes incorporadas no documento:** fontes OpenType/TrueType desofuscadas armazenadas dentro do `.docx` (`fontTable.xml`).
4. **Fontes abertas embutidas da Compatifont:** usadas sempre que uma família do Word solicitada não está presente na máquina, preservando as larguras exatas de caractere e as quebras de linha do Word.

```sh
# Forneça primeiro fontes personalizadas ou corporativas licenciadas
foffice convert deck-brief.docx --to pdf --fonts ./company-fonts --outdir out
```

## Fontes abertas Compatifont incluídas

A Compatifont fornece substitutas abertas sob a licença SIL OFL e com métricas compatíveis para as famílias de fontes mais comuns do Microsoft Word:

| Fonte do Word                      | Substituta de fonte aberta                  | Observações                                 |
| ---------------------------------- | ------------------------------------------- | ------------------------------------------- |
| Calibri                            | Celeborn CF                                 | Mesmas larguras e quebras de linha          |
| Cambria / Cambria Math             | Caladea CF / Cambria Math CF                | Métricas de texto e equações OMML           |
| Arial / Arial Narrow / Arial Black | Arimo CF / Arimo Narrow CF / Arimo Black CF | Cobertura de família sans-serif             |
| Times New Roman                    | Tinos CF                                    | Métricas de texto serifado                  |
| Aptos / Aptos Display              | Aptos-compatible CF                         | Fonte padrão do tema moderno do Office      |
| Courier New                        | Liberation Mono / Cousine CF                | Correspondência de largura monoespaçada     |
| Georgia, Segoe UI, Comic Sans MS   | Substitutas abertas da Compatifont          | Fontes com métricas compatíveis             |
| Symbol / Wingdings / Webdings      | Substitutas abertas de símbolos             | Preserva avanços de marcadores e símbolos   |

## Avisos de substituição de fontes

O F-Office nunca troca uma fonte silenciosamente sem avisar. Sempre que um documento solicita uma família tipográfica indisponível e recorre a outra, o F-Office emite um aviso `font-substituted` em `stderr` (na CLI) ou dentro de `Warned.warnings` (na biblioteca Rust e na API de navegador).

## Uso de fontes em apps Rust e de navegador

- **Biblioteca Rust (`f-office`):** o crate principal não inclui binários de fontes. Carregue suas próprias pastas ou arquivos de fontes da Compatifont no `FontDatabase` em ordem de prioridade.
- **Navegador (`@f-office/core` / `@f-office/docs`):** navegadores não têm pasta de fontes do sistema. Combine o visualizador com `@compatifont/fonts`, arquivos `.ttf`/`.otf`/`.woff2` auto-hospedados ou `https://cdn.compatifont.com`. Use arquivos WOFF2 com tabelas completas em vez de fontes reduzidas para web, para que as tabelas OpenType e o kerning permaneçam intactos.
