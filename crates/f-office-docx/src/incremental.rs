//! Staged single-parse preparation (`PreparedDocx`) and resumable Page-1-first layout
//! (`IncrementalLayout`) for interactive browser/app viewers.

use std::sync::Arc;

use f_office_fonts::FontDb;
use f_office_opc::{Package, Relationship};
use f_office_paint::{DisplayList, Page};
use f_office_units::count_factor;

use crate::body::{Block, Body, Content, Paragraph, ParagraphId, ParagraphIds, Sections};
use crate::comments::Comments;
use crate::font_choice::FontChoice;
use crate::image_loader::PackageImageLoader;
use crate::layout::{
    BodyCursor, Context, EarlierPass, HeaderStyles, Layout, LayoutState, Pass, SectionLayout,
};
use crate::numbering::Numbering;
use crate::parts::{self, Reading};
use crate::props::RunProps;
use crate::reader::settings::ReaderSettings;
use crate::styles::{FontTable, Settings, Styles, TableStyle, Theme};
use crate::text::{FontNotes, Shaper, ShaperSettings};
use crate::text_addresses::StoryParagraphs;
use crate::text_blocks::{TextBlock, text_blocks};
use crate::text_map::{TextMap, turned_apart};
use crate::web_settings::{HtmlDivs, HtmlDivsCache};
use crate::{
    ArtPictures, DateTime, Error, LaidOut, LoadedMain, Options, StoryParts, Warned, Warnings,
    attach_parts, build_sections, equivalent_entries, mark_buffers, ns, params, profile, quirks,
    quirks_and_device, read_custom_properties, read_main_document, stories_refer_to_styles,
    text_addresses, warn_of_note_positions,
};

/// A DOCX package parsed once and ready for fast font discovery and incremental layout.
pub struct PreparedDocx {
    package: Package,
    profile: profile::Profile,
    reader: ReaderSettings,
    quirks: quirks::Quirks,
    device: crate::grid::Device,
    zone_minutes: i32,
    main: String,
    web_part: Option<String>,
    paragraph_ids: ParagraphIds,
    deleted_cell_label: ParagraphId,
    properties: Arc<crate::properties::Properties>,
    settings: Settings,
    styles: Styles,
    theme: Theme,
    table: FontTable,
    numbering: Numbering,
    notes: crate::body::Notes,
    endnotes: crate::body::Notes,
    comments: Comments,
    body: Body,
    sections: Sections<SectionLayout>,
    warnings: Warnings,
    now: Option<DateTime>,
}

impl std::fmt::Debug for PreparedDocx {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PreparedDocx")
            .field("main", &self.main)
            .field("blocks", &self.body.blocks.len())
            .finish_non_exhaustive()
    }
}

impl PreparedDocx {
    /// Opens and parses a DOCX `package` once with `options`, ready for font discovery and
    /// incremental pagination without re-reading the archive.
    ///
    /// # Errors
    ///
    /// Returns an error when the configuration does not resolve or the package/XML cannot be read.
    pub fn open(package: Package, options: &Options) -> Result<Self, Error> {
        let profile = options.profile().map_err(Error::Configuration)?;
        let mut warnings = equivalent_entries(&package);
        let paragraph_ids = ParagraphIds::default();
        let (quirks, device, reader, zone_minutes) = quirks_and_device(&profile)?;
        let device = device.with_device_places(options.device_places);
        let main = package.main_document().map_err(Error::Package)?;
        let relationships = parts::relationships(&package, &main, &mut warnings)?;
        let related = |suffix: &str| {
            Relationship::by_type(relationships, suffix).map(|rel| rel.target.clone())
        };
        let mut reading = Reading {
            warnings: &mut warnings,
            ids: &paragraph_ids,
            settings: reader,
            notes: None,
            colors: f_office_drawingml::color::SchemeColors::default(),
            styles: None,
            small_frac: crate::props::SmallFractions::Off,
        };
        let image_loader = PackageImageLoader::new(&package);
        let LoadedMain {
            settings,
            styles,
            theme,
            table,
            numbering,
            notes,
            endnotes,
            comments,
            mut body,
        } = read_main_document(
            &package,
            &image_loader,
            &main,
            &related,
            reader,
            &mut reading,
        )?;
        reading.styles = Some(&styles);
        reading.small_frac = settings.small_frac;
        body.place_pages(&reader.template_section(), settings.gutter_at_top);
        attach_parts(
            &package,
            &image_loader,
            (&main, relationships),
            &theme,
            &mut [&mut body.blocks],
            &mut reading,
        );
        mark_buffers(&mut body.blocks, reader, relationships);
        let mut stories = StoryParts::new(
            &package,
            &image_loader,
            relationships,
            (reader, &styles, &theme, settings.small_frac),
            &paragraph_ids,
        );
        let sections = build_sections(&body.sections, &mut stories, &settings, reading.warnings)?;
        warn_of_note_positions(&sections, (&notes, &endnotes), &main, reading.warnings);
        let web_part = related(ns::REL_WEB_SETTINGS);
        let properties = Arc::new(read_custom_properties(&package, &mut reading)?);
        let deleted_cell_label = paragraph_ids.next();
        Ok(Self {
            package,
            profile,
            reader,
            quirks,
            device,
            zone_minutes,
            main,
            web_part,
            paragraph_ids,
            deleted_cell_label,
            properties,
            settings,
            styles,
            theme,
            table,
            numbering,
            notes,
            endnotes,
            comments,
            body,
            sections,
            warnings,
            now: options.now,
        })
    }

    /// Number of top-level blocks in the document body.
    #[must_use]
    pub fn block_count(&self) -> usize {
        self.body.blocks.len()
    }

    /// Quickly scans the parsed document for `(asked, tried)` font needs without running a dummy
    /// full-document layout pass.
    #[must_use]
    pub fn font_needs(&self) -> Vec<(Option<String>, Vec<String>)> {
        let empty = FontDb::default();
        let font_choice = FontChoice::of(&empty, &self.profile);
        let shaper_settings =
            ShaperSettings::of(&self.settings, &self.quirks, self.device.dot_size());
        let shaper = Shaper::new(&font_choice, &self.theme, &self.table, &shaper_settings);
        let mut out = Vec::new();
        let (_, default_run) = self.styles.paragraph(None, None);
        shaper.collect_run_needs(&default_run, "", &mut out);
        scan_blocks(&self.body.blocks, &self.styles, None, &shaper, &mut out);
        for index in 0..self.sections.count() {
            if let Some(section) = self.sections.get(index) {
                for story in [
                    section.headers.default.as_ref(),
                    section.headers.first.as_ref(),
                    section.headers.even.as_ref(),
                    section.footers.default.as_ref(),
                    section.footers.first.as_ref(),
                    section.footers.even.as_ref(),
                ]
                .into_iter()
                .flatten()
                {
                    scan_blocks(&story.blocks, &self.styles, None, &shaper, &mut out);
                }
            }
        }
        for notes in [&self.notes, &self.endnotes] {
            scan_blocks(&notes.separator, &self.styles, None, &shaper, &mut out);
            scan_blocks(&notes.continuation, &self.styles, None, &shaper, &mut out);
            for blocks in notes.by_id.values() {
                scan_blocks(blocks, &self.styles, None, &shaper, &mut out);
            }
        }
        for comment in self.comments.by_id.values() {
            scan_blocks(&comment.blocks, &self.styles, None, &shaper, &mut out);
        }
        out
    }

    /// Consumes the prepared document and starts an incremental Page-1-first layout.
    #[must_use]
    pub fn into_incremental(self) -> IncrementalLayout {
        IncrementalLayout::new(self)
    }
}

fn scan_blocks(
    blocks: &[Block],
    styles: &Styles,
    table_style: Option<&TableStyle>,
    shaper: &Shaper<'_>,
    out: &mut Vec<(Option<String>, Vec<String>)>,
) {
    for block in blocks {
        match block {
            Block::Paragraph(paragraph) => {
                scan_paragraph(paragraph, styles, table_style, shaper, out);
            }
            Block::Table(table) => {
                let resolved_table = styles.table(table.props.style.as_deref());
                for row in &table.rows {
                    for cell in &row.cells {
                        scan_blocks(&cell.blocks, styles, Some(&resolved_table), shaper, out);
                    }
                }
            }
        }
    }
}

fn scan_paragraph(
    paragraph: &Paragraph,
    styles: &Styles,
    table_style: Option<&TableStyle>,
    shaper: &Shaper<'_>,
    out: &mut Vec<(Option<String>, Vec<String>)>,
) {
    let (_, base_run) = styles.paragraph(paragraph.props.style.as_deref(), table_style);
    let mut mark_run = base_run.clone();
    mark_run.apply(&paragraph.props.mark);
    shaper.collect_run_needs(&mark_run, "", out);
    for run in &paragraph.runs {
        let mut resolved = base_run.clone();
        if let Some(style_id) = run.style.as_deref() {
            styles.apply_character(&mut resolved, style_id);
        }
        resolved.apply(&run.props);
        let mut text = String::new();
        for item in &run.content {
            match item {
                Content::Text(s) => text.push_str(s),
                Content::Drawing(drawing) => {
                    scan_blocks(&drawing.shape.blocks, styles, None, shaper, out);
                    for (_, _, child) in &drawing.shape.parts {
                        scan_blocks(&child.blocks, styles, None, shaper, out);
                    }
                }
                Content::Floating(floating) => {
                    scan_blocks(&floating.blocks, styles, None, shaper, out);
                    for (_, _, child) in &floating.parts {
                        scan_blocks(&child.blocks, styles, None, shaper, out);
                    }
                }
                Content::Stack(_)
                | Content::Grown(_)
                | Content::Radical(_)
                | Content::Accent(_)
                | Content::Matrix(_)
                | Content::MathBar(_)
                | Content::MathSlash(_)
                | Content::MathLimit(_)
                | Content::GroupChr(_)
                | Content::MathBox(_)
                | Content::Scripts(_) => {
                    let math_run = RunProps {
                        font_ascii: Some(crate::props::FontRef::Name("Cambria Math".into())),
                        ..RunProps::default()
                    };
                    shaper.collect_run_needs(&math_run, "x", out);
                }
                _ => {}
            }
        }
        shaper.collect_run_needs(&resolved, &text, out);
    }
}

/// Output of one [`IncrementalLayout::step`] slice.
pub enum LayoutStep {
    /// Incremental progress while pagination is still running.
    Progress {
        /// Newly completed pages in this slice (empty during Pass 2 slices until completion).
        new_pages: Vec<Page>,
        /// Total pages currently emitted to the viewer.
        total_pages: usize,
        /// Updated text blocks snapshot for the currently laid-out pages (when `new_pages` is non-empty).
        text_blocks: Option<Vec<TextBlock>>,
        /// Updated text map snapshot for the currently laid-out pages (when `new_pages` is non-empty).
        text_map: Option<TextMap>,
        /// Target PDF writer for page/picture post-processing.
        writer: f_office_paint::Writer,
        /// Approximate count of blocks processed in the current pass.
        blocks_done: usize,
        /// Total body blocks in the document.
        blocks_total: usize,
        /// Active layout pass (1 for initial stream, 2+ for cross-reference/wrap backfill).
        pass: u8,
    },
    /// All passes finished; final document layout matches synchronous [`crate::layout_lines`].
    Finished(Warned<LaidOut>),
}

/// Resumable, chunked layout state machine over a [`PreparedDocx`].
pub struct IncrementalLayout {
    prepared: PreparedDocx,
    state: Option<LayoutState>,
    cursor: BodyCursor,
    earlier: EarlierPass,
    html_divs_cache: HtmlDivsCache,
    pass_number: u8,
    further_remaining: usize,
    stored_refs: bool,
    final_stored_refs_pass: bool,
    font_notes: FontNotes,
    emitted_pages: usize,
    emitted_header_footer_lines: Vec<crate::PlacedLine>,
    finished: bool,
}

impl std::fmt::Debug for IncrementalLayout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IncrementalLayout")
            .field("pass_number", &self.pass_number)
            .field("emitted_pages", &self.emitted_pages)
            .field("blocks_done", &self.cursor.blocks_done)
            .field("finished", &self.finished)
            .finish_non_exhaustive()
    }
}

impl IncrementalLayout {
    /// Creates a resumable layout starting before block 0 of Pass 1.
    #[must_use]
    pub fn new(prepared: PreparedDocx) -> Self {
        Self {
            prepared,
            state: None,
            cursor: BodyCursor::default(),
            earlier: EarlierPass::default(),
            html_divs_cache: None,
            pass_number: 1,
            further_remaining: params::FURTHER_PASSES,
            stored_refs: false,
            final_stored_refs_pass: false,
            font_notes: FontNotes::default(),
            emitted_pages: 0,
            emitted_header_footer_lines: Vec::new(),
            finished: false,
        }
    }

    /// Whether all passes have completed.
    #[must_use]
    pub const fn is_finished(&self) -> bool {
        self.finished
    }

    /// Advances pagination by up to `max_new_pages` newly completed pages (on Pass 1) or
    /// `max_blocks` body blocks, yielding cleanly between slices.
    ///
    /// # Errors
    ///
    /// Returns an error if lazy web-settings parsing fails on finalization.
    pub fn step(
        &mut self,
        (fonts, art): (&FontDb, &ArtPictures),
        max_new_pages: Option<usize>,
        max_blocks: usize,
    ) -> Result<LayoutStep, Error> {
        let blocks_total = self.prepared.body.blocks.len();
        let font_choice = FontChoice::of(fonts, &self.prepared.profile);
        let html_divs = HtmlDivs::from_cache(
            &self.prepared.package,
            self.prepared.web_part.clone(),
            (&self.prepared.paragraph_ids, self.prepared.reader),
            self.html_divs_cache.take(),
        );
        let context = Context {
            main: &self.prepared.main,
            styles: &self.prepared.styles,
            settings: &self.prepared.settings,
            html_divs: &html_divs,
            numbering: self.prepared.numbering.clone(),
            notes: self.prepared.notes.clone(),
            endnotes: self.prepared.endnotes.clone(),
            comments: self.prepared.comments.clone(),
            device: self.prepared.device,
            quirks: self.prepared.quirks,
            now: self.prepared.now,
            properties: Arc::clone(&self.prepared.properties),
            zone_minutes: self.prepared.zone_minutes,
            earlier: std::mem::take(&mut self.earlier),
            deleted_cell_label: self.prepared.deleted_cell_label,
            art,
        };
        let stories = context.for_stories();
        let shaper_settings = ShaperSettings::of(
            &self.prepared.settings,
            &self.prepared.quirks,
            self.prepared.device.dot_size(),
        );
        let mut layout = if let Some(state) = self.state.take() {
            Layout::from_state(
                (&context, &stories),
                &self.prepared.sections,
                &font_choice,
                &self.prepared.theme,
                &self.prepared.table,
                state,
            )
        } else {
            let shaper = Shaper::new(
                &font_choice,
                &self.prepared.theme,
                &self.prepared.table,
                &shaper_settings,
            );
            let mut fresh = Layout::new((&context, &stories), &self.prepared.sections, shaper);
            fresh.begin_body(&self.prepared.body);
            fresh
        };

        let stop_pages = if self.pass_number == 1 {
            max_new_pages.map(|n| self.emitted_pages.saturating_add(n))
        } else {
            None
        };
        layout.step_body(
            &self.prepared.body,
            &mut self.cursor,
            stop_pages,
            max_blocks,
        );

        if !self.cursor.is_done(self.prepared.sections.count()) {
            let (new_pages, text_blocks_out, text_map_out) = collect_mid_pass_preview(
                &self.prepared,
                self.pass_number,
                &mut self.emitted_pages,
                &mut self.emitted_header_footer_lines,
                &mut layout,
                &font_choice,
            );
            self.state = Some(layout.into_state());
            self.earlier = context.earlier;
            self.html_divs_cache = html_divs.into_cache();
            return Ok(LayoutStep::Progress {
                new_pages,
                total_pages: self.emitted_pages,
                text_blocks: text_blocks_out,
                text_map: text_map_out,
                writer: self.prepared.profile.writer(),
                blocks_done: self.cursor.blocks_done.min(blocks_total),
                blocks_total,
                pass: self.pass_number,
            });
        }

        let mut pass = layout.finish_body_pass();
        let earlier_done = context.earlier;
        let html_divs_cache = html_divs.into_cache();
        self.finish_pass(fonts, earlier_done, html_divs_cache, &mut pass)
    }

    fn finish_pass(
        &mut self,
        fonts: &FontDb,
        earlier_done: EarlierPass,
        html_divs_cache: HtmlDivsCache,
        pass: &mut Pass,
    ) -> Result<LayoutStep, Error> {
        let blocks_total = self.prepared.body.blocks.len();
        match self.evaluate_pass_transition(earlier_done, pass) {
            PassAction::Continue(next_earlier) => {
                let mut new_pages = Vec::new();
                let mut text_blocks_out = None;
                let mut text_map_out = None;
                if self.pass_number == 1 && pass.list.pages().len() > self.emitted_pages {
                    let raw = pass
                        .list
                        .pages()
                        .get(self.emitted_pages..)
                        .unwrap_or_default()
                        .to_vec();
                    let font_choice = FontChoice::of(fonts, &self.prepared.profile);
                    new_pages = font_choice
                        .draw_symbol_stand_ins(DisplayList::new(raw))
                        .into_pages();
                    self.emitted_pages = pass.list.pages().len();
                    let (tb, tm) = self.build_preview_text(&pass.lines);
                    text_blocks_out = Some(tb);
                    text_map_out = Some(tm);
                }
                self.earlier = *next_earlier;
                self.cursor = BodyCursor::default();
                self.state = None;
                self.pass_number = self.pass_number.saturating_add(1);
                self.html_divs_cache = html_divs_cache;
                Ok(LayoutStep::Progress {
                    new_pages,
                    total_pages: self.emitted_pages,
                    text_blocks: text_blocks_out,
                    text_map: text_map_out,
                    writer: self.prepared.profile.writer(),
                    blocks_done: 0,
                    blocks_total,
                    pass: self.pass_number,
                })
            }
            PassAction::Done => {
                let mut taken = Pass {
                    list: std::mem::replace(&mut pass.list, DisplayList::new(Vec::new())),
                    wraps: std::mem::take(&mut pass.wraps),
                    bookmarks: std::mem::take(&mut pass.bookmarks),
                    bookmark_numbers: std::mem::take(&mut pass.bookmark_numbers),
                    styles: std::mem::take(&mut pass.styles),
                    note_places: std::mem::take(&mut pass.note_places),
                    later_anchors: std::mem::take(&mut pass.later_anchors),
                    note_heights: std::mem::take(&mut pass.note_heights),
                    notes_missed: pass.notes_missed,
                    lines: std::mem::take(&mut pass.lines),
                    tables: std::mem::take(&mut pass.tables),
                    warnings: std::mem::take(&mut pass.warnings),
                    font_notes: std::mem::take(&mut pass.font_notes),
                };
                self.font_notes.add(taken.font_notes);
                taken.font_notes = std::mem::take(&mut self.font_notes);
                let paragraphs: StoryParagraphs = text_addresses::story_paragraphs(
                    &self.prepared.body.blocks,
                    &self.prepared.sections,
                    (&self.prepared.notes, &self.prepared.endnotes),
                );
                let warnings = std::mem::take(&mut self.prepared.warnings);
                let html_divs = HtmlDivs::from_cache(
                    &self.prepared.package,
                    self.prepared.web_part.clone(),
                    (&self.prepared.paragraph_ids, self.prepared.reader),
                    html_divs_cache,
                );
                let font_choice = FontChoice::of(fonts, &self.prepared.profile);
                let laid_out = LaidOut::of(
                    taken,
                    (&self.prepared.body, &self.prepared.styles, paragraphs),
                    (html_divs, &font_choice, self.prepared.profile.writer()),
                    warnings,
                )?;
                let laid_out = laid_out.map(|lo| LaidOut {
                    list: font_choice.draw_symbol_stand_ins(lo.list),
                    ..lo
                });
                self.finished = true;
                Ok(LayoutStep::Finished(laid_out))
            }
        }
    }

    fn build_preview_text(&self, body_placed: &[crate::PlacedLine]) -> (Vec<TextBlock>, TextMap) {
        build_preview_text_for(
            &self.prepared,
            &self.emitted_header_footer_lines,
            body_placed,
        )
    }

    fn evaluate_pass_transition(
        &mut self,
        mut earlier: EarlierPass,
        pass: &mut Pass,
    ) -> PassAction {
        if self.pass_number == 1 {
            let counts = crate::body::refers_to_pages(&self.prepared.body.blocks);
            let header_fields = stories_refer_to_styles(&self.prepared.sections);
            if !counts
                && pass.wraps.is_empty()
                && !header_fields
                && pass.note_places.is_empty()
                && pass.later_anchors.is_empty()
                && !pass.notes_missed
            {
                return PassAction::Done;
            }
            let page_count = count_factor(pass.list.pages().len());
            self.stored_refs = crate::body::refers_to_pages_and_numbers(&self.prepared.body.blocks);
            self.font_notes.add(std::mem::take(&mut pass.font_notes));
            return PassAction::Continue(Box::new(EarlierPass {
                page_count: counts.then_some(page_count),
                wraps: std::mem::take(&mut pass.wraps),
                bookmarks: Some(std::mem::take(&mut pass.bookmarks)),
                bookmark_numbers: std::mem::take(&mut pass.bookmark_numbers),
                stored_number_refs: self.stored_refs,
                header_styles: if header_fields {
                    std::mem::take(&mut pass.styles)
                } else {
                    HeaderStyles::default()
                },
                note_places: std::mem::take(&mut pass.note_places),
                later_anchors: std::mem::take(&mut pass.later_anchors),
                note_heights: std::mem::take(&mut pass.note_heights),
            }));
        }

        if self.final_stored_refs_pass {
            return PassAction::Done;
        }

        if self.further_remaining > 0 {
            let moved = earlier.wraps.after(&pass.wraps);
            let grew = earlier.later_anchors.join(&pass.later_anchors);
            let converged = moved.is_none()
                && earlier.bookmarks.as_ref() == Some(&pass.bookmarks)
                && pass.bookmark_numbers == earlier.bookmark_numbers
                && pass.note_places == earlier.note_places
                && !grew
                && !pass.notes_missed;
            if !converged {
                self.further_remaining -= 1;
                if let Some(wraps) = moved {
                    earlier.wraps = wraps;
                }
                earlier.bookmarks = Some(std::mem::take(&mut pass.bookmarks));
                earlier.bookmark_numbers = std::mem::take(&mut pass.bookmark_numbers);
                earlier.note_places = std::mem::take(&mut pass.note_places);
                earlier.note_heights = std::mem::take(&mut pass.note_heights);
                self.font_notes.add(std::mem::take(&mut pass.font_notes));
                return PassAction::Continue(Box::new(earlier));
            }
        }

        if self.stored_refs {
            self.final_stored_refs_pass = true;
            earlier.bookmarks = Some(std::mem::take(&mut pass.bookmarks));
            earlier.stored_number_refs = false;
            self.font_notes.add(std::mem::take(&mut pass.font_notes));
            return PassAction::Continue(Box::new(earlier));
        }

        PassAction::Done
    }
}

fn collect_mid_pass_preview(
    prepared: &PreparedDocx,
    pass_number: u8,
    emitted_pages: &mut usize,
    emitted_header_footer_lines: &mut Vec<crate::PlacedLine>,
    layout: &mut Layout<'_>,
    font_choice: &FontChoice<'_>,
) -> (Vec<Page>, Option<Vec<TextBlock>>, Option<TextMap>) {
    if pass_number != 1 || layout.finished_page_count() <= *emitted_pages {
        return (Vec::new(), None, None);
    }
    let finished_now = layout.finished_page_count();
    let provisional_count = count_factor(finished_now);
    let mut new_pages = Vec::new();
    for idx in *emitted_pages..finished_now {
        if let Some((page, header_footer_lines)) = layout.preview_page(idx, provisional_count) {
            new_pages.push(page);
            emitted_header_footer_lines.extend(header_footer_lines);
        }
    }
    let new_pages = font_choice
        .draw_symbol_stand_ins(DisplayList::new(new_pages))
        .into_pages();
    *emitted_pages = finished_now;
    let (tb, tm) =
        build_preview_text_for(prepared, emitted_header_footer_lines, layout.placed_lines());
    (new_pages, Some(tb), Some(tm))
}

fn build_preview_text_for(
    prepared: &PreparedDocx,
    emitted_header_footer_lines: &[crate::PlacedLine],
    body_placed: &[crate::PlacedLine],
) -> (Vec<TextBlock>, TextMap) {
    let mut combined = Vec::with_capacity(body_placed.len() + emitted_header_footer_lines.len());
    combined.extend(body_placed.iter().cloned());
    combined.extend(emitted_header_footer_lines.iter().cloned());
    let (lines, turned) = turned_apart(combined);
    let toc = prepared.body.table_of_contents.as_ref();
    let tb = text_blocks(&prepared.body.blocks, &lines, (&prepared.styles, toc));
    let paragraphs = text_addresses::story_paragraphs(
        &prepared.body.blocks,
        &prepared.sections,
        (&prepared.notes, &prepared.endnotes),
    );
    let tm = TextMap::new(paragraphs, &lines, turned);
    (tb, tm)
}

enum PassAction {
    Continue(Box<EarlierPass>),
    Done,
}
