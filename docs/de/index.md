---
slug: ""
title: "Schnellstart"
description: "Installieren Sie F-Office und konvertieren, prüfen oder bearbeiten Sie Ihr erstes Microsoft-Word-Dokument (.docx) in unter einer Minute."
section: "Erste Schritte"
order: 1
---

F-Office öffnet, bearbeitet und rendert Microsoft-Word-Dokumente (`.docx`) in PDFs, Seitenbilder und Browser-Canvases mit denselben Seiten- und Zeilenumbrüchen wie Microsoft Word. Es ist kostenlos und Open Source unter der MIT-Lizenz – ganz ohne Microsoft-Lizenz oder Windows-Installation.

## CLI installieren

Wählen Sie Ihre Plattform oder Ihren Paketmanager:

### macOS & Linux

```sh
curl -LsSf https://f-office.org/install.sh | sh
```

### Windows (PowerShell)

```powershell
iex (irm https://f-office.org/install.ps1)
```

### Rust (`cargo-binstall` oder `cargo`)

```sh
cargo binstall f-office-cli
# oder aus dem Quellcode kompilieren:
cargo install f-office-cli
```

## Ihre ersten 60 Sekunden

Erstellen Sie ein leeres Dokument, lesen Sie seine Blockadressen aus, konvertieren Sie es in PDF und PNG und validieren Sie die Struktur:

```sh
# 1. Leere .docx-Datei erstellen
foffice new report.docx --page letter

# 2. Absätze und Tabellen mit ihren Adressen auflisten (p1, t1/r1/c1/p1, ...)
foffice read report.docx

# 3. Als PDF oder Seiten-PNGs rendern
foffice convert report.docx --to pdf --outdir out
foffice convert report.docx --to png --pages 1 --dpi 144 --outdir out

# 4. OOXML-Struktur und Referenzen validieren
foffice check report.docx
```

## Integration auswählen

| Schnittstelle             | Paket / Befehl                                         | Am besten geeignet für                                                                |
| ------------------------- | ------------------------------------------------------ | ------------------------------------------------------------------------------------- |
| **CLI**                   | `foffice`                                              | `.docx` in PDF/PNG konvertieren, skriptgesteuerte Bearbeitung, visuelle Diffs, CI-Prüfung |
| **Coding-Agenten (MCP)**  | `foffice mcp --allow .`                                | Strukturierte Word-Lese-, Bearbeitungs- und Render-Tools für Claude Code, Cursor oder Codex |
| **Rust-Bibliothek**       | `cargo add f-office`                                   | Layout, PDF-Export und DOCX-Bearbeitung direkt in Rust-Dienste einbetten              |
| **Browser & React**       | `@f-office/docs-react`, `@f-office/core`               | `.docx`-Dateien lokal im Browser mit WebAssembly rendern                              |
| **Funktionsmatrix**       | [Funktionsübersicht](https://f-office.org/dev/features) | Genaue Unterstützung von Word-Funktionen, Diagrammen, Formeln und Schriftsystemen prüfen |

## Mit Microsoft Word vergleichen

Möchten Sie prüfen, wie F-Office eine bestimmte `.docx`-Datei im Vergleich zu Microsoft Word für Windows rendert? Laden Sie sie in [Fidelity Check](https://f-office.org/check) hoch, um einen pixelgenauen Seitenvergleich nebeneinander zu sehen, oder testen Sie das lokale Rendering direkt im Browser mit [F-Office Docs](https://f-office.org/docs).
