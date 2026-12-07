//! Package-safe `TOC` (Table of Contents) and `TOF` (`TOC \c`) rebuild and page-number writeback.
//!
//! Pass 1 discovers heading paragraphs (via `w:outlineLvl` or styles) and caption paragraphs (via
//! `SEQ <id>` fields), ensures every target paragraph carries a stable `_Toc...` bookmark, and
//! synthesizes WordprocessingML TOC entry paragraphs with dot-leader tabs, optional hyperlinks,
//! and nested `PAGEREF` fields. Subsequent passes supply laid-out 1-based page numbers to update
//! the cached `PAGEREF` text until page numbers converge.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;

use f_office_opc::{Package, PartChange};
use f_office_units::Length;
use f_office_units::scale::THOUSANDTHS;
use f_office_xml::{Document, Limits as XmlLimits, NodeId};

use super::PatchFault;
use super::build::{end_tag_start, escaped, start_tag_end};
use super::fields::{
    ByteSplice, FldCharKind, apply_byte_splices, collect_direct_text, collect_visible_para_text,
    fld_char_kind, load_heading_styles, paragraph_heading_level, w_prefix_with_colon,
};
use crate::fields_eval::{
    ParsedTocField, TocEntrySpec, TocKind, parse_seq_field, parse_toc_field, render_toc_xml,
};
use crate::ns::W;
use crate::on_off;
use crate::params::{DEFAULT_MARGIN, DEFAULT_PAGE_SIZE};

/// Base numeric offset for synthesized `_Toc` bookmark names (`1_000_000`).
const TOC_BOOKMARK_BASE: u64 = (THOUSANDTHS as u64) * (THOUSANDTHS as u64);

/// Planned ZIP part replacements produced by [`plan_toc_refresh`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct TocRefreshPlan {
    replacement: Option<(String, Vec<u8>)>,
    /// Number of `TOC` / `TOF` fields found in the main document body (whether or not bytes changed).
    pub toc_count: usize,
    /// Number of `TOC` / `TOF` fields whose XML changed in this pass.
    pub updated_tocs: usize,
}

impl TocRefreshPlan {
    /// Returns `true` when no part bytes need to be rewritten.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.replacement.is_none()
    }

    /// Borrows the planned part replacements for `f_office_opc::write_package`.
    #[must_use]
    pub fn part_changes(&self) -> Vec<PartChange<'_>> {
        self.replacement
            .as_ref()
            .map(|(name, data)| PartChange::Replace { name, data })
            .into_iter()
            .collect()
    }
}

/// Rebuilds all unlocked `TOC` and `TOC \c` (`TOF`) fields in the main document part, inserting
/// stable `_Toc...` bookmarks on target paragraphs where absent and writing resolved 1-based page
/// numbers from `page_numbers` (defaulting to `"1"` when a bookmark has not been laid out yet).
///
/// # Errors
///
/// Returns [`PatchFault`] when the main document part cannot be opened or parsed as XML within
/// `limits`.
pub fn plan_toc_refresh(
    package: &Package,
    page_numbers: &BTreeMap<String, usize>,
    limits: &XmlLimits,
) -> Result<TocRefreshPlan, PatchFault> {
    let main_name = package
        .main_document()
        .map_err(|err| PatchFault::MainPart(err.to_string()))?;
    let main_bytes = package
        .part(&main_name)
        .ok_or_else(|| PatchFault::NoSuchPart(main_name.clone()))?;
    let main_doc = Document::parse(main_bytes, limits).map_err(PatchFault::PartNotXml)?;

    let Ok(root) = main_doc.root() else {
        return Ok(TocRefreshPlan::default());
    };
    let Some(body) = main_doc.child(root, W, "body") else {
        return Ok(TocRefreshPlan::default());
    };
    let Some(w_prefix) = w_prefix_with_colon(&main_doc, root) else {
        return Ok(TocRefreshPlan::default());
    };

    let regions = find_toc_regions(&main_doc, body);
    if regions.is_empty() {
        return Ok(TocRefreshPlan::default());
    }

    let heading_styles = load_heading_styles(package, &main_name, limits);
    let tab_pos_twips = body_text_width_twips(&main_doc, body);
    let mut bookmarks = collect_existing_bookmarks(&main_doc, root);
    let candidates =
        collect_target_paragraphs(&main_doc, main_bytes, body, &heading_styles, &regions);

    let (splices, updated_tocs) = build_toc_splices(
        main_bytes,
        &w_prefix,
        &regions,
        &candidates,
        &mut bookmarks,
        page_numbers,
        tab_pos_twips,
    );

    let replacement = apply_byte_splices(main_bytes, splices).map(|updated| (main_name, updated));
    Ok(TocRefreshPlan {
        replacement,
        toc_count: regions.len(),
        updated_tocs,
    })
}

#[derive(Clone, Debug)]
struct TocRegion {
    replace_span: Range<usize>,
    instr: String,
    spec: ParsedTocField,
}

#[derive(Default)]
struct RegionScanState {
    depth: usize,
    locked: bool,
    start_para_start: Option<usize>,
    in_code: bool,
    instr: String,
}

fn find_toc_regions(doc: &Document, container: NodeId) -> Vec<TocRegion> {
    let mut regions = Vec::new();
    let mut state = RegionScanState::default();
    for child in doc.child_elements(container) {
        if doc.is(child, W, "p") {
            scan_para_for_toc(doc, child, &mut state, &mut regions);
        } else if doc.is(child, W, "sdt")
            && let Some(content) = doc.child(child, W, "sdtContent")
        {
            regions.extend(find_toc_regions(doc, content));
        }
    }
    regions
}

fn scan_para_for_toc(
    doc: &Document,
    para: NodeId,
    state: &mut RegionScanState,
    regions: &mut Vec<TocRegion>,
) {
    let Ok(para_span) = doc.span(para) else {
        return;
    };
    let mut runs = Vec::new();
    collect_para_runs(doc, para, &mut runs);
    for run in runs {
        if let Some(fld_char) = doc.child(run, W, "fldChar") {
            step_toc_fld_char(doc, fld_char, &para_span, state, regions);
        } else if state.depth == 1 && state.in_code {
            append_run_instr_text(doc, run, &mut state.instr);
        }
    }
}

fn step_toc_fld_char(
    doc: &Document,
    fld_char: NodeId,
    para_span: &Range<usize>,
    state: &mut RegionScanState,
    regions: &mut Vec<TocRegion>,
) {
    let Some(kind) = fld_char_kind(doc, fld_char) else {
        return;
    };
    match kind {
        FldCharKind::Begin => {
            if state.depth == 0 {
                state.start_para_start = Some(para_span.start);
                state.locked = doc
                    .attribute(fld_char, Some(W), "fldLock")
                    .is_some_and(|v| on_off::read(v) == Some(true));
                state.in_code = true;
                state.instr.clear();
            }
            state.depth += 1;
        }
        FldCharKind::Separate => {
            if state.depth == 1 {
                state.in_code = false;
            }
        }
        FldCharKind::End => {
            if state.depth == 1 {
                if !state.locked
                    && let Some(start) = state.start_para_start
                    && let Some(spec) = parse_toc_field(&state.instr)
                {
                    regions.push(TocRegion {
                        replace_span: start..para_span.end,
                        instr: state.instr.clone(),
                        spec,
                    });
                }
                *state = RegionScanState::default();
            } else {
                state.depth = state.depth.saturating_sub(1);
            }
        }
    }
}

fn collect_para_runs(doc: &Document, node: NodeId, out: &mut Vec<NodeId>) {
    for child in doc.child_elements(node) {
        if doc.is(child, W, "pPr") || doc.is(child, W, "del") || doc.is(child, W, "moveFrom") {
            continue;
        }
        if doc.is(child, W, "r") {
            out.push(child);
        } else if doc.is(child, W, "hyperlink")
            || doc.is(child, W, "ins")
            || doc.is(child, W, "moveTo")
            || doc.is(child, W, "smartTag")
            || doc.is(child, W, "sdt")
            || doc.is(child, W, "sdtContent")
        {
            collect_para_runs(doc, child, out);
        }
    }
}

struct BookmarkRegistry {
    names: HashSet<String>,
    next_id: u64,
    next_seq: u64,
    assigned_by_para: HashMap<usize, String>,
}

impl BookmarkRegistry {
    fn allocate(&mut self) -> (u64, String) {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        loop {
            self.next_seq = self.next_seq.saturating_add(1);
            let candidate = format!("_Toc{}", TOC_BOOKMARK_BASE + self.next_seq);
            if self.names.insert(candidate.clone()) {
                return (id, candidate);
            }
        }
    }
}

fn collect_existing_bookmarks(doc: &Document, root: NodeId) -> BookmarkRegistry {
    let mut names = HashSet::new();
    let mut max_id = 0u64;
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if doc.is(node, W, "bookmarkStart") {
            if let Some(name) = doc.attribute(node, Some(W), "name") {
                names.insert(name.to_owned());
            }
            if let Some(id_str) = doc.attribute(node, Some(W), "id")
                && let Ok(id) = id_str.parse::<u64>()
            {
                max_id = max_id.max(id);
            }
        }
        stack.extend(doc.child_elements(node));
    }
    BookmarkRegistry {
        names,
        next_id: max_id.saturating_add(1),
        next_seq: 0,
        assigned_by_para: HashMap::new(),
    }
}

struct TargetParagraph {
    para_start: usize,
    after_ppr_offset: usize,
    end_tag_offset: usize,
    outline_level: Option<u8>,
    seq_identifiers: Vec<String>,
    text: String,
    existing_bookmark: Option<String>,
}

fn collect_target_paragraphs(
    doc: &Document,
    bytes: &[u8],
    container: NodeId,
    heading_styles: &HashMap<String, u8>,
    regions: &[TocRegion],
) -> Vec<TargetParagraph> {
    let mut out = Vec::new();
    walk_target_paragraphs(doc, bytes, container, heading_styles, regions, &mut out);
    out
}

fn walk_target_paragraphs(
    doc: &Document,
    bytes: &[u8],
    node: NodeId,
    heading_styles: &HashMap<String, u8>,
    regions: &[TocRegion],
    out: &mut Vec<TargetParagraph>,
) {
    for child in doc.child_elements(node) {
        if doc.is(child, W, "p") {
            if let Some(target) = read_target_paragraph(doc, bytes, child, heading_styles, regions)
            {
                out.push(target);
            }
        } else if doc.is(child, W, "sdt") {
            if let Some(content) = doc.child(child, W, "sdtContent") {
                walk_target_paragraphs(doc, bytes, content, heading_styles, regions, out);
            }
        } else if doc.is(child, W, "tbl") || doc.is(child, W, "tr") || doc.is(child, W, "tc") {
            walk_target_paragraphs(doc, bytes, child, heading_styles, regions, out);
        }
    }
}

fn read_target_paragraph(
    doc: &Document,
    bytes: &[u8],
    para: NodeId,
    heading_styles: &HashMap<String, u8>,
    regions: &[TocRegion],
) -> Option<TargetParagraph> {
    let span = doc.span(para).ok()?;
    if regions
        .iter()
        .any(|r| span.start >= r.replace_span.start && span.end <= r.replace_span.end)
    {
        return None;
    }
    let outline_level = paragraph_heading_level(doc, para, heading_styles);
    let seq_identifiers = collect_paragraph_seq_ids(doc, para);
    if outline_level.is_none() && seq_identifiers.is_empty() {
        return None;
    }
    let mut raw_text = String::new();
    collect_visible_para_text(doc, para, &mut raw_text);
    let text = raw_text.replace(['\t', '\n'], " ").trim().to_owned();
    if text.is_empty() {
        return None;
    }
    let after_ppr_offset = doc
        .child(para, W, "pPr")
        .and_then(|ppr| doc.span(ppr).ok())
        .map_or_else(|| start_tag_end(bytes, span.start), |ppr_span| ppr_span.end);
    let end_tag_offset = end_tag_start(bytes, &span);
    if after_ppr_offset > end_tag_offset {
        return None;
    }
    let existing_bookmark = find_para_bookmark(doc, para);
    Some(TargetParagraph {
        para_start: span.start,
        after_ppr_offset,
        end_tag_offset,
        outline_level,
        seq_identifiers,
        text,
        existing_bookmark,
    })
}

fn find_para_bookmark(doc: &Document, para: NodeId) -> Option<String> {
    let mut fallback = None;
    for child in doc.child_elements(para) {
        if doc.is(child, W, "bookmarkStart")
            && let Some(name) = doc.attribute(child, Some(W), "name")
        {
            if name.starts_with("_Toc") {
                return Some(name.to_owned());
            }
            if fallback.is_none() && !name.is_empty() {
                fallback = Some(name.to_owned());
            }
        }
    }
    fallback
}

fn collect_paragraph_seq_ids(doc: &Document, para: NodeId) -> Vec<String> {
    let mut ids = Vec::new();
    for child in doc.child_elements(para) {
        if doc.is(child, W, "fldSimple")
            && let Some(instr) = doc.attribute(child, Some(W), "instr")
        {
            push_seq_id(instr, &mut ids);
        }
    }
    collect_complex_seq_ids(doc, para, &mut ids);
    ids
}

fn push_seq_id(instr: &str, ids: &mut Vec<String>) {
    if let Some(parsed) = parse_seq_field(instr)
        && !ids.contains(&parsed.identifier)
    {
        ids.push(parsed.identifier);
    }
}

fn collect_complex_seq_ids(doc: &Document, para: NodeId, ids: &mut Vec<String>) {
    let mut runs = Vec::new();
    collect_para_runs(doc, para, &mut runs);
    let mut in_code = false;
    let mut instr = String::new();
    for run in runs {
        if let Some(fld_char) = doc.child(run, W, "fldChar") {
            match fld_char_kind(doc, fld_char) {
                Some(FldCharKind::Begin) => {
                    in_code = true;
                    instr.clear();
                }
                Some(FldCharKind::Separate | FldCharKind::End) => {
                    if in_code {
                        push_seq_id(&instr, ids);
                    }
                    in_code = false;
                }
                None => {}
            }
        } else if in_code {
            append_run_instr_text(doc, run, &mut instr);
        }
    }
}

fn append_run_instr_text(doc: &Document, run: NodeId, instr: &mut String) {
    for sub in doc.child_elements(run) {
        if doc.is(sub, W, "instrText") {
            instr.push_str(&collect_direct_text(doc, sub));
        }
    }
}

fn build_toc_splices(
    bytes: &[u8],
    w_prefix: &str,
    regions: &[TocRegion],
    candidates: &[TargetParagraph],
    bookmarks: &mut BookmarkRegistry,
    page_numbers: &BTreeMap<String, usize>,
    tab_pos_twips: i64,
) -> (Vec<ByteSplice>, usize) {
    let mut splices = Vec::new();
    let mut updated_tocs = 0usize;

    for region in regions {
        let entries = build_entries_for_region(
            w_prefix,
            &region.spec,
            candidates,
            bookmarks,
            page_numbers,
            &mut splices,
        );
        let rendered = render_toc_xml(
            w_prefix,
            &region.instr,
            &region.spec,
            &entries,
            tab_pos_twips,
            escaped,
        );
        let existing = bytes.get(region.replace_span.clone()).unwrap_or_default();
        if existing != rendered.as_bytes() {
            updated_tocs += 1;
            splices.push(ByteSplice {
                range: region.replace_span.clone(),
                replacement: rendered,
            });
        }
    }
    (splices, updated_tocs)
}

fn build_entries_for_region(
    w_prefix: &str,
    spec: &ParsedTocField,
    candidates: &[TargetParagraph],
    bookmarks: &mut BookmarkRegistry,
    page_numbers: &BTreeMap<String, usize>,
    splices: &mut Vec<ByteSplice>,
) -> Vec<TocEntrySpec> {
    let mut entries = Vec::new();
    for target in candidates {
        let Some(level) = match_target_level(spec, target) else {
            continue;
        };
        let bookmark = ensure_target_bookmark(w_prefix, target, bookmarks, splices);
        let page_text = page_numbers
            .get(&bookmark)
            .map_or_else(|| "1".to_owned(), usize::to_string);
        entries.push(TocEntrySpec {
            level,
            text: target.text.clone(),
            bookmark,
            page_text,
        });
    }
    entries
}

fn match_target_level(spec: &ParsedTocField, target: &TargetParagraph) -> Option<u8> {
    match &spec.kind {
        TocKind::Headings {
            min_level,
            max_level,
        } => target
            .outline_level
            .filter(|lvl| lvl >= min_level && lvl <= max_level),
        TocKind::Sequence { identifier } => {
            target.seq_identifiers.contains(identifier).then_some(1)
        }
    }
}

fn ensure_target_bookmark(
    w_prefix: &str,
    target: &TargetParagraph,
    bookmarks: &mut BookmarkRegistry,
    splices: &mut Vec<ByteSplice>,
) -> String {
    if let Some(existing) = &target.existing_bookmark {
        return existing.clone();
    }
    if let Some(assigned) = bookmarks.assigned_by_para.get(&target.para_start) {
        return assigned.clone();
    }
    let (id, name) = bookmarks.allocate();
    bookmarks
        .assigned_by_para
        .insert(target.para_start, name.clone());
    splices.push(ByteSplice {
        range: target.after_ppr_offset..target.after_ppr_offset,
        replacement: format!(
            "<{w_prefix}bookmarkStart {w_prefix}id=\"{id}\" {w_prefix}name=\"{name}\"/>"
        ),
    });
    splices.push(ByteSplice {
        range: target.end_tag_offset..target.end_tag_offset,
        replacement: format!("<{w_prefix}bookmarkEnd {w_prefix}id=\"{id}\"/>"),
    });
    name
}

fn body_text_width_twips(doc: &Document, body: NodeId) -> i64 {
    let to_twips = |len: Length| len.units() / Length::UNITS_PER_TWIP;
    let default_page_w = to_twips(DEFAULT_PAGE_SIZE.0);
    let default_margin = to_twips(DEFAULT_MARGIN);
    let default_width = default_page_w - 2 * default_margin;
    let Some(sect_pr) = doc.child(body, W, "sectPr") else {
        return default_width;
    };
    let page_w = doc
        .child(sect_pr, W, "pgSz")
        .and_then(|n| doc.attribute(n, Some(W), "w"))
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(default_page_w);
    let pg_mar = doc.child(sect_pr, W, "pgMar");
    let left = pg_mar
        .and_then(|n| doc.attribute(n, Some(W), "left"))
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(default_margin);
    let right = pg_mar
        .and_then(|n| doc.attribute(n, Some(W), "right"))
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(default_margin);
    let width = page_w.saturating_sub(left).saturating_sub(right);
    if width > 0 { width } else { default_width }
}
