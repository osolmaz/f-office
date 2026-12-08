---
slug: "fonts"
title: "Polices & polices libres"
description: "Comment F-Office résout les polices, reproduit les retours à la ligne de Microsoft Word avec Compatifont et signale les polices manquantes."
section: "Guides"
order: 4
---

Deux moteurs de rendu ne peuvent couper les lignes et les pages exactement aux mêmes endroits que s'ils mesurent exactement les mêmes largeurs de glyphes. Comme les polices principales de Microsoft Word (Calibri, Cambria, Aptos, Arial, Times New Roman, entre autres) ne sont livrées qu'avec Windows et Office, F-Office s'appuie sur [Compatifont](https://compatifont.com) — une famille gratuite de polices libres à métriques compatibles publiée sous SIL Open Font License.

## Ordre de chargement des polices dans la CLI

Lorsque `foffice` ouvre un document, il charge les polices selon un ordre de priorité déterministe :

1. **Dossiers explicites (`--fonts <DIR>`) :** priorité maximale ; les sous-dossiers sont parcourus (les liens symboliques ne sont pas suivis).
2. **Dossiers de polices système :** si les polices de Microsoft Word sont déjà installées sur votre machine, F-Office les utilise automatiquement.
3. **Polices incorporées au document :** polices OpenType/TrueType désobfusquées stockées à l'intérieur du `.docx` (`fontTable.xml`).
4. **Polices libres Compatifont intégrées :** utilisées dès qu'une famille Word demandée est absente de la machine, en préservant exactement les largeurs de caractères et les retours à la ligne de Word.

```sh
# Fournir en priorité des polices personnalisées ou d'entreprise sous licence
foffice convert deck-brief.docx --to pdf --fonts ./company-fonts --outdir out
```

## Polices libres Compatifont incluses

Compatifont fournit des substituts SIL OFL à métriques compatibles pour les familles de polices Microsoft Word les plus courantes :

| Police Word                        | Substitut libre                             | Remarques                                       |
| ---------------------------------- | ------------------------------------------- | ----------------------------------------------- |
| Calibri                            | Celeborn CF                                 | Mêmes largeurs et retours à la ligne            |
| Cambria / Cambria Math             | Caladea CF / Cambria Math CF                | Métriques du corps de texte et des équations OMML |
| Arial / Arial Narrow / Arial Black | Arimo CF / Arimo Narrow CF / Arimo Black CF | Couverture de la famille sans-serif             |
| Times New Roman                    | Tinos CF                                    | Métriques serif pour le corps de texte          |
| Aptos / Aptos Display              | Aptos-compatible CF                         | Police de thème Office moderne par défaut       |
| Courier New                        | Liberation Mono / Cousine CF                | Correspondance de chasse fixe                   |
| Georgia, Segoe UI, Comic Sans MS   | Substituts libres Compatifont               | Fontes à métriques compatibles                  |
| Symbol / Wingdings / Webdings      | Substituts libres de symboles               | Préserve les avances de puces et de symboles    |

## Avertissements de substitution de police

F-Office ne remplace jamais une police silencieusement sans vous prévenir. Dès qu'un document demande une famille de polices indisponible et se replie sur une autre fonte, F-Office émet un avertissement `font-substituted` sur `stderr` (dans la CLI) ou dans `Warned.warnings` (dans la bibliothèque Rust et l'API navigateur).

## Utiliser les polices dans les applications Rust et navigateur

- **Bibliothèque Rust (`f-office`) :** la crate principale n'embarque pas de binaires de polices. Chargez vos propres dossiers ou fichiers de polices Compatifont dans `FontDatabase` par ordre de priorité.
- **Navigateur (`@f-office/core` / `@f-office/docs`) :** les navigateurs n'ont pas de dossier de polices système. Associez la visionneuse à `@compatifont/fonts`, à des fichiers `.ttf`/`.otf`/`.woff2` auto-hébergés ou à `https://cdn.compatifont.com`. Utilisez des fichiers WOFF2 complets plutôt que des sous-ensembles web afin de conserver intactes les tables OpenType et le crénage.
