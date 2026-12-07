//! Package-safe edit-time writeback of cached field results (`=` formulas and `SEQ` counters).
//!
//! Replaces only the cached result runs between `fldChar(separate)` and `fldChar(end)` (or the
//! inner runs of `w:fldSimple`), preserving run formatting (`<w:rPr>`), locked fields
//! (`w:fldLock="true"`), untouched bytes inside modified XML parts, and every untouched ZIP part.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::ops::Range;

use f_office_opc::{Package, PartChange};
use f_office_xml::{Document, Limits as XmlLimits, NodeId};

use super::PatchFault;
use super::build::{content_after, escaped, prefix, wrap_empty};
use crate::configuration::NumberSeparators;
use crate::fields_eval::{
    BookmarkContext, CellAddr, SeqTracker, TableFormulaCell, TableFormulaGrid, evaluate_formula,
    evaluate_table_formulas, parse_seq_field,
};
use crate::ns::W;
use crate::on_off;
use crate::params::HEADING_LEVELS;

/// Summary of cached field updates performed by field refresh.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct FieldRefreshReport {
    /// Number of `=` formula fields whose cached text was updated.
    pub updated_formulas: usize,
    /// Number of `SEQ` fields whose cached text was updated.
    pub updated_seq: usize,
    /// Number of `TOC` / `TOF` tables rebuilt or updated with resolved page numbers.
    pub updated_tocs: usize,
    /// Number of table formula cells that hit a dependency cycle (`FormulaError::Cycle`).
    pub formula_cycles: usize,
    /// Number of formula fields that evaluated to a Word error message.
    pub formula_errors: usize,
}

impl FieldRefreshReport {
    /// Total number of fields (`=`, `SEQ`, `TOC`/`TOF`) whose cached result changed.
    #[must_use]
    pub const fn total_updated(self) -> usize {
        self.updated_formulas + self.updated_seq + self.updated_tocs
    }
}

/// Field character delimiter kind from `w:fldChar/@w:fldCharType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FldCharKind {
    Begin,
    Separate,
    End,
}

/// Parses `w:fldChar/@w:fldCharType` into a typed [`FldCharKind`].
pub(super) fn fld_char_kind(doc: &Document, fld_char: NodeId) -> Option<FldCharKind> {
    match doc.attribute(fld_char, Some(W), "fldCharType")? {
        "begin" => Some(FldCharKind::Begin),
        "separate" => Some(FldCharKind::Separate),
        "end" => Some(FldCharKind::End),
        _ => None,
    }
}

/// Planned ZIP part replacements produced by [`plan_field_refresh`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct FieldRefreshPlan {
    replacements: Vec<(String, Vec<u8>)>,
    /// Counts of updated fields and formula diagnostics.
    pub report: FieldRefreshReport,
}

impl FieldRefreshPlan {
    /// Returns `true` when no part bytes need to be rewritten.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.replacements.is_empty()
    }

    /// Borrows the planned part replacements for `f_office_opc::write_package`.
    #[must_use]
    pub fn part_changes(&self) -> Vec<PartChange<'_>> {
        self.replacements
            .iter()
            .map(|(name, data)| PartChange::Replace { name, data })
            .collect()
    }
}

/// Computes package-safe cached field updates across the main document story (formulas and `SEQ`)
/// and any linked headers/footers (formulas and read-only `SEQ \c`).
///
/// # Errors
///
/// Returns [`PatchFault`] when the main document part cannot be opened or parsed as XML within
/// `limits`.
pub fn plan_field_refresh(
    package: &Package,
    separators: NumberSeparators,
    limits: &XmlLimits,
) -> Result<FieldRefreshPlan, PatchFault> {
    let main_name = package
        .main_document()
        .map_err(|err| PatchFault::MainPart(err.to_string()))?;
    let main_bytes = package
        .part(&main_name)
        .ok_or_else(|| PatchFault::NoSuchPart(main_name.clone()))?;
    let main_doc = Document::parse(main_bytes, limits).map_err(PatchFault::PartNotXml)?;

    let heading_styles = load_heading_styles(package, &main_name, limits);
    let bookmarks = collect_bookmarks(&main_doc, separators);
    let mut seq = SeqTracker::new();
    let mut plan = FieldRefreshPlan::default();

    if let Some(updated) = refresh_story(
        &main_doc,
        main_bytes,
        &heading_styles,
        &bookmarks,
        &mut seq,
        separators,
        true,
        &mut plan.report,
    ) {
        plan.replacements.push((main_name.clone(), updated));
    }

    for part_name in header_footer_parts(package, &main_name) {
        let Some(bytes) = package.part(&part_name) else {
            continue;
        };
        let Ok(doc) = Document::parse(bytes, limits) else {
            continue;
        };
        if let Some(updated) = refresh_story(
            &doc,
            bytes,
            &heading_styles,
            &bookmarks,
            &mut seq,
            separators,
            false,
            &mut plan.report,
        ) {
            plan.replacements.push((part_name, updated));
        }
    }

    Ok(plan)
}

fn header_footer_parts(package: &Package, main_name: &str) -> Vec<String> {
    let Ok(rels_part) = package.relationships(main_name) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for rel in &rels_part.relationships {
        if !rel.external
            && (rel.rel_type.ends_with("/header") || rel.rel_type.ends_with("/footer"))
            && !out.contains(&rel.target)
        {
            out.push(rel.target.clone());
        }
    }
    out
}

pub(super) fn load_heading_styles(
    package: &Package,
    main_name: &str,
    limits: &XmlLimits,
) -> HashMap<String, u8> {
    let mut resolved = HashMap::new();
    let Some(styles_name) = find_styles_part(package, main_name) else {
        return resolved;
    };
    let Some(bytes) = package.part(&styles_name) else {
        return resolved;
    };
    let Ok(doc) = Document::parse(bytes, limits) else {
        return resolved;
    };
    let Ok(root) = doc.root() else {
        return resolved;
    };
    let mut direct: HashMap<String, Option<u8>> = HashMap::new();
    let mut based_on: HashMap<String, String> = HashMap::new();
    for child in doc.child_elements(root) {
        if !doc.is(child, W, "style") {
            continue;
        }
        let Some(style_id) = doc.attribute(child, Some(W), "styleId") else {
            continue;
        };
        let lvl = doc
            .child(child, W, "pPr")
            .and_then(|ppr| read_outline_level(&doc, ppr));
        direct.insert(style_id.to_owned(), lvl);
        if let Some(parent) = doc
            .child(child, W, "basedOn")
            .and_then(|node| doc.attribute(node, Some(W), "val"))
        {
            based_on.insert(style_id.to_owned(), parent.to_owned());
        }
    }
    for style_id in direct.keys() {
        if let Some(lvl) = resolve_style_level(style_id, &direct, &based_on) {
            resolved.insert(style_id.clone(), lvl);
        }
    }
    resolved
}

fn find_styles_part(package: &Package, main_name: &str) -> Option<String> {
    let rels_part = package.relationships(main_name).ok()?;
    for rel in &rels_part.relationships {
        if !rel.external && rel.rel_type.ends_with("/styles") {
            return Some(rel.target.clone());
        }
    }
    None
}

fn resolve_style_level(
    style_id: &str,
    direct: &HashMap<String, Option<u8>>,
    based_on: &HashMap<String, String>,
) -> Option<u8> {
    let max_hops = usize::from(HEADING_LEVELS) * 2;
    let mut cur = style_id;
    for _ in 0..max_hops {
        if let Some(Some(lvl)) = direct.get(cur) {
            return Some(*lvl);
        }
        if let Some(parent) = based_on.get(cur) {
            cur = parent;
        } else {
            break;
        }
    }
    fallback_heading_level(style_id)
}

fn fallback_heading_level(style_id: &str) -> Option<u8> {
    let rest = style_id
        .strip_prefix("Heading")
        .or_else(|| style_id.strip_prefix("heading"))?;
    let level: u8 = rest.trim().parse().ok()?;
    (1..=HEADING_LEVELS).contains(&level).then_some(level)
}

fn read_outline_level(doc: &Document, ppr: NodeId) -> Option<u8> {
    let node = doc.child(ppr, W, "outlineLvl")?;
    let val = doc.attribute(node, Some(W), "val")?.parse::<u8>().ok()?;
    let max_zero_based = HEADING_LEVELS - 1;
    (val <= max_zero_based).then_some(val + 1)
}

pub(super) fn paragraph_heading_level(
    doc: &Document,
    para: NodeId,
    heading_styles: &HashMap<String, u8>,
) -> Option<u8> {
    let ppr = doc.child(para, W, "pPr")?;
    if let Some(lvl) = read_outline_level(doc, ppr) {
        return Some(lvl);
    }
    let style_id = doc
        .child(ppr, W, "pStyle")
        .and_then(|node| doc.attribute(node, Some(W), "val"))?;
    heading_styles
        .get(style_id)
        .copied()
        .or_else(|| fallback_heading_level(style_id))
}

fn collect_bookmarks(doc: &Document, separators: NumberSeparators) -> BookmarkContext {
    let Ok(root) = doc.root() else {
        return BookmarkContext::new();
    };
    let mut active: Vec<(String, String, String)> = Vec::new();
    let mut finished: Vec<(String, String)> = Vec::new();
    walk_bookmarks(doc, root, &mut active, &mut finished);
    let mut ctx = BookmarkContext::new();
    for (name, text) in finished {
        ctx.insert_text(&name, &text, separators);
    }
    ctx
}

fn walk_bookmarks(
    doc: &Document,
    node: NodeId,
    active: &mut Vec<(String, String, String)>,
    finished: &mut Vec<(String, String)>,
) {
    if doc.is(node, W, "del") || doc.is(node, W, "moveFrom") || doc.is(node, W, "instrText") {
        return;
    }
    if doc.is(node, W, "bookmarkStart") {
        if let (Some(id), Some(name)) = (
            doc.attribute(node, Some(W), "id"),
            doc.attribute(node, Some(W), "name"),
        ) {
            active.push((id.to_owned(), name.to_owned(), String::new()));
        }
        return;
    }
    if doc.is(node, W, "bookmarkEnd") {
        if let Some(id) = doc.attribute(node, Some(W), "id")
            && let Some(pos) = active.iter().position(|(open_id, _, _)| open_id == id)
        {
            let (_, name, text) = active.remove(pos);
            finished.push((name, text));
        }
        return;
    }
    if doc.is(node, W, "t") && !active.is_empty() {
        let text = collect_direct_text(doc, node);
        for (_, _, buf) in active.iter_mut() {
            buf.push_str(&text);
        }
        return;
    }
    for child in doc.child_elements(node) {
        walk_bookmarks(doc, child, active, finished);
    }
}

pub(super) fn collect_direct_text(doc: &Document, node: NodeId) -> String {
    let mut out = String::new();
    for &child in doc.children(node) {
        if let Some(text) = doc.text(child) {
            out.push_str(text);
        }
    }
    out
}

#[derive(Clone, Debug)]
enum FieldTarget {
    Complex {
        replace_range: Range<usize>,
        insert_separate: bool,
    },
    Simple {
        elem_span: Range<usize>,
    },
}

#[derive(Clone, Debug)]
struct FoundField {
    instr: String,
    cached_text: String,
    rpr_xml: String,
    target: FieldTarget,
}

#[derive(Clone, Debug)]
pub(super) struct ByteSplice {
    pub(super) range: Range<usize>,
    pub(super) replacement: String,
}

struct StoryContext<'a> {
    doc: &'a Document,
    bytes: &'a [u8],
    w_prefix: String,
    heading_styles: &'a HashMap<String, u8>,
    bookmarks: &'a BookmarkContext,
    seq: &'a mut SeqTracker,
    separators: NumberSeparators,
    is_main_body: bool,
    splices: Vec<ByteSplice>,
    report: &'a mut FieldRefreshReport,
}

pub(super) fn w_prefix_with_colon(doc: &Document, root: NodeId) -> Option<String> {
    let raw_prefix = prefix(doc, root).ok()?;
    Some(if raw_prefix.is_empty() {
        String::new()
    } else {
        format!("{raw_prefix}:")
    })
}

#[expect(
    clippy::too_many_arguments,
    reason = "single internal story-refresh entry point bundling read-only context and mutable report"
)]
fn refresh_story(
    doc: &Document,
    bytes: &[u8],
    heading_styles: &HashMap<String, u8>,
    bookmarks: &BookmarkContext,
    seq: &mut SeqTracker,
    separators: NumberSeparators,
    is_main_body: bool,
    report: &mut FieldRefreshReport,
) -> Option<Vec<u8>> {
    let root = doc.root().ok()?;
    let w_prefix = w_prefix_with_colon(doc, root)?;
    let container = if is_main_body {
        doc.child(root, W, "body")?
    } else {
        root
    };
    let mut ctx = StoryContext {
        doc,
        bytes,
        w_prefix,
        heading_styles,
        bookmarks,
        seq,
        separators,
        is_main_body,
        splices: Vec::new(),
        report,
    };
    ctx.walk_blocks(container);
    apply_byte_splices(bytes, ctx.splices)
}

impl StoryContext<'_> {
    fn walk_blocks(&mut self, container: NodeId) {
        for child in self.doc.child_elements(container) {
            if self.doc.is(child, W, "p") {
                self.process_paragraph(child);
            } else if self.doc.is(child, W, "tbl") {
                self.process_table(child);
            } else if self.doc.is(child, W, "sdt")
                && let Some(content) = self.doc.child(child, W, "sdtContent")
            {
                self.walk_blocks(content);
            }
        }
    }

    fn process_paragraph(&mut self, para: NodeId) {
        if self.is_main_body
            && let Some(level) = paragraph_heading_level(self.doc, para, self.heading_styles)
        {
            self.seq.on_heading(level);
        }
        let fields = collect_paragraph_fields(self.doc, self.bytes, para);
        for field in fields {
            self.evaluate_standalone_field(&field);
        }
    }

    fn evaluate_standalone_field(&mut self, field: &FoundField) {
        let instr = field.instr.trim();
        if let Some(new_text) = self.eval_seq(instr) {
            if new_text != field.cached_text {
                self.push_field_splice(field, &new_text);
                self.report.updated_seq += 1;
            }
            return;
        }
        if instr.starts_with('=') {
            let mut bm = self.bookmarks.clone();
            let new_text = match evaluate_formula(instr, &mut bm, self.separators) {
                Ok(res) => res.formatted,
                Err(err) => {
                    self.report.formula_errors += 1;
                    err.word_message()
                }
            };
            if new_text != field.cached_text {
                self.push_field_splice(field, &new_text);
                self.report.updated_formulas += 1;
            }
        }
    }

    fn eval_seq(&mut self, instr: &str) -> Option<String> {
        parse_seq_field(instr)?;
        if self.is_main_body {
            self.seq.evaluate(instr, self.separators)
        } else {
            self.seq.evaluate_readonly(instr, self.separators)
        }
    }

    fn process_table(&mut self, tbl: NodeId) {
        let (rows_grid, cell_targets) = self.collect_table_grid(tbl);
        if cell_targets.is_empty() {
            return;
        }
        let grid = TableFormulaGrid::new(rows_grid);
        let eval = evaluate_table_formulas(&grid, self.bookmarks, self.separators);
        self.report.formula_cycles += eval.cycles.len();

        for (addr, field) in cell_targets {
            let Some(outcome) = eval.results.get(&addr) else {
                continue;
            };
            let new_text = match outcome {
                Ok(res) => res.formatted.clone(),
                Err(err) => {
                    self.report.formula_errors += 1;
                    err.word_message()
                }
            };
            if new_text != field.cached_text {
                self.push_field_splice(&field, &new_text);
                self.report.updated_formulas += 1;
            }
        }
    }

    fn collect_table_grid(
        &mut self,
        tbl: NodeId,
    ) -> (Vec<Vec<TableFormulaCell>>, HashMap<CellAddr, FoundField>) {
        let mut rows_grid: Vec<Vec<TableFormulaCell>> = Vec::new();
        let mut cell_targets: HashMap<CellAddr, FoundField> = HashMap::new();
        for row_node in self.doc.child_elements(tbl) {
            if !self.doc.is(row_node, W, "tr") {
                continue;
            }
            let row_idx = rows_grid.len();
            let mut row_cells = Vec::new();
            for cell_node in self.doc.child_elements(row_node) {
                if !self.doc.is(cell_node, W, "tc") {
                    continue;
                }
                let col_idx = row_cells.len();
                let (cell_entry, formula_field) = self.scan_table_cell(cell_node);
                if let Some(field) = formula_field {
                    cell_targets.insert(
                        CellAddr {
                            row: row_idx,
                            col: col_idx,
                        },
                        field,
                    );
                }
                row_cells.push(cell_entry);
            }
            rows_grid.push(row_cells);
        }
        (rows_grid, cell_targets)
    }

    fn scan_table_cell(&mut self, cell_node: NodeId) -> (TableFormulaCell, Option<FoundField>) {
        let mut formula_field: Option<FoundField> = None;
        let mut visible_text = String::new();

        for child in self.doc.child_elements(cell_node) {
            if self.doc.is(child, W, "tbl") {
                self.process_table(child);
            } else if self.doc.is(child, W, "p") {
                self.scan_cell_paragraph(child, &mut formula_field, &mut visible_text);
            }
        }

        if let Some(field) = formula_field {
            let cell = TableFormulaCell::formula(field.instr.clone());
            (cell, Some(field))
        } else {
            (TableFormulaCell::text(visible_text), None)
        }
    }

    fn scan_cell_paragraph(
        &mut self,
        para: NodeId,
        formula_field: &mut Option<FoundField>,
        visible_text: &mut String,
    ) {
        if self.is_main_body
            && let Some(level) = paragraph_heading_level(self.doc, para, self.heading_styles)
        {
            self.seq.on_heading(level);
        }
        for field in collect_paragraph_fields(self.doc, self.bytes, para) {
            let instr = field.instr.trim();
            if let Some(seq_text) = self.eval_seq(instr) {
                if seq_text != field.cached_text {
                    self.push_field_splice(&field, &seq_text);
                    self.report.updated_seq += 1;
                }
            } else if instr.starts_with('=') && formula_field.is_none() {
                *formula_field = Some(field);
            }
        }
        if formula_field.is_none() {
            if !visible_text.is_empty() {
                visible_text.push(' ');
            }
            collect_visible_para_text(self.doc, para, visible_text);
        }
    }

    fn push_field_splice(&mut self, field: &FoundField, new_text: &str) {
        let run_xml = build_result_run(&self.w_prefix, &field.rpr_xml, new_text);
        match &field.target {
            FieldTarget::Complex {
                replace_range,
                insert_separate,
            } => {
                let mut replacement = String::new();
                if *insert_separate {
                    let p = &self.w_prefix;
                    let _ = write!(
                        replacement,
                        "<{p}r>{}<{p}fldChar {p}fldCharType=\"separate\"/></{p}r>",
                        field.rpr_xml
                    );
                }
                replacement.push_str(&run_xml);
                self.splices.push(ByteSplice {
                    range: replace_range.clone(),
                    replacement,
                });
            }
            FieldTarget::Simple { elem_span } => {
                if let Some(wrapped) = wrap_empty(self.bytes, elem_span, &run_xml) {
                    self.splices.push(ByteSplice {
                        range: elem_span.clone(),
                        replacement: wrapped,
                    });
                } else if let Some(inner) = content_after(self.bytes, elem_span, None) {
                    self.splices.push(ByteSplice {
                        range: inner,
                        replacement: run_xml,
                    });
                }
            }
        }
    }
}

fn build_result_run(w_prefix: &str, rpr_xml: &str, text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let body = escaped(text);
    format!(
        "<{w_prefix}r>{rpr_xml}<{w_prefix}t xml:space=\"preserve\">{body}</{w_prefix}t></{w_prefix}r>"
    )
}

pub(super) fn collect_visible_para_text(doc: &Document, node: NodeId, out: &mut String) {
    if doc.is(node, W, "pPr")
        || doc.is(node, W, "rPr")
        || doc.is(node, W, "del")
        || doc.is(node, W, "moveFrom")
        || doc.is(node, W, "instrText")
    {
        return;
    }
    if doc.is(node, W, "t") {
        out.push_str(&collect_direct_text(doc, node));
        return;
    }
    for child in doc.child_elements(node) {
        collect_visible_para_text(doc, child, out);
    }
}

struct ActiveComplex {
    parent: NodeId,
    locked: bool,
    has_nested: bool,
    instr: String,
    cached_text: String,
    code_rpr: Option<String>,
    result_rpr: Option<String>,
    separate_end: Option<usize>,
}

fn collect_paragraph_fields(doc: &Document, bytes: &[u8], para: NodeId) -> Vec<FoundField> {
    let mut found = Vec::new();
    let mut stack: Vec<ActiveComplex> = Vec::new();
    walk_inline_fields(doc, bytes, para, &mut stack, &mut found);
    found
}

fn walk_inline_fields(
    doc: &Document,
    bytes: &[u8],
    parent: NodeId,
    stack: &mut Vec<ActiveComplex>,
    found: &mut Vec<FoundField>,
) {
    for child in doc.child_elements(parent) {
        if doc.is(child, W, "pPr") || doc.is(child, W, "del") || doc.is(child, W, "moveFrom") {
            continue;
        }
        if doc.is(child, W, "fldSimple") {
            if let Some(simple) = read_simple_field(doc, bytes, child) {
                found.push(simple);
            }
            continue;
        }
        if doc.is(child, W, "r") {
            handle_run_field_parts(doc, bytes, parent, child, stack, found);
            continue;
        }
        if doc.is(child, W, "hyperlink")
            || doc.is(child, W, "ins")
            || doc.is(child, W, "moveTo")
            || doc.is(child, W, "smartTag")
            || doc.is(child, W, "sdt")
            || doc.is(child, W, "sdtContent")
        {
            walk_inline_fields(doc, bytes, child, stack, found);
        }
    }
}

fn handle_run_field_parts(
    doc: &Document,
    bytes: &[u8],
    parent: NodeId,
    run: NodeId,
    stack: &mut Vec<ActiveComplex>,
    found: &mut Vec<FoundField>,
) {
    let Ok(run_span) = doc.span(run) else {
        return;
    };
    let rpr_xml = extract_rpr_xml(doc, bytes, run);
    if let Some(fld_char) = doc.child(run, W, "fldChar") {
        handle_fld_char(doc, fld_char, parent, run_span, rpr_xml, stack, found);
    } else if let Some(top) = stack.last_mut() {
        append_run_field_text(doc, run, rpr_xml, top);
    }
}

fn handle_fld_char(
    doc: &Document,
    fld_char: NodeId,
    parent: NodeId,
    run_span: Range<usize>,
    rpr_xml: Option<String>,
    stack: &mut Vec<ActiveComplex>,
    found: &mut Vec<FoundField>,
) {
    let Some(kind) = fld_char_kind(doc, fld_char) else {
        return;
    };
    match kind {
        FldCharKind::Begin => {
            if let Some(top) = stack.last_mut() {
                top.has_nested = true;
            }
            let locked = doc
                .attribute(fld_char, Some(W), "fldLock")
                .is_some_and(|v| on_off::read(v) == Some(true));
            stack.push(ActiveComplex {
                parent,
                locked,
                has_nested: false,
                instr: String::new(),
                cached_text: String::new(),
                code_rpr: rpr_xml,
                result_rpr: None,
                separate_end: None,
            });
        }
        FldCharKind::Separate => {
            if let Some(top) = stack.last_mut()
                && top.parent == parent
                && top.separate_end.is_none()
            {
                top.separate_end = Some(run_span.end);
            }
        }
        FldCharKind::End => close_complex_field(parent, run_span.start, stack, found),
    }
}

fn close_complex_field(
    parent: NodeId,
    end_run_start: usize,
    stack: &mut Vec<ActiveComplex>,
    found: &mut Vec<FoundField>,
) {
    let Some(active) = stack.pop() else {
        return;
    };
    if active.locked || active.has_nested || active.parent != parent {
        return;
    }
    let (replace_range, insert_separate) = match active.separate_end {
        Some(sep_end) if sep_end <= end_run_start => (sep_end..end_run_start, false),
        None => (end_run_start..end_run_start, true),
        Some(_) => return,
    };
    found.push(FoundField {
        instr: active.instr,
        cached_text: active.cached_text,
        rpr_xml: active.result_rpr.or(active.code_rpr).unwrap_or_default(),
        target: FieldTarget::Complex {
            replace_range,
            insert_separate,
        },
    });
}

fn append_run_field_text(
    doc: &Document,
    run: NodeId,
    rpr_xml: Option<String>,
    top: &mut ActiveComplex,
) {
    if top.separate_end.is_none() {
        if top.code_rpr.is_none() && rpr_xml.is_some() {
            top.code_rpr = rpr_xml;
        }
        for child in doc.child_elements(run) {
            if doc.is(child, W, "instrText") {
                top.instr.push_str(&collect_direct_text(doc, child));
            }
        }
    } else {
        if top.result_rpr.is_none() && rpr_xml.is_some() {
            top.result_rpr = rpr_xml;
        }
        for child in doc.child_elements(run) {
            if doc.is(child, W, "t") {
                top.cached_text.push_str(&collect_direct_text(doc, child));
            }
        }
    }
}

fn read_simple_field(doc: &Document, bytes: &[u8], node: NodeId) -> Option<FoundField> {
    if doc
        .attribute(node, Some(W), "fldLock")
        .is_some_and(|v| on_off::read(v) == Some(true))
    {
        return None;
    }
    let instr = doc.attribute(node, Some(W), "instr")?.to_owned();
    let elem_span = doc.span(node).ok()?;
    let mut rpr_xml = None;
    let mut cached_text = String::new();
    for child in doc.child_elements(node) {
        if doc.is(child, W, "r") {
            if rpr_xml.is_none() {
                rpr_xml = extract_rpr_xml(doc, bytes, child);
            }
            for sub in doc.child_elements(child) {
                if doc.is(sub, W, "t") {
                    cached_text.push_str(&collect_direct_text(doc, sub));
                }
            }
        }
    }
    Some(FoundField {
        instr,
        cached_text,
        rpr_xml: rpr_xml.unwrap_or_default(),
        target: FieldTarget::Simple { elem_span },
    })
}

fn extract_rpr_xml(doc: &Document, bytes: &[u8], run: NodeId) -> Option<String> {
    let rpr = doc.child(run, W, "rPr")?;
    let span = doc.span(rpr).ok()?;
    let slice = bytes.get(span)?;
    Some(String::from_utf8_lossy(slice).into_owned())
}

pub(super) fn apply_byte_splices(bytes: &[u8], mut splices: Vec<ByteSplice>) -> Option<Vec<u8>> {
    if splices.is_empty() {
        return None;
    }
    splices.sort_by_key(|s| (s.range.start, s.range.end));
    // Guard against any overlapping spans (fail closed by skipping overlaps).
    let mut non_overlapping: Vec<ByteSplice> = Vec::with_capacity(splices.len());
    let mut last_end = 0usize;
    for splice in splices {
        if splice.range.start >= last_end && splice.range.end <= bytes.len() {
            last_end = splice.range.end;
            non_overlapping.push(splice);
        }
    }
    if non_overlapping.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len());
    let mut cursor = 0usize;
    for splice in non_overlapping {
        if let Some(prefix_bytes) = bytes.get(cursor..splice.range.start) {
            out.extend_from_slice(prefix_bytes);
        }
        out.extend_from_slice(splice.replacement.as_bytes());
        cursor = splice.range.end;
    }
    if let Some(tail) = bytes.get(cursor..) {
        out.extend_from_slice(tail);
    }
    (out != bytes).then_some(out)
}
