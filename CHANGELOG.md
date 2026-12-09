# Changelog

All notable changes to F-Office are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and F-Office follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html) (`0.x` pre-1.0 releases may include breaking API or CLI changes between minor versions).

## [Unreleased]

## [0.6.0] - 2026-12-09

### Changed

- **Hyphenation patterns are a layout input (`f-office-hyphenate`, `f-office-docx`, `f-office`, `f-office-wasm`)**: A `HyphenationPatterns` value holds the embedded languages and the patterns that the caller loads into it (`HyphenationPatterns::embedded`, `load`, `has`), and the layout takes it in `Options::hyphenation_patterns`. It replaces the process-wide `f_office_hyphenate::load_patterns` and `is_loaded` and `f_office_docx::load_hyphenation_language`, which are removed, so one document's layout no longer depends on what an earlier call loaded. A document that asks for automatic hyphenation warns `hyphenation-patterns-missing` for each language that has no patterns. The WebAssembly renderer owns its patterns: `loadHyphenationLanguage` loads into that renderer.
- **`foffice convert` shows all markup by default (`f-office-cli`)**: A document with tracked changes or comments converts as Word's Save as PDF gives it, with its markup. `--markup no-markup` gives the earlier output; `simple-markup` and `original` are the other modes.
- **Field and table of contents refresh (`f-office`, `f-office-docx`)**: `edit::refresh_fields` refreshes `=` and `SEQ` fields and leaves a table of contents as it is, in place of writing page 1 into it. `refresh_fields_with_fonts` refreshes a table of contents from the layout's page numbers, as the pages show them, and reports a failed layout as `EditFault::Layout`. `patch::plan_toc_refresh` takes a `TocLayout` (the text blocks, the page number of each page and the page of each bookmark), `patch::has_unlocked_toc` tells whether a document has a table of contents to refresh, `LaidOut` carries `page_numbers` and `bookmark_pages`, and `Document::page_number` gives a page's number as it prints. Table of contents switches `\a`, `\t`, `\f`, `\l`, `\u`, `\h`, `\n` and `\p` read as Word reads them, in Transitional and Strict documents.
- **SVG pictures (`f-office-svg`, `f-office-docx`)**: `play` returns its drawings with warnings (`Warned`, `f_office_docx::warnings::SvgWarning`) in place of leaving text out silently. An SVGZ picture is decompressed within `MAX_SVG_BYTES`, each file is parsed once with a limit of 1,000,000 nodes, a doctype without an internal subset is read, and one with an internal subset is refused.
- **Placed lines (`f-office-docx`)**: `PlacedLine` keeps its rare parts (`aligned`, `cell_edge`, `kept`, `wrapped`) in boxes and gives `markup_scale` as a fraction, so a long document's lines take less memory.
- **Package errors (`f-office-opc`, `f-office`)**: A file that does not open as a package says what it is: not a ZIP file, a ZIP file whose central directory does not read (as when it is cut short), or an OLE compound file (`CompoundFile`: encrypted with a password, a Word 97-2003 document, another compound file, or a corrupt one). `foffice` names the fix in Word for an encrypted file and a Word 97-2003 file. `f_office` re-exports `PackageError` and `CompoundFile`.
- **Package names (`f-office-opc`)**: `testing::PACKAGE_RELATIONSHIPS` and `testing::CONTENT_TYPES_PART` are removed; use `RELATIONSHIPS_NAMESPACE` and `CONTENT_TYPES_PART` at the crate root.

### Added

- **Printing with markup as Word for Windows (`f-office-docx`, `f-office-paint`)**: Each author's changes and balloons take Word's colors in the order in which the document meets its authors; tracked changes of formatting show in balloons with Word's words ("Formatted: …"); balloons are round with dotted connectors; the page and its markup area fill the width of the page's paper form (`ClassRule::paper`); and each line's places across the page and its heights map onto the paper.
- **Redline as Word's Compare Documents (`f-office`, `f-office-xml`)**: `redline` reads both documents with their tracked changes accepted, writes a hyperlink that a change touches as a `HYPERLINK` field, keeps the comments of both documents, brings the relationships of inserted content into the original package, puts a break without a run into a run of its own, holds no content control that only the original holds, splits changes at content control edges, and reads each Strict namespace as its Transitional twin in fragments and in the package check (`Document::parse_fragment_with_aliases`).
- **Glyph stand-ins (`f-office-docx`, `f-office-fonts`)**: A character of a font that only Word's machine has is drawn with a stand-in face, laid out with the line metrics of the target's own font file (`FontDb::maps_character`).
- **Fallback faces (`f-office-docx`)**: Thai, Lao and Khmer letters that the run's face lacks draw in Leelawadee UI and Myanmar letters in Myanmar Text, bold for bold runs; the other characters of a missing complex-script font draw in the face of the run's Latin text, or in the letters' face when the font's entry names the code page of the run's bidi language; the Arabic script of a bidi language reads from its script subtag.
- **Character-unit indents (`f-office-docx`)**: `w:ind` in characters (`startChars`, `endChars`, `firstLineChars`, `hangingChars`), signed and with Word's precedence over twips, measured on the paragraph's first character with East Asian fallback faces, synthetic bold and character spacing.
- **Chart gradients (`f-office-effects`, `f-office-docx`)**: Linear gradients on 2-D and 3-D pie slices and on line markers (`SliceGradient`).
- **Vertical text (`f-office-fonts`)**: Upright glyphs in `tbRlV` text take the font's vertical origin (`FontDb::vertical_origin_y`).
- **Document viewer (`@f-office/docs-react`)**: The default app shows its page and zoom controls as transient controls over the canvas.
- **XML and package helpers (`f-office-xml`, `f-office-opc`)**: `f_office_xml::escaped` writes the characters that XML text and attribute values reserve as references, `f_office_xml::qualified` and `empty_element` write a prefixed name and an empty element with its attributes, `Document::start_tag_span` and `Document::attribute_span` (`AttributeSpan`) give where a start tag ends and where each attribute and its value stand in the parsed bytes, and `f_office_opc::RELATIONSHIPS_NAMESPACE`, `CONTENT_TYPES_NAMESPACE` and `CONTENT_TYPES_PART` name the parts of a package.
- **Benchmarking guide (`BENCHMARKING.md`)**: How to compare F-Office's PDF, PNG and redline output with Microsoft Word: the `--target` of the Word platform, matching fonts (`--fonts`), the markup view (`--markup`), redlines, hostile inputs and a provenance checklist; `AGENTS.md`, `AGENT_ENTRYPOINT.md`, `README.md` and the CLI guide point to it.

### Fixed

- **East Asian text (`f-office-docx`)**: Kinsoku across spaces and no-break spaces, punctuation kerning for mixed sizes, spacing and split pairs at a line's end, auto-space classes, balanced and no-break space widths scaled by `w:w`, compatibility mode 15 hanging punctuation and space stretch, the justified gap spread with East Asian default fonts and inline equations, superscript rise, auto-space around `PAGE` and `NUMPAGES` in headers and footers, and Malgun Gothic and Batang in the fallback chain.
- **Tables (`f-office-docx`)**: Each corner of a spaced cell's box takes its top or bottom line's color and the pieces of the box sit on the dots of its lines; a spaced table's own lines paint before the cells' lines; percent widths spread their rounding from the first column; before compatibility mode 15 a cell's text starts half its line down to a twip; an indented table's first grid line sits on a whole twip; the built-in Normal Table style's paragraph properties are ignored, as Word ignores them; and on Word for Windows a floating table placed from the page or the margin whose rows break across pages starts no lower than where its part on the page, laid out from its place in the flow, ends at the page's bottom edge.
- **Pages and lines (`f-office-docx`)**: A page side below 0.1 inch prints at 0.1 inch; the font size 0 lays out at half a point; exact line spacing places a line's top as Word does; before compatibility mode 15 the space before stays after leading page breaks, columns balance by the mean line, and a line runs past its end after a tab; from mode 15 aligned text breaks before a tab past the line's end; shares of a page area cut to whole tenths; and a top border line places from the content start in every story.
- **Right-to-left, kashida and outlines (`f-office-docx`)**: Right-to-left stretches end on Word's dots; the text of a kashida's tatweels is written as spaces, as Word's PDFs hold it; and a text outline in a theme color draws in that color.
- **Frames and text boxes (`f-office-docx`)**: Margin-anchored header and footer frames wrap, empty frames take a pilcrow's width, `vAnchor` defaults to the margin, and VML text boxes that do not break fit their text.
- **Deep documents and large paragraphs (`f-office-cli`, `f-office-docx`)**: Each document's work runs on a thread with a 16 MiB stack (`WORK_STACK`), so the deepest nesting that the reader takes converts on every platform, in the command, `foffice mcp` and `foffice serve`; and a paragraph keeps one list of its runs, so a paragraph of a million comment references converts within the limits.
- **Tracked changes in streamed documents (`f-office-xml`, `f-office-docx`)**: A main part whose only tracked changes are table property, table grid, numbering or cell changes (`tblPrExChange`, `tblGridChange`, `numberingChange`, `cellIns`, `cellDel`, `cellMerge`) is read with those changes; the streamed reader missed them.
- **Redline (`f-office`)**: A comments part whose root holds no comments takes the redline's comments, where the redline gave up before; a new value with an apostrophe that replaces a value in single quotes is written as `&apos;`; and a relationships, content types or reply links part that does not parse is an error in place of losing its new entries.
- **Document server (`f-office-cli`)**: The file watcher waits for a document's write lock before it reloads, so a redo after an undo no longer fails under load.
- **Performance (`f-office-docx`)**: Paragraphs share their properties, and placed lines are smaller. A document that prints with its markup parses its headers, footers, notes and comments once in place of twice.

## [0.5.2] - 2026-12-08

### Added

- **Compatifont 0.3.0 open fonts (`f-office-fonts`, `@f-office/core`, `@f-office/docs`, `@f-office/convert`)**: Upgrades Compatifont to `0.3.0` (`compatifont-fonts 0.2.0`, `https://cdn.compatifont.com/v0.3.0`), adding bundled and CDN-loadable open replacements **Plumeria CF** (Leelawadee UI — Thai, Lao, Khmer), **Tulkas CF** (Tahoma — Latin, Greek, Cyrillic, Arabic, Hebrew, looped Thai), and **Varda CF** (Verdana).

### Fixed

- **Thai justification (`f-office-docx`)**: Counts trailing combining-mark gap slots under `thaiDistribute` so wrapped Thai lines distribute slack evenly without shifting trailing marks.
- **East Asian spacing and layout (`f-office-docx`)**: Unifies East Asian full-width character spacing (`w:spacing`), East Asian/Latin auto-spacing pitch (`autoSpaceDE`/`autoSpaceDN`), and East Asian punctuation space balancing; shrinks spaces under `compressPunctuation` prior to compatibility mode 15; excludes footnote and endnote separators from section document grids.
- **Right-to-left and table layout (`f-office-docx`)**: Absorbs far-edge excess dots on justified right-to-left lines, splits table-cell left margins by half of the cell's own border width, aligns rectangular wrap polygons to twip corners, and preserves PDF text object boundaries after unbroken soft hyphens.
- **Native charts (`f-office-docx`, `f-office-effects`)**: Renders `-90°`/`+90°` rotated chart data labels, 3-D pie slice outlines (`<a:ln>`), dense horizontal bar category auto-skip and ellipsis truncation, explicit `<a:br/>` line breaks in chart and axis titles, coexisting primary and secondary display unit labels, and upright category label wrapping below manual plot areas.

## [0.5.1] - 2026-12-07

### Added

- **PDF clickable hyperlinks and document outlines (`f-office-pdf`, `f-office`)**: Emits clickable `/URI` and internal `/GoTo` link annotations plus hierarchical `/Outlines` bookmark trees from DOCX hyperlinks and heading styles.

### Fixed

- **Lean WebAssembly bundle (`f-office-docs`, `f-office-wasm`, `f-office-hyphenate`)**: Disables default `extended-hyphenation` propagation through `f-office-docs` into `f-office-wasm` and moves German (`hyph-de-1996.tex`) into `extended-languages` (keeping English, French, and Spanish embedded and all 14 extended languages lazy-loadable in WASM while enabled by default on native builds), reducing optimized `f_office_wasm_bg.wasm` by ~1.0 MiB and unblocking `@f-office/*` npm publishing.
- **Continuous section-end trailing page breaks (`f-office-docx`)**: Drops a trailing page break on the final line of a paragraph ending a section before a continuous section prior to compatibility mode 15.

## [0.5.0] - 2026-12-07

### Added

- **Tracked changes, redlining, threaded comments, and markup rendering**:
  - Tracked authoring (`EditOptions::track_changes` with `TrackChanges`), multi-round nested `w:ins`/`w:del` revision cursor, `Verb::{Accept, Reject}`, `<w:trackRevisions/>`, `Document::revisions()`, and strict `xsd:dateTime` validation on revision and comment timestamps.
  - Full threaded comments (`comments.xml` + `commentsExtended.xml` with `w14:paraId`, `w15:paraIdParent`, and `w15:done`), reply/resolve/reopen/cascading delete operations, and `Document::comments()`.
  - Deterministic DOCX-to-DOCX redline comparison (`f_office::redline`) copying inserted paragraphs, rows, and tables verbatim with their styles, tabs, breaks, fields, and `w:tblGrid`.
  - Markup view modes (`MarkupMode::{NoMarkup, SimpleMarkup, AllMarkup, Original}`) with inline author-colored underlines/strikethroughs, margin change bars, comment highlights, anchor brackets, connector lines, and margin balloons.
  - Full end-to-end bindings across `f-office-wasm`, `@f-office/core`, `@f-office/docs`, `foffice` CLI (`redline`, `revisions`, `comments`, `--track-changes`, `--markup`), MCP tools, and opt-in `@f-office/docs-react` `<MarkupModeSwitcher />` and `<ReviewSidebar />` components.
- **Live field, formula, `SEQ`, and two-pass `TOC`/`TOF` refresh on edit**:
  - Pure-Rust fixed-point Word table formula evaluator (`fields_eval` with `ABOVE`/`BELOW`/`LEFT`/`RIGHT`, A1 cell ranges, `\#` numeric picture switches, cycle detection, and iterative stack-safe evaluation), `SEQ` sequence renumbering, and two-pass `TOC`/`TOF` page-number rebuild via `Document::refresh_fields()`, `foffice edit --refresh-fields`, and MCP.
- **Expanded WordprocessingML & international typography**:
  - Inline character/run borders (`w:rPr/w:bdr`), run and cell fit-to-width text (`w:fitText` and `w:tcFitText`), complete CJK vertical line alignment (`w:textAlignment`), and CJK hanging punctuation (`w:overflowPunct`).
  - Automatic hyphenation expanded to 17 permissive `hyph-utf8` languages (`en`, `fr`, `es`, `de` core + 13 extended behind default features), `Configuration::proofing_languages`, and lazy runtime `load_hyphenation_language` / `Renderer::loadHyphenationLanguage` for lean WebAssembly builds.
  - Data-driven OpenType shaping (`f-office-fonts`, `f-office-docx`) expanded to pointed Hebrew (`niqqud`/cantillation), NFD Latin/Cyrillic/Greek combining diacritical marks, Bengali, Gurmukhi, Gujarati, Oriya, Tamil, Telugu, Kannada, Malayalam, Sinhala, and Tibetan.
- **Major native chart (`c:chart`) expansion**:
  - 3-D stacked and percent-stacked columns with solid walls and `hPercent`, native charts inside drawing groups (`<wpg:graphicFrame>`), multi-level category labels (`<c:multiLvlStrRef>`), automatic rotated category labels, preset pattern fills (`a:pattFill`), overlaid and mixed-format titles, secondary right-axis titles, `<c:dropLines>` and `<c:hiLowLines>`, unequal series value lengths, and negative/high-precision pie slices.

### Changed

- **Unified search & outline APIs**: Consolidated `Document::search` and `Document::outline` across Rust, CLI, and local server; stripped any forged internal `urn:f-office:note` XML attributes during parsing; removed superseded `Feature::TableShading`, `Feature::FitText`, and `Feature::HangingPunctuation` warning variants.
- **Broad layout fidelity improvements**: Major advances in East Asian justification/spacing (`CountedShares`, mark compression, NBSP handling), fixed-table grid reconciliation, `alignTablesRowByRow`, `keepNext` chains at leading page breaks, list label tab wrapping, inline drawing origins, and OMML math atom spacing (functions, scripts, n-ary limits, italic corrections, and unary signs).

## [0.4.2] - 2026-12-05

### Added

- **Cross-platform self-auto-update (`foffice`)**: Standalone release binaries check `https://f-office.org/releases/latest.json` (with automatic fallback to GitHub Releases `SHA256SUMS.txt`) once every 12 hours in a detached background process, verify SHA-256 and execute `<staged> --version` before touching the live binary, serialize under a sibling lockfile, roll back Windows swaps on failure, respect `FOFFICE_NO_AUTO_UPDATE=1` and `CI=true`, and refuse to overwrite Homebrew, Cargo, mise, Nix, Scoop, Winget, or read-only installs. Adds `--force` for downgrades or generation crossings and real-binary integration tests across Linux, macOS, and Windows.

## [0.4.1] - 2026-12-05

### Added

- **CLI Fidelity Check reporting (`foffice report`) and MCP `report` tool**: Uploads a DOCX file (and optional Word-exported PDF) to Fidelity Check (`https://f-office.org/check`), defaults to `--access private`, enforces `--allow`, supports `--pages`, `--note`, `--wait`, and `--endpoint`, and requires explicit user approval before uploading.
- **Self-updater (`foffice update`)**: Checks official GitHub Releases `SHA256SUMS.txt`, verifies SHA-256 before unpacking `.tar.gz` or `.zip` archives, atomically replaces the executable, and supports `--check`, `--tag`, and `--refresh-skill`.
- **In-app Word comparison in `@f-office/docs-react`**: Adds `reportFidelity?: boolean | ReportFidelityOptions` on `<DocsProvider>` and `<DocsApp />` (enabled by default with `private` visibility; pass `false` to hide controls or supply `onReport`), a **Compare with Word…** button in the Document Fidelity popover and **Help** menu, and an explicit confirmation dialog opening `/check/<id>#token=<manage_token>`.
- **Agent onboarding & standalone installers**: Adds root `AGENT_ENTRYPOINT.md` and `AGENTS.md`, puts a copyable agent setup prompt and zero-Cargo `install.sh` / `install.ps1` commands at the top of `README.md`, and routes Word layout bug reports in `CONTRIBUTING.md` and the bug report template to Fidelity Check.

### Changed

- **Upgraded `foffice skill`**: Adds a compact quick command index and common workflows at the top of generated `SKILL.md`, broadens its trigger description, and adds `--global`, `--claude`, and `--force` install flags.
- **Broader agent-harness detection (`f-office-cli`)**: Adds `CURSOR_AGENT`, `OPENCODE`, `PI_CODING_AGENT`, and `WINDSURF_AGENT` to `AGENT_VARIABLES` and sends `User-Agent: foffice/<version> agent/<harness>` on outbound HTTP requests.

## [0.4.0] - 2026-12-04

### Added

- **MCP server (`foffice mcp`)**: Serves F-Office commands (`new`, `read`, `edit`, `check`, `convert`, `diff`) as MCP tools over stdio with structured JSON replies, image blocks, and next-step guidance.
- **Blank document creation (`foffice new`)**: Creates blank DOCX files with page size, orientation, margins, styles, and lists from both CLI and MCP.
- **Three-layer DOCX package validation (`foffice check`, `f-office-schema`)**: Validates OPC structure (`f-office-opc`), ECMA-376 Transitional XML schemas (`f-office-schema`), and cross-part references (`f-office-docx`), mapping findings to open-outcome severities; `foffice edit` refuses edit lists that introduce package-check errors.
- **Tables & multi-column pagination**: Unified autofit table column-width solver across percentage, fixed, mixed, multi-span, nested, and wide-grid tables; multi-column body and endnote balancing; nested-table split top borders; conditional cell margin cascading; cell shading overrides; multi-line table border joints; and improved `vMerge` and split-row breaks.
- **Typography, East Asian layout, footnotes & drawings**: OpenType figure forms (`w14:numSpacing`, `w14:numForm`), contextual alternates, stylistic sets, non-standard ligatures, character border line-room expansion, paragraph border shadows, East Asian punctuation compression and kinsoku no-start rules, script-aware missing-font fallbacks, multi-footnote line splitting, DrawingML picture fills, VML stroke/text-anchor/wrap fixes, and OMML math vertical fit.

### Changed

- **XML patch editing and path queries (breaking pre-1.0 CLI/API change)**: Replaces the edit list with an XML patch model (`add`, `replace`, `remove`) backed by a JSON Schema, roots every path at its part's root element, includes element paths in `foffice read`, and returns all nodes matched by a path in `read`.

## [0.3.1] - 2026-12-02

### Changed

- Upgrades Compatifont to `0.2.2` (adding Arimo Black CF for Arial Black) and updates the default Compatifont CDN to `https://cdn.compatifont.com/v0.2.2`.
- Improves DOCX layout, chart, table, and font-resolution accuracy.

## [0.3.0] - 2026-12-01

### Added

- **Compatifont `0.2.0` & East Asian stand-in support (`f-office-docx`, `f-office-fonts`, `@f-office/docs`)**: Adds all 10 Wave 1 East Asian stand-in families and updates `DEFAULT_COMPATIFONT_CDN` to `https://cdn.compatifont.com/v0.2.0` (23 families, 60 faces).
- **Monotonic load progress (`@f-office/docs`)**: Normalizes `OpenProgress.fraction` via `OpenProgressTracker` into a single monotonic `0..1` sequence across engine, scan, fonts, layout, and render stages.
- **Document download (`@f-office/docs-react`)**: Adds `File → Download (.docx)` with the OOXML DOCX MIME type.
- **3-D clustered column charts (`f-office-docx`, `f-office-effects`)**: Adds 3-D clustered column chart rendering.

### Changed

- **Verified metric stand-ins as `Exact`**: Classifies verified Compatifont metric stand-ins as `FidelityLevel::Exact`, computes synthetic bold and italic on stand-in faces, and preserves target `units_per_em` rounding granularity for East Asian layout.
- **Borders, tables, bidi, fields, and metafiles**: Refines multi-line page border corner joining, split-row table border cuts, pixel-depth underlines for East Asian faces, device-width tab leader stepping, `FILENAME` field resolution in headers/footers, mixed-run RTL ordering and bracket mirroring, and `0.14 pt` cosmetic EMF/WMF pens.

## [0.2.4] - 2026-12-01

### Added

- **Typed rendering fidelity reporting (`f-office-docx`, `f-office`, `f-office-wasm`, `@f-office/docs`)**: Distinguishes exact metric stand-ins from fallback substitutions, emits privacy-safe missing-glyph warnings grouped by font and Unicode block, and streams `FidelityReport` via `Document::fidelity()`, `Session::fidelity()`, and `fidelitychange` events.
- **Document Fidelity UI (`@f-office/docs-react`)**: Adds the quiet fidelity indicator beside the document title, the `Document Fidelity` popover showing font matches, missing characters, and render notes, `View → Fonts → Document fonts…`, and `onFidelityChange` on `<FOfficeDocs />`.

### Fixed

- Preserves body-level `w:customXml` content in the streamed XML reader.
- Improves SmartArt line placement, last-line spacing, zero `atLeast` line-spacing with document line grids, and font scanning for numbering list labels and math fonts.

## [0.2.3] - 2026-11-30

### Added

- **Progressive Page-1-first loading (`f-office-docx`, `f-office`, `f-office-docs`, `f-office-wasm`)**: Single-parse staged opening and incremental layout yielding as soon as Page 1 is ready while laying out remaining pages in non-blocking slices and invalidating only pages affected by multi-pass fields (`NUMPAGES`, `PAGEREF`, TOC).
- **Worker scheduler & progress UI (`@f-office/docs`, `@f-office/docs-react`)**: Prioritizes interactive input and visible page draws over background layout, emits `progress` and `pageschange` events, and displays a top progress bar and growing page count (`Page X of Y…`) in `<DocsCanvas />` and `<DocsPageControls />`.

### Fixed

- Forwards `DocsProvider` theme to Radix portals, applies `zoom="fit-width"` / `"fit-page"` before `"open"` fires, and keeps the floating outline button opt-in under `chrome="none"`.
- Supports `w:beforeLines` / `w:afterLines` paragraph spacing, honors `layoutInCell` and VML `o:allowincell`, and refines table style `basedOn` margins and East Asian trailing auto-space compression.

## [0.2.2] - 2026-11-30

### Added

- **New crate `f-office-docs`**: Interactive DOCX viewport, hit-testing, selection, outline, find, and optional `datagen` binary (`f-office-docs-data`) for ICU4X word-break dictionaries.
- **New npm package `@f-office/docs-react`**: Composable React 19 UI primitives (`DocsProvider`, `useDocs`, `FOfficeDocs`, `DocsHeader`, `DocsCanvas`, `DocsDialogs`, `DocsApp`) with precompiled stylesheet (`@f-office/docs-react/styles.css`).
- **`@f-office/docs`**: Bundles lazy `dictionaries.postcard` (`@f-office/docs/dictionaries`), adds `@f-office/docs/chrome` helpers, verifies Compatifont CDN fonts (`v0.1.2`), and adds zero-clone `ImageBitmap` page transfers, 2-pass progressive draft rendering, and smooth pinch zoom.

### Fixed

- Fixes bundler resolution for `@f-office/core` inside the Web Worker and improves Microsoft Word layout fidelity across tables, floating drawings, line spacing, East Asian typography, and style toggle properties.

## [0.2.1] - 2026-11-30

### Added

- **Whole-document search, `scrollTo`, and lazy highlights (`f-office-wasm`, `@f-office/core`, `@f-office/docs`)**: Worker-backed `Document.search(query, options)` over `TextMap`, `FOfficeDocs.search()`, `scrollTo(page, rect, options)`, and per-page `setHighlights()` / `clearHighlights()`.
- **Optional pure-Rust WOFF2 decoding (`f-office-fonts`, `f-office-wasm`, `@f-office/core`)**: Enables transparent `.woff2` decoding in `Renderer.addFont()` via the `woff2` feature.

### Fixed

- Splits `"browser"` and `"node"` conditional exports in `@f-office/core`, corrects `"sideEffects"` declarations, and adds CSP documentation.
- Restores Type 2 Shading Pattern gradient fills in the streaming PDF writer, preserves image clips on CMYK JPEGs and large pre-`IDAT` PNG headers, and fixes RTL reading order, East Asian punctuation kerning, inline table wrap clearing, continuous section adoption, and split-row vertical alignment.

## [0.2.0] - 2026-11-30

### Added

- **Handle-based lazy images (`ImageRef`)**: Reads only image headers during layout and decodes images on demand behind a bounded LRU cache during rasterization and PDF export.
- **Flat-arena XML, streaming `<w:body>`, and `TextMap`**: Reduces memory usage across parsing and layout while preserving exact byte spans for `foffice edit`.
- **Streaming PDF export**: Streams PDF output directly via `Document::write_pdf_to`, `foffice convert --to pdf`, and WebAssembly `writePdfTo` / `writePdfBlob`.
- **Zero-copy random-access I/O**: Adds `RandomAccessRead`, `Package::open_source`, `Document::open_source`, and browser `Blob` / OPFS sources (`openDocxFile`, `openDocxOpfs`).
- **Browser viewer component (`@f-office/viewer`, later renamed `@f-office/docs`)**: Virtualized scrolling, HiDPI tiled `renderRegion` cache, zoom/fit modes, selectable text layer, and on-demand Compatifont loading.

### Fixed

- Adds DrawingML `a:grpFill` inheritance, improves EMF/WMF shape and gradient rendering, and fixes math operator spacing.

## [0.1.0] - 2026-11-29

### Added

- First public release of F-Office (`f-office`, `f-office-cli`, and WebAssembly engine) for laying out, rendering, editing, and visually comparing DOCX files with Microsoft Word pagination (`word-win`).
- CLI commands `foffice convert` (PDF and PNG), `foffice read` (paragraph/table addresses and page spans), `foffice edit` (atomic JSON edit lists), and `foffice diff` (cropped changed regions), bundling metric-compatible open fonts from Compatifont (`OFL-1.1`).
- Prebuilt binaries for macOS (`aarch64`, `x86_64`), Linux (`x86_64`, `aarch64`), and Windows (`x86_64`) with `SHA256SUMS.txt`.

[Unreleased]: https://github.com/osolmaz/f-office/compare/v0.6.0...HEAD
[0.6.0]: https://github.com/osolmaz/f-office/compare/v0.5.2...v0.6.0
[0.5.2]: https://github.com/osolmaz/f-office/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/osolmaz/f-office/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/osolmaz/f-office/compare/v0.4.2...v0.5.0
[0.4.2]: https://github.com/osolmaz/f-office/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/osolmaz/f-office/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/osolmaz/f-office/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/osolmaz/f-office/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/osolmaz/f-office/compare/v0.2.4...v0.3.0
[0.2.4]: https://github.com/osolmaz/f-office/compare/v0.2.3...v0.2.4
[0.2.3]: https://github.com/osolmaz/f-office/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/osolmaz/f-office/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/osolmaz/f-office/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/osolmaz/f-office/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/osolmaz/f-office/releases/tag/v0.1.0
