<!-- LOGO -->
<h1 align="center">
  <img src="assets/logo/mark.svg" alt="F-Office logo" width="90">
  <br>F-Office
</h1>
<p align="center">
  A pixel-accurate renderer, editor, and diff engine for Office documents, written in Rust.
  <br />
  Currently supports Word (DOCX) documents. Other Office file types will follow.
  <br />
  Renders pages as images or PDF, natively and in the browser via WebAssembly.
  <br />
  <a href="#about">About</a>
  ·
  <a href="#install-foffice-cli">CLI</a>
  ·
  <a href="#use-from-rust">Rust</a>
  ·
  <a href="#use-from-javascript--typescript-f-officewasm">WebAssembly</a>
  ·
  <a href="#roadmap-and-status">Roadmap</a>
</p>

## About

F-Office lays out, renders, edits, and compares DOCX documents with Microsoft Word's pagination. Each page is built to match the page Microsoft Word prints for the same file, starting with Word for Windows (`word-win`, the default target) and growing to other Office Open XML formats such as Excel and PowerPoint.

For a DOCX file, F-Office reads the package lazily and lays out text with Word's rules for fonts, lines, paragraphs, lists, tables, headers, footers, footnotes, floating shapes, charts, and sections. The result is a display list of positioned glyphs, rectangles, paths, and images that `f-office-raster` draws into pixels (full pages or viewport tiles) and `f-office-pdf` writes as a PDF with embedded font subsets.

- **CLI (`foffice`)**: Convert DOCX files to PDF or PNG page images, inspect paragraphs and tables with stable block addresses, apply atomic structured or raw XML edits, visually diff two DOCX files with cropped change regions, and generate a live agent skill (`foffice skill`).
- **Rust library (`f-office`)**: Open DOCX packages from bytes or seekable files, lay out pages for `word-win` (preview `word-mac` and `word-web` targets are gated behind the `preview-targets` Cargo feature), extract reading-order text maps, apply verified edits, and export PDFs.
- **Browser & Node.js library (`@f-office/wasm`)**: Render DOCX pages or viewport tiles to RGBA pixels or PDF in WebAssembly with TypeScript types, automatic resource disposal, and a recyclable Web Worker client.

The F stands for Free. Any other reading is on you.

## Install `foffice` (CLI)

From crates.io:

```sh
cargo install f-office-cli
```

Or pre-built binaries with `cargo-binstall` (or from [GitHub Releases](https://github.com/osolmaz/f-office/releases)):

```sh
cargo binstall f-office-cli
```

### Quick CLI examples

```sh
# Convert a DOCX file to PDF or PNG page images
foffice convert report.docx --to pdf --out out/report.pdf
foffice convert report.docx --to png --pages 1-3 --dpi 150 --outdir pages

# Read paragraphs and tables with their addresses and page spans
foffice read report.docx
foffice read report.docx --at t1 --format json

# Apply an atomic JSON edit list and see which pages changed
foffice edit report.docx edits.json --out report-v2.docx

# Visually compare two DOCX files and render cropped changed regions
foffice diff report.docx report-v2.docx --outdir diff

# Generate a live SKILL.md for automation agents
foffice skill --outdir .agents/skills
```

By default, `foffice` bundles open metric-compatible fonts from the independent [Compatifont](https://github.com/osolmaz/compatifont) project (OFL-1.1) for common Office families (Arial, Arial Narrow, Times New Roman, Calibri, Cambria, Cambria Math, Aptos, Aptos Display, Courier New, Georgia, Segoe UI, Comic Sans MS, and the Office symbol fonts) when those fonts are not installed on your system.

## Use from Rust

The library itself does not ship fonts — pass your own font files or open metric-compatible fonts from [Compatifont](https://github.com/osolmaz/compatifont).

Add `f-office` to your `Cargo.toml`:

```toml
[dependencies]
f-office = "0.1"
```

```rust
use f_office::{Document, FontDatabase, Options};

fn convert_to_pdf(docx: &[u8], font_bytes: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut fonts = FontDatabase::new();
    fonts.add_font(font_bytes)?;

    let opened = Document::open(docx, &fonts, &Options::default())?;
    for (index, page) in opened.value.pages().iter().enumerate() {
        let width_pt = page.width().units() as f64 / f_office::Length::UNITS_PER_POINT as f64;
        let height_pt = page.height().units() as f64 / f_office::Length::UNITS_PER_POINT as f64;
        println!("page {}: {:.1} x {:.1} pt", index + 1, width_pt, height_pt);
    }

    let pdf = opened.value.write_pdf(&fonts)?;
    Ok(pdf.value)
}
```

## Use from JavaScript / TypeScript (`@f-office/wasm`)

```sh
npm install @f-office/wasm
```

```ts
import { init, Renderer, loadFontsFor } from "@f-office/wasm";

await init();
const renderer = new Renderer();

// Load fonts required by the document (e.g., from @compatifont/fonts or your own CDN)
await loadFontsFor(renderer, docxBytes, async (family) => fetchFontFamily(family));

using doc = renderer.openDocx(docxBytes, { target: "word-win" });
using page = doc.renderPage(0, 96 * devicePixelRatio);
ctx.putImageData(page.toImageData(), 0, 0);

// Or export directly to PDF
const pdfBytes = doc.writePdf();
```

See [`packages/js/README.md`](packages/js/README.md) for Web Worker usage (`@f-office/wasm/worker`), tiled rendering for mobile browsers, Vite/Webpack configuration, and font loading.

## Roadmap and status

F-Office is early work (`0.1.x`), and its public API may evolve before `1.0`.

|  #  | Milestone                                                                        | Status |
| :-: | -------------------------------------------------------------------------------- | :----: |
|  1  | Text, lists, tables, sections, columns, headers, footers, footnotes, and fields  |   ✅   |
|  2  | Pixel output, PDF export, CLI (`foffice`), and WebAssembly (`@f-office/wasm`)    |   ✅   |
|  3  | Floating pictures, text boxes, shapes, and text wrapping                         |   ✅   |
|  4  | Charts (column, bar, line, pie, doughnut, scatter, combo)                        |   ⚠️   |
|  5  | Comments and tracked changes                                                     |   ⚠️   |
|  6  | East Asian text layout                                                           |   ⚠️   |
|  7  | Drop-in `<f-office-viewer>` Web Component (`@f-office/viewer`)                   |   ⚠️   |
|  8  | Other Office file types (Excel, PowerPoint)                                      |   ❌   |

## License

Dual-licensed under the [MIT License](LICENSE-MIT) or the [Apache License, Version 2.0](LICENSE-APACHE), at your option. See [NOTICE](NOTICE) for third-party attributions.

---

Microsoft, Office, Word, Excel and PowerPoint are trademarks of Microsoft. F-Office is not affiliated with Microsoft.
