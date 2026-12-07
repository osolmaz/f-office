//! Deterministic DOCX-to-DOCX redline generation (`f_office::redline`): compares two DOCX
//! revisions (`original_docx`, `revised_docx`) using Patience + LCS block alignment and
//! word-level diffing, compiles minimal RFC 5261 [`Operation`]s, and applies them onto
//! `original_docx` with [`TrackChanges`].
//!
//! Because `original_docx` is the base package, every untouched part (styles, theme, numbering,
//! headers, footers, footnotes, images, and relationships) survives byte-for-byte.

use std::collections::{HashMap, HashSet};
use std::num::NonZeroUsize;
use std::ops::Range;

use f_office_docx::{Options as DocxOptions, PreparedDocx};
use f_office_opc::Package;
use f_office_xml::{Document as XmlDoc, NodeId};

const W_NS: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const W_STRICT_NS: &str = "http://purl.oclc.org/ooxml/wordprocessingml/main";
const M_NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/math";
const M_STRICT_NS: &str = "http://purl.oclc.org/ooxml/officeDocument/math";
const XML_ALIASES: &[(&str, &str)] = &[(W_STRICT_NS, W_NS), (M_STRICT_NS, M_NS)];

use crate::edit::{
    At, EditError, EditFault, EditLimits, EditOptions, Edited, Operation, PatchFault, Payload,
    Position, TrackChanges, Verb, apply,
};
use crate::{Address, AddressStep, Target, TextBlock, TextBlockKind, Warned, Warnings};

/// Maximum DP table cells (`len_a * len_b`) for exact LCS before falling back to linear pairing.
const MAX_DP_CELLS: usize = 250_000;

/// Minimum word-set Jaccard similarity (numerator / denominator) to pair two differing paragraphs
/// as a tracked in-place modification rather than a delete + insert.
const MIN_SIMILARITY_NUM: usize = 3;
const MIN_SIMILARITY_DEN: usize = 10;

/// WordprocessingML inline elements whose presence means a paragraph cannot be diffed purely
/// as plain `w:t` text without losing structure or turning reader markers into literal text.
const W_NON_TEXT_BOUNDARIES: [&str; 18] = [
    "tab",
    "br",
    "cr",
    "hyperlink",
    "fldChar",
    "fldSimple",
    "instrText",
    "drawing",
    "pict",
    "object",
    "footnoteReference",
    "endnoteReference",
    "pgNum",
    "sym",
    "checkBox",
    "noBreakHyphen",
    "softHyphen",
    "ptab",
];

/// Generates a deterministic redlined DOCX transforming `original_docx` into `revised_docx`
/// using OOXML tracked changes attributed to `track`.
///
/// The returned package satisfies:
/// - Accepting all revisions reproduces `revised_docx`'s body structure and text.
/// - Rejecting all revisions restores `original_docx`'s body structure and text.
/// - Identical body text emits zero revisions and returns `original_docx` unchanged.
///
/// # Errors
///
/// Returns [`EditError`] when either DOCX cannot be opened, when `track` is invalid, or when
/// applying the compiled tracked operations exceeds `limits` or fails validation.
pub fn redline(
    original_docx: &[u8],
    revised_docx: &[u8],
    track: &TrackChanges,
    limits: EditLimits,
) -> Result<Warned<Edited>, EditError> {
    let v1_pkg = Package::open(original_docx, &limits.package).map_err(package_error)?;
    let v2_pkg = Package::open(revised_docx, &limits.package).map_err(package_error)?;

    let v1_main_name = v1_pkg.main_document().map_err(package_error)?;
    let v2_main_name = v2_pkg.main_document().map_err(package_error)?;
    let v1_main_bytes = v1_pkg.part(&v1_main_name).unwrap_or_default().to_vec();
    let v2_main_bytes = v2_pkg.part(&v2_main_name).unwrap_or_default().to_vec();

    let docx_opts = DocxOptions::default();
    let v1_blocks = PreparedDocx::open(v1_pkg, &docx_opts)
        .map_err(docx_as_edit_error)?
        .text_blocks();
    let v2_blocks = PreparedDocx::open(v2_pkg, &docx_opts)
        .map_err(docx_as_edit_error)?
        .text_blocks();

    let v1_xml = MainXml::parse(&v1_main_bytes, &limits.package.xml)?;
    let v2_xml = MainXml::parse(&v2_main_bytes, &limits.package.xml)?;

    let v1_items = extract_top_items(&v1_blocks);
    let v2_items = extract_top_items(&v2_blocks);
    let docs = DiffDocs {
        v1: &v1_xml,
        v2: &v2_xml,
    };
    let ops = compile_document_ops(&v1_items, &v2_items, docs);
    if ops.is_empty() {
        return Ok(Warned::new(
            Edited {
                docx: original_docx.to_vec(),
                expected: None,
            },
            Warnings::new(),
        ));
    }
    let mut edit_opts = EditOptions::with_limits(limits);
    edit_opts.track_changes = Some(track.clone());
    apply(
        original_docx,
        &v1_blocks,
        &ops,
        Target::default(),
        &edit_opts,
    )
}

fn package_error(err: f_office_opc::Error) -> EditError {
    EditError {
        edit: None,
        fault: EditFault::Package(err),
    }
}

fn docx_as_edit_error(err: f_office_docx::Error) -> EditError {
    let fault = match err {
        f_office_docx::Error::Package(e) => EditFault::Package(e),
        f_office_docx::Error::Configuration(e) => EditFault::Configuration(e),
        other => EditFault::Patch(PatchFault::MainPart(other.to_string())),
    };
    EditError { edit: None, fault }
}

/// Parsed main document XML paired with its source bytes and a fast `span.start -> NodeId` index.
struct MainXml<'a> {
    bytes: &'a [u8],
    doc: XmlDoc,
    by_start: HashMap<usize, NodeId>,
    body_namespaces: Vec<(String, String)>,
}

#[derive(Clone, Copy)]
struct DiffDocs<'a> {
    v1: &'a MainXml<'a>,
    v2: &'a MainXml<'a>,
}

impl<'a> MainXml<'a> {
    fn parse(bytes: &'a [u8], limits: &f_office_xml::Limits) -> Result<Self, EditError> {
        let doc =
            XmlDoc::parse_with_aliases(bytes, limits, XML_ALIASES).map_err(|err| EditError {
                edit: None,
                fault: EditFault::Patch(PatchFault::PartNotXml(err)),
            })?;
        let root = doc.root().map_err(|err| EditError {
            edit: None,
            fault: EditFault::Patch(PatchFault::PartNotXml(err)),
        })?;
        let body = doc.child(root, W_NS, "body").unwrap_or(root);
        let body_namespaces = doc.namespaces_in_scope(body);
        let mut by_start = HashMap::new();
        index_element_spans(&doc, root, &mut by_start);
        Ok(Self {
            bytes,
            doc,
            by_start,
            body_namespaces,
        })
    }

    fn slice(&self, span: Option<&Range<usize>>) -> Option<&'a str> {
        let range = span?;
        self.bytes
            .get(range.clone())
            .and_then(|s| std::str::from_utf8(s).ok())
    }

    fn node_for(&self, span: Option<&Range<usize>>) -> Option<NodeId> {
        self.by_start.get(&span?.start).copied()
    }

    /// Slices the element at `span` from `self.bytes` verbatim, injecting only namespace
    /// declarations that `self`'s ancestors declare and `target_ns` lacks.
    fn copy_element_for(
        &self,
        span: Option<&Range<usize>>,
        target_ns: &[(String, String)],
    ) -> Option<String> {
        let raw = self.slice(span)?;
        let node = self.node_for(span)?;
        Some(attach_missing_namespaces(&self.doc, node, raw, target_ns))
    }

    /// Copies every non-`w:pPr` child element of the paragraph at `span` from `self.bytes`.
    fn copy_para_inner_for(
        &self,
        span: Option<&Range<usize>>,
        target_ns: &[(String, String)],
    ) -> Option<String> {
        let para = self.node_for(span)?;
        let mut out = String::new();
        for child in self.doc.child_elements(para) {
            if self.doc.is(child, W_NS, "pPr") {
                continue;
            }
            if let Ok(child_span) = self.doc.span(child)
                && let Some(raw) = self.slice(Some(&child_span))
            {
                out.push_str(&attach_missing_namespaces(&self.doc, child, raw, target_ns));
            }
        }
        (!out.is_empty()).then_some(out)
    }

    fn ppr_bytes(&self, span: Option<&Range<usize>>) -> Option<&'a str> {
        let para = self.node_for(span)?;
        let ppr = self.doc.child(para, W_NS, "pPr")?;
        let ppr_span = self.doc.span(ppr).ok()?;
        self.slice(Some(&ppr_span))
    }

    /// Namespace-aware check for whether the paragraph at `span` holds non-plain-text inline
    /// structure (tabs, breaks, fields, hyperlinks, drawings, math, notes, checkboxes, etc.).
    fn has_non_text_boundary(&self, span: Option<&Range<usize>>) -> bool {
        let Some(para) = self.node_for(span) else {
            return false;
        };
        subtree_has_non_text_boundary(&self.doc, para)
    }
}

fn index_element_spans(doc: &XmlDoc, root: NodeId, out: &mut HashMap<usize, NodeId>) {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if let Ok(span) = doc.span(node) {
            out.entry(span.start).or_insert(node);
        }
        stack.extend(doc.child_elements(node));
    }
}

fn subtree_has_non_text_boundary(doc: &XmlDoc, para: NodeId) -> bool {
    let mut stack: Vec<NodeId> = doc
        .child_elements(para)
        .filter(|&c| !doc.is(c, W_NS, "pPr"))
        .collect();
    while let Some(node) = stack.pop() {
        if is_non_text_boundary_node(doc, node) {
            return true;
        }
        stack.extend(doc.child_elements(node));
    }
    false
}

fn is_non_text_boundary_node(doc: &XmlDoc, node: NodeId) -> bool {
    if doc.is(node, M_NS, "oMath") || doc.is(node, M_NS, "oMathPara") {
        return true;
    }
    W_NON_TEXT_BOUNDARIES
        .iter()
        .any(|local| doc.is(node, W_NS, local))
}

fn attach_missing_namespaces(
    doc: &XmlDoc,
    node: NodeId,
    raw: &str,
    target_ns: &[(String, String)],
) -> String {
    let used = collect_used_prefixes(doc, node);
    if used.is_empty() {
        return raw.to_owned();
    }
    let scope = doc.namespaces_in_scope(node);
    let mut decls = String::new();
    for (prefix, uri) in scope {
        if prefix.is_empty()
            || !used.contains(prefix.as_str())
            || target_ns.iter().any(|(tp, tu)| tp == &prefix && tu == &uri)
            || has_xmlns_decl(raw, &prefix)
        {
            continue;
        }
        decls.push_str(" xmlns:");
        decls.push_str(&prefix);
        decls.push_str("=\"");
        decls.push_str(&uri);
        decls.push('"');
    }
    if decls.is_empty() {
        return raw.to_owned();
    }
    insert_start_tag_attrs(raw, &decls)
}

fn collect_used_prefixes(doc: &XmlDoc, root: NodeId) -> HashSet<String> {
    let mut used = HashSet::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if let Some(elem) = doc.element(node) {
            if let Some(pfx) = elem.name.prefix {
                used.insert(pfx.to_owned());
            }
            for attr in elem.attributes {
                if let Some(pfx) = attr.name.prefix
                    && pfx != "xml"
                {
                    used.insert(pfx.to_owned());
                }
            }
        }
        stack.extend(doc.child_elements(node));
    }
    used
}

fn has_xmlns_decl(raw: &str, prefix: &str) -> bool {
    let Some(end) = start_tag_close_offset(raw) else {
        return false;
    };
    let head = raw.get(..end).unwrap_or_default();
    let needle = format!("xmlns:{prefix}=");
    head.contains(&needle)
}

fn insert_start_tag_attrs(raw: &str, attrs: &str) -> String {
    let Some(close) = start_tag_close_offset(raw) else {
        return raw.to_owned();
    };
    let split = if raw.as_bytes().get(close.saturating_sub(1)) == Some(&b'/') {
        close - 1
    } else {
        close
    };
    let before = raw.get(..split).unwrap_or_default();
    let after = raw.get(split..).unwrap_or_default();
    format!("{before}{attrs}{after}")
}

fn start_tag_close_offset(raw: &str) -> Option<usize> {
    let mut quote = None;
    for (idx, &b) in raw.as_bytes().iter().enumerate() {
        match (quote, b) {
            (None, b'"' | b'\'') => quote = Some(b),
            (Some(q), _) if b == q => quote = None,
            (None, b'>') => return Some(idx),
            _ => {}
        }
    }
    None
}

/// One paragraph in a body or table cell.
#[derive(Clone, Debug)]
struct ParaItem {
    address: Address,
    text: String,
    source: Option<Range<usize>>,
}

/// One table row with its cell paragraphs and raw source span.
#[derive(Clone, Debug)]
struct RowItem {
    address: Address,
    cells: Vec<Vec<ParaItem>>,
    source: Option<Range<usize>>,
}

/// One top-level body element: a paragraph or a table.
#[derive(Clone, Debug)]
enum TopItem {
    Paragraph(ParaItem),
    Table {
        address: Address,
        rows: Vec<RowItem>,
        source: Option<Range<usize>>,
    },
}

impl TopItem {
    fn address(&self) -> &Address {
        match self {
            Self::Paragraph(p) => &p.address,
            Self::Table { address, .. } => address,
        }
    }

    fn source(&self) -> Option<&Range<usize>> {
        match self {
            Self::Paragraph(p) => p.source.as_ref(),
            Self::Table { source, .. } => source.as_ref(),
        }
    }

    fn key(&self) -> String {
        match self {
            Self::Paragraph(p) => format!("P:{}", p.text),
            Self::Table { rows, .. } => {
                let mut out = String::from("T:");
                for row in rows {
                    out.push('|');
                    for cell in &row.cells {
                        out.push(';');
                        for p in cell {
                            out.push_str(&p.text);
                            out.push('\n');
                        }
                    }
                }
                out
            }
        }
    }
}

/// Groups flat `TextBlock` output into top-level paragraphs and tables with nested rows/cells.
fn extract_top_items(blocks: &[TextBlock]) -> Vec<TopItem> {
    let mut items = Vec::new();
    let mut table_indices: HashMap<Address, usize> = HashMap::new();
    for block in blocks {
        if block.address.steps().len() == 1 {
            push_top_block(block, &mut items, &mut table_indices);
        } else {
            attach_cell_block(block, &mut items, &table_indices);
        }
    }
    items
}

fn push_top_block(
    block: &TextBlock,
    items: &mut Vec<TopItem>,
    table_indices: &mut HashMap<Address, usize>,
) {
    match &block.kind {
        TextBlockKind::Paragraph { text, .. } => {
            items.push(TopItem::Paragraph(ParaItem {
                address: block.address.clone(),
                text: text.clone(),
                source: block.source.clone(),
            }));
        }
        TextBlockKind::Table { rows, .. } => {
            let row_items = (0..*rows)
                .filter_map(|r| {
                    let row_num = NonZeroUsize::new(r + 1)?;
                    let row_addr = block.address.then(AddressStep::Row(row_num));
                    let source = block.row_sources.get(r).cloned().flatten();
                    Some(RowItem {
                        address: row_addr,
                        cells: Vec::new(),
                        source,
                    })
                })
                .collect();
            table_indices.insert(block.address.clone(), items.len());
            items.push(TopItem::Table {
                address: block.address.clone(),
                rows: row_items,
                source: block.source.clone(),
            });
        }
        _ => {}
    }
}

fn attach_cell_block(
    block: &TextBlock,
    items: &mut [TopItem],
    table_indices: &HashMap<Address, usize>,
) {
    let TextBlockKind::Paragraph { text, .. } = &block.kind else {
        return;
    };
    let steps = block.address.steps();
    let (Some(AddressStep::Table(t)), Some(AddressStep::Row(r)), Some(AddressStep::Cell(c))) =
        (steps.first(), steps.get(1), steps.get(2))
    else {
        return;
    };
    let table_addr = Address::top(AddressStep::Table(*t));
    let Some(&idx) = table_indices.get(&table_addr) else {
        return;
    };
    let Some(TopItem::Table { rows, .. }) = items.get_mut(idx) else {
        return;
    };
    let Some(row) = rows.get_mut(r.get().saturating_sub(1)) else {
        return;
    };
    let cell_idx = c.get().saturating_sub(1);
    if cell_idx >= row.cells.len() {
        row.cells.resize_with(cell_idx + 1, Vec::new);
    }
    if let Some(cell) = row.cells.get_mut(cell_idx) {
        cell.push(ParaItem {
            address: block.address.clone(),
            text: text.clone(),
            source: block.source.clone(),
        });
    }
}

/// Compiles all tracked-change operations transforming `v1` into `v2`.
fn compile_document_ops(v1: &[TopItem], v2: &[TopItem], docs: DiffDocs<'_>) -> Vec<Operation> {
    let k1: Vec<String> = v1.iter().map(TopItem::key).collect();
    let k2: Vec<String> = v2.iter().map(TopItem::key).collect();
    let anchors = align_sequences(&k1, &k2);
    let mut ops = Vec::new();
    let mut i = 0;
    let mut j = 0;
    for (ai, aj) in anchors
        .into_iter()
        .chain(std::iter::once((v1.len(), v2.len())))
    {
        if i < ai || j < aj {
            compile_top_gap(v1, v2, (i..ai, j..aj), docs, &mut ops);
        }
        i = ai.saturating_add(1);
        j = aj.saturating_add(1);
    }
    ops
}

fn compile_top_gap(
    v1: &[TopItem],
    v2: &[TopItem],
    (r1, r2): (Range<usize>, Range<usize>),
    docs: DiffDocs<'_>,
    ops: &mut Vec<Operation>,
) {
    let s1 = v1.get(r1.clone()).unwrap_or_default();
    let s2 = v2.get(r2.clone()).unwrap_or_default();
    let mut pairs = pair_similar_top_items(s1, s2);
    // If every top-level block of `v1` is being replaced by non-empty `v2`, anchor at least the
    // first compatible pair in place so removals never collide with an insertion anchor.
    if pairs.is_empty()
        && r1.start == 0
        && r1.end == v1.len()
        && !s1.is_empty()
        && !s2.is_empty()
        && let Some((i, j)) = first_compatible_pair(s1, s2)
    {
        pairs.push((i, j));
    }
    let mut p1 = 0;
    let mut p2 = 0;
    for (m1, m2) in pairs
        .into_iter()
        .chain(std::iter::once((s1.len(), s2.len())))
    {
        let del_range = (r1.start + p1)..(r1.start + m1);
        let ins_slice = s2.get(p2..m2).unwrap_or_default();
        emit_unmatched_top(v1, del_range, ins_slice, docs, ops);
        if let (Some(a), Some(b)) = (s1.get(m1), s2.get(m2)) {
            compile_matched_top(a, b, docs, ops);
        }
        p1 = m1.saturating_add(1);
        p2 = m2.saturating_add(1);
    }
}

fn first_compatible_pair(s1: &[TopItem], s2: &[TopItem]) -> Option<(usize, usize)> {
    for (i, a) in s1.iter().enumerate() {
        for (j, b) in s2.iter().enumerate() {
            let same_kind = matches!(
                (a, b),
                (TopItem::Paragraph(_), TopItem::Paragraph(_))
                    | (TopItem::Table { .. }, TopItem::Table { .. })
            );
            if same_kind {
                return Some((i, j));
            }
        }
    }
    None
}

fn emit_unmatched_top(
    v1: &[TopItem],
    del_range: Range<usize>,
    inserts: &[TopItem],
    docs: DiffDocs<'_>,
    ops: &mut Vec<Operation>,
) {
    for idx in del_range.clone() {
        if let Some(item) = v1.get(idx) {
            push_remove_top(item, docs.v1, ops);
        }
    }
    if inserts.is_empty() {
        return;
    }
    let xml: String = inserts
        .iter()
        .filter_map(|item| {
            docs.v2
                .copy_element_for(item.source(), &docs.v1.body_namespaces)
        })
        .collect();
    if xml.is_empty() {
        return;
    }
    if let Some(prev) = del_range.start.checked_sub(1).and_then(|k| v1.get(k)) {
        ops.push(add_xml_op(prev.address(), Position::After, xml));
    } else if let Some(next) = v1.get(del_range.end) {
        ops.push(add_xml_op(next.address(), Position::Before, xml));
    } else if let Some(first) = v1.first() {
        ops.push(add_xml_op(first.address(), Position::After, xml));
    }
}

fn push_remove_top(item: &TopItem, v1: &MainXml<'_>, ops: &mut Vec<Operation>) {
    if let Some(expect) = v1.slice(item.source()) {
        let mut op = Operation::new(Verb::Remove);
        op.at = Some(At::Address(item.address().clone()));
        op.expect = Some(expect.to_owned());
        ops.push(op);
    }
}

fn compile_matched_top(a: &TopItem, b: &TopItem, docs: DiffDocs<'_>, ops: &mut Vec<Operation>) {
    match (a, b) {
        (TopItem::Paragraph(p1), TopItem::Paragraph(p2)) => {
            compile_paragraph_diff(p1, p2, docs, ops);
        }
        (TopItem::Table { rows: r1, .. }, TopItem::Table { rows: r2, .. }) => {
            compile_table_diff(r1, r2, docs, ops);
        }
        _ => {}
    }
}

fn compile_table_diff(
    r1: &[RowItem],
    r2: &[RowItem],
    docs: DiffDocs<'_>,
    ops: &mut Vec<Operation>,
) {
    let common = r1.len().min(r2.len());
    for idx in 0..common {
        if let (Some(row1), Some(row2)) = (r1.get(idx), r2.get(idx)) {
            compile_row_cells_diff(row1, row2, docs, ops);
        }
    }
    for row in r1.get(common..).unwrap_or_default() {
        if let Some(expect) = docs.v1.slice(row.source.as_ref()) {
            let mut op = Operation::new(Verb::Remove);
            op.at = Some(At::Address(row.address.clone()));
            op.expect = Some(expect.to_owned());
            ops.push(op);
        }
    }
    let extra = r2.get(common..).unwrap_or_default();
    if !extra.is_empty()
        && let Some(anchor) = r1.last()
    {
        let xml: String = extra
            .iter()
            .filter_map(|row| {
                docs.v2
                    .copy_element_for(row.source.as_ref(), &docs.v1.body_namespaces)
            })
            .collect();
        if !xml.is_empty() {
            ops.push(add_xml_op(&anchor.address, Position::After, xml));
        }
    }
}

fn compile_row_cells_diff(
    row1: &RowItem,
    row2: &RowItem,
    docs: DiffDocs<'_>,
    ops: &mut Vec<Operation>,
) {
    let cols = row1.cells.len().min(row2.cells.len());
    for c in 0..cols {
        let Some((c1, c2)) = row1.cells.get(c).zip(row2.cells.get(c)) else {
            continue;
        };
        let common_p = c1.len().min(c2.len());
        for p in 0..common_p {
            if let (Some(p1), Some(p2)) = (c1.get(p), c2.get(p)) {
                compile_paragraph_diff(p1, p2, docs, ops);
            }
        }
        for p1 in c1.get(common_p..).unwrap_or_default() {
            if let Some(expect) = docs.v1.slice(p1.source.as_ref()) {
                let mut op = Operation::new(Verb::Remove);
                op.at = Some(At::Address(p1.address.clone()));
                op.expect = Some(expect.to_owned());
                ops.push(op);
            }
        }
        let extra = c2.get(common_p..).unwrap_or_default();
        if !extra.is_empty()
            && let Some(anchor) = c1.last()
        {
            let xml: String = extra
                .iter()
                .filter_map(|p| {
                    docs.v2
                        .copy_element_for(p.source.as_ref(), &docs.v1.body_namespaces)
                })
                .collect();
            if !xml.is_empty() {
                ops.push(add_xml_op(&anchor.address, Position::After, xml));
            }
        }
    }
}

/// Compiles minimal word-level tracked text edits within a single modified paragraph, or copies
/// the revised paragraph's XML directly when non-plain-text structure or paragraph styling would
/// be lost by a text-only diff.
fn compile_paragraph_diff(
    p1: &ParaItem,
    p2: &ParaItem,
    docs: DiffDocs<'_>,
    ops: &mut Vec<Operation>,
) {
    if p1.text == p2.text {
        return;
    }
    if p1.text.is_empty() {
        compile_empty_old_para(p1, p2, docs, ops);
        return;
    }
    let has_boundary = docs.v1.has_non_text_boundary(p1.source.as_ref())
        || docs.v2.has_non_text_boundary(p2.source.as_ref());
    if has_boundary {
        push_replace_para_xml(p1, p2, docs, ops);
        return;
    }
    if p2.text.is_empty() {
        let mut op = Operation::new(Verb::Remove);
        op.at = Some(At::Address(p1.address.clone()));
        op.text = Some(p1.text.clone());
        ops.push(op);
        return;
    }
    let hunks = word_diff_hunks(&p1.text, &p2.text);
    for hunk in make_hunks_unique(&p1.text, &hunks) {
        ops.push(hunk_to_op(&p1.address, &p1.text, &hunk));
    }
}

fn compile_empty_old_para(
    p1: &ParaItem,
    p2: &ParaItem,
    docs: DiffDocs<'_>,
    ops: &mut Vec<Operation>,
) {
    let same_ppr = docs.v1.ppr_bytes(p1.source.as_ref()) == docs.v2.ppr_bytes(p2.source.as_ref());
    if same_ppr
        && let Some(inner) = docs
            .v2
            .copy_para_inner_for(p2.source.as_ref(), &docs.v1.body_namespaces)
    {
        ops.push(add_xml_op(&p1.address, Position::Append, inner));
        return;
    }
    push_replace_para_xml(p1, p2, docs, ops);
}

fn push_replace_para_xml(
    p1: &ParaItem,
    p2: &ParaItem,
    docs: DiffDocs<'_>,
    ops: &mut Vec<Operation>,
) {
    if let (Some(expect), Some(value)) = (
        docs.v1.slice(p1.source.as_ref()),
        docs.v2
            .copy_element_for(p2.source.as_ref(), &docs.v1.body_namespaces),
    ) {
        let mut op = Operation::new(Verb::Replace);
        op.at = Some(At::Address(p1.address.clone()));
        op.expect = Some(expect.to_owned());
        op.payload = Some(Payload::Value(value));
        ops.push(op);
    }
}

/// One token in a paragraph with its byte span in the source string.
#[derive(Clone, Debug)]
struct Token<'a> {
    slice: &'a str,
    range: Range<usize>,
}

/// Splits `text` into alternating word, whitespace, and punctuation tokens preserving exact byte
/// spans so concatenating all tokens equals `text`.
fn tokenize(text: &str) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut kind: Option<u8> = None;
    for (idx, ch) in text.char_indices() {
        let next_kind = char_token_kind(ch);
        if let Some(prev) = kind
            && (prev != next_kind || next_kind == 2)
        {
            if let Some(slice) = text.get(start..idx) {
                out.push(Token {
                    slice,
                    range: start..idx,
                });
            }
            start = idx;
        }
        kind = Some(next_kind);
    }
    if start < text.len()
        && let Some(slice) = text.get(start..text.len())
    {
        out.push(Token {
            slice,
            range: start..text.len(),
        });
    }
    out
}

fn char_token_kind(ch: char) -> u8 {
    if ch.is_alphanumeric() || ch == '_' || ch == '\'' {
        0
    } else if ch.is_whitespace() {
        1
    } else {
        2
    }
}

/// A contiguous edit hunk inside a paragraph: byte range in `old` replaced by `new_text`.
#[derive(Clone, Debug)]
struct Hunk {
    old_range: Range<usize>,
    new_text: String,
}

fn word_diff_hunks(old: &str, new: &str) -> Vec<Hunk> {
    let t1 = tokenize(old);
    let t2 = tokenize(new);
    let s1: Vec<String> = t1.iter().map(|t| t.slice.to_owned()).collect();
    let s2: Vec<String> = t2.iter().map(|t| t.slice.to_owned()).collect();
    let matches = align_sequences(&s1, &s2);
    let mut hunks = Vec::new();
    let mut i = 0;
    let mut j = 0;
    for (mi, mj) in matches
        .into_iter()
        .chain(std::iter::once((t1.len(), t2.len())))
    {
        if i < mi || j < mj {
            let old_start = t1.get(i).map_or(old.len(), |tok| tok.range.start);
            let old_end = mi
                .checked_sub(1)
                .and_then(|k| t1.get(k))
                .map_or(old_start, |tok| tok.range.end);
            let mut new_text = String::new();
            for tok in t2.get(j..mj).unwrap_or_default() {
                new_text.push_str(tok.slice);
            }
            hunks.push(Hunk {
                old_range: old_start..old_end,
                new_text,
            });
        }
        i = mi.saturating_add(1);
        j = mj.saturating_add(1);
    }
    hunks
}

/// Expands every hunk's `old_range` using surrounding characters from `old` until each hunk's
/// anchor substring is non-empty and occurs exactly once in `old`, merging overlapping hunks
/// cleanly from the original disjoint `raw` hunks so `new_text` is always exact.
fn make_hunks_unique(old: &str, raw: &[Hunk]) -> Vec<Hunk> {
    let boundaries: Vec<usize> = old
        .char_indices()
        .map(|(i, _)| i)
        .chain(std::iter::once(old.len()))
        .collect();
    let mut groups: Vec<(Range<usize>, Range<usize>)> = raw
        .iter()
        .enumerate()
        .map(|(idx, hunk)| {
            (
                expand_range_unique(old, &boundaries, hunk.old_range.clone()),
                idx..(idx + 1),
            )
        })
        .collect();
    loop {
        let merged = merge_overlapping_groups(old, &boundaries, &groups);
        if merged.len() == groups.len() {
            break;
        }
        groups = merged;
    }
    groups
        .into_iter()
        .map(|(range, raw_indices)| Hunk {
            new_text: build_group_replacement(
                old,
                &range,
                raw.get(raw_indices).unwrap_or_default(),
            ),
            old_range: range,
        })
        .collect()
}

fn expand_range_unique(old: &str, boundaries: &[usize], mut range: Range<usize>) -> Range<usize> {
    loop {
        let needle = old.get(range.clone()).unwrap_or_default();
        if !needle.is_empty() && count_occurrences(old, needle) == 1 {
            return range;
        }
        let left = prev_boundary(boundaries, range.start);
        let right = next_boundary(boundaries, range.end);
        if left.is_none() && right.is_none() {
            return 0..old.len();
        }
        if let Some(l) = left {
            range.start = l;
        }
        if let Some(r) = right {
            range.end = r;
        }
    }
}

fn merge_overlapping_groups(
    old: &str,
    boundaries: &[usize],
    groups: &[(Range<usize>, Range<usize>)],
) -> Vec<(Range<usize>, Range<usize>)> {
    let mut out: Vec<(Range<usize>, Range<usize>)> = Vec::with_capacity(groups.len());
    for (range, raw_indices) in groups {
        if let Some((last_range, last_raw)) = out.last_mut()
            && range.start <= last_range.end
        {
            let combined = last_range.start..last_range.end.max(range.end);
            *last_range = expand_range_unique(old, boundaries, combined);
            last_raw.end = raw_indices.end;
            continue;
        }
        out.push((range.clone(), raw_indices.clone()));
    }
    out
}

fn build_group_replacement(old: &str, range: &Range<usize>, raw_hunks: &[Hunk]) -> String {
    let mut out = String::new();
    let mut cursor = range.start;
    for h in raw_hunks {
        if cursor < h.old_range.start {
            out.push_str(old.get(cursor..h.old_range.start).unwrap_or_default());
        }
        out.push_str(&h.new_text);
        cursor = h.old_range.end;
    }
    if cursor < range.end {
        out.push_str(old.get(cursor..range.end).unwrap_or_default());
    }
    out
}

fn hunk_to_op(address: &Address, old: &str, hunk: &Hunk) -> Operation {
    let raw_needle = old.get(hunk.old_range.clone()).unwrap_or_default();
    let (needle, replacement) = trim_common_edges(old, raw_needle, &hunk.new_text);
    if replacement.is_empty() {
        let mut op = Operation::new(Verb::Remove);
        op.at = Some(At::Address(address.clone()));
        op.text = Some(needle.to_owned());
        return op;
    }
    if let Some(added) = replacement.strip_prefix(needle)
        && !added.is_empty()
    {
        let mut op = Operation::new(Verb::Add);
        op.at = Some(At::Address(address.clone()));
        op.text = Some(needle.to_owned());
        op.pos = Some(Position::After);
        op.payload = Some(Payload::Value(added.to_owned()));
        return op;
    }
    if let Some(added) = replacement.strip_suffix(needle)
        && !added.is_empty()
    {
        let mut op = Operation::new(Verb::Add);
        op.at = Some(At::Address(address.clone()));
        op.text = Some(needle.to_owned());
        op.pos = Some(Position::Before);
        op.payload = Some(Payload::Value(added.to_owned()));
        return op;
    }
    replace_text_op(address, needle, replacement)
}

/// Trims identical leading/trailing characters from `(needle, replacement)` whenever the
/// resulting `needle` remains non-empty and unique in `old`, avoiding redundant deletions and
/// re-insertions of unchanged boundary spaces.
fn trim_common_edges<'a>(old: &str, needle: &'a str, replacement: &'a str) -> (&'a str, &'a str) {
    let prefix = common_prefix_len(needle, replacement);
    let suffix = common_suffix_len(
        needle.get(prefix..).unwrap_or_default(),
        replacement.get(prefix..).unwrap_or_default(),
    );
    let trimmed_needle = needle
        .get(prefix..needle.len().saturating_sub(suffix))
        .unwrap_or(needle);
    let trimmed_repl = replacement
        .get(prefix..replacement.len().saturating_sub(suffix))
        .unwrap_or(replacement);
    if !trimmed_needle.is_empty() && count_occurrences(old, trimmed_needle) == 1 {
        (trimmed_needle, trimmed_repl)
    } else {
        (needle, replacement)
    }
}

fn common_prefix_len(a: &str, b: &str) -> usize {
    a.chars()
        .zip(b.chars())
        .take_while(|(ca, cb)| ca == cb)
        .map(|(c, _)| c.len_utf8())
        .sum()
}

fn common_suffix_len(a: &str, b: &str) -> usize {
    a.chars()
        .rev()
        .zip(b.chars().rev())
        .take_while(|(ca, cb)| ca == cb)
        .map(|(c, _)| c.len_utf8())
        .sum()
}

fn replace_text_op(address: &Address, needle: &str, replacement: &str) -> Operation {
    let mut op = Operation::new(Verb::Replace);
    op.at = Some(At::Address(address.clone()));
    op.text = Some(needle.to_owned());
    op.payload = Some(Payload::Value(replacement.to_owned()));
    op
}

fn add_xml_op(address: &Address, pos: Position, xml: String) -> Operation {
    let mut op = Operation::new(Verb::Add);
    op.at = Some(At::Address(address.clone()));
    op.pos = Some(pos);
    op.payload = Some(Payload::Value(xml));
    op
}

fn count_occurrences(haystack: &str, needle: &str) -> usize {
    if needle.is_empty() {
        return 0;
    }
    let mut count = 0;
    let mut offset = 0;
    while let Some(pos) = haystack.get(offset..).and_then(|s| s.find(needle)) {
        count += 1;
        offset += pos + 1;
    }
    count
}

fn prev_boundary(boundaries: &[usize], pos: usize) -> Option<usize> {
    let idx = boundaries.binary_search(&pos).ok()?;
    idx.checked_sub(1).and_then(|k| boundaries.get(k).copied())
}

fn next_boundary(boundaries: &[usize], pos: usize) -> Option<usize> {
    let idx = boundaries.binary_search(&pos).ok()?;
    boundaries.get(idx + 1).copied()
}

/// Aligns two string sequences using Patience unique anchors + bounded LCS within each gap.
fn align_sequences(a: &[String], b: &[String]) -> Vec<(usize, usize)> {
    let mut result = Vec::new();
    align_slice(a, b, 0, 0, &mut result);
    result
}

fn align_slice(
    a: &[String],
    b: &[String],
    off_a: usize,
    off_b: usize,
    out: &mut Vec<(usize, usize)>,
) {
    if a.is_empty() || b.is_empty() {
        return;
    }
    let anchors = patience_anchors(a, b);
    if anchors.is_empty() {
        for (i, j) in lcs_pairs(a, b) {
            out.push((off_a + i, off_b + j));
        }
        return;
    }
    let mut ai = 0;
    let mut bi = 0;
    for (pa, pb) in anchors {
        if ai < pa && bi < pb {
            let sub_a = a.get(ai..pa).unwrap_or_default();
            let sub_b = b.get(bi..pb).unwrap_or_default();
            align_slice(sub_a, sub_b, off_a + ai, off_b + bi, out);
        }
        out.push((off_a + pa, off_b + pb));
        ai = pa + 1;
        bi = pb + 1;
    }
    if ai < a.len() && bi < b.len() {
        let sub_a = a.get(ai..).unwrap_or_default();
        let sub_b = b.get(bi..).unwrap_or_default();
        align_slice(sub_a, sub_b, off_a + ai, off_b + bi, out);
    }
}

/// Finds the longest increasing sequence of elements appearing exactly once in both `a` and `b`.
fn patience_anchors(a: &[String], b: &[String]) -> Vec<(usize, usize)> {
    let mut pos_a: HashMap<&str, Option<usize>> = HashMap::new();
    for (i, s) in a.iter().enumerate() {
        pos_a
            .entry(s.as_str())
            .and_modify(|slot| *slot = None)
            .or_insert(Some(i));
    }
    let mut pos_b: HashMap<&str, Option<usize>> = HashMap::new();
    for (j, s) in b.iter().enumerate() {
        pos_b
            .entry(s.as_str())
            .and_modify(|slot| *slot = None)
            .or_insert(Some(j));
    }
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for (i, s) in a.iter().enumerate() {
        if pos_a.get(s.as_str()) == Some(&Some(i))
            && let Some(Some(j)) = pos_b.get(s.as_str())
        {
            pairs.push((i, *j));
        }
    }
    longest_increasing_by_second(&pairs)
}

fn longest_increasing_by_second(pairs: &[(usize, usize)]) -> Vec<(usize, usize)> {
    if pairs.is_empty() {
        return Vec::new();
    }
    let mut tails: Vec<usize> = Vec::new();
    let mut prev: Vec<Option<usize>> = vec![None; pairs.len()];
    for (idx, &(_, b_val)) in pairs.iter().enumerate() {
        let pos = tails.partition_point(|&ti| pairs.get(ti).is_some_and(|p| p.1 < b_val));
        if pos > 0
            && let Some(slot) = prev.get_mut(idx)
        {
            *slot = tails.get(pos - 1).copied();
        }
        if let Some(slot) = tails.get_mut(pos) {
            *slot = idx;
        } else {
            tails.push(idx);
        }
    }
    let mut seq = Vec::new();
    let mut cur = tails.last().copied();
    while let Some(idx) = cur {
        if let Some(&pair) = pairs.get(idx) {
            seq.push(pair);
        }
        cur = prev.get(idx).copied().flatten();
    }
    seq.reverse();
    seq
}

/// Bounded exact LCS on `a` and `b`, falling back to greedy prefix/suffix matching when large.
fn lcs_pairs(a: &[String], b: &[String]) -> Vec<(usize, usize)> {
    if a.len().saturating_mul(b.len()) > MAX_DP_CELLS {
        return greedy_pairs(a, b);
    }
    let rows = a.len() + 1;
    let cols = b.len() + 1;
    let mut dp = vec![0usize; rows * cols];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            let val = if a.get(i) == b.get(j) {
                dp.get((i + 1) * cols + (j + 1)).copied().unwrap_or(0) + 1
            } else {
                let down = dp.get((i + 1) * cols + j).copied().unwrap_or(0);
                let right = dp.get(i * cols + (j + 1)).copied().unwrap_or(0);
                down.max(right)
            };
            if let Some(slot) = dp.get_mut(i * cols + j) {
                *slot = val;
            }
        }
    }
    backtrack_lcs(a, b, &dp, cols)
}

fn backtrack_lcs(a: &[String], b: &[String], dp: &[usize], cols: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a.get(i) == b.get(j) {
            out.push((i, j));
            i += 1;
            j += 1;
        } else {
            let down = dp.get((i + 1) * cols + j).copied().unwrap_or(0);
            let right = dp.get(i * cols + (j + 1)).copied().unwrap_or(0);
            if down >= right {
                i += 1;
            } else {
                j += 1;
            }
        }
    }
    out
}

fn greedy_pairs(a: &[String], b: &[String]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut j = 0;
    for (i, sa) in a.iter().enumerate() {
        if let Some(rel) = b.get(j..).and_then(|s| s.iter().position(|sb| sb == sa)) {
            out.push((i, j + rel));
            j += rel + 1;
        }
    }
    out
}

/// Pairs similar top-level items (paragraphs above Jaccard threshold, or tables in order) within
/// an unmatched gap so modified paragraphs/tables produce crisp in-place tracked edits.
fn pair_similar_top_items(s1: &[TopItem], s2: &[TopItem]) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    let mut j_min = 0;
    for (i, a) in s1.iter().enumerate() {
        let best = (j_min..s2.len())
            .filter_map(|j| Some((j, top_similarity(a, s2.get(j)?)?)))
            .max_by_key(|&(_, score)| score);
        if let Some((j, _)) = best {
            pairs.push((i, j));
            j_min = j + 1;
        }
    }
    pairs
}

fn top_similarity(a: &TopItem, b: &TopItem) -> Option<usize> {
    match (a, b) {
        (TopItem::Table { .. }, TopItem::Table { .. }) => Some(1_000),
        (TopItem::Paragraph(p1), TopItem::Paragraph(p2)) => {
            if p1.text.is_empty() && p2.text.is_empty() {
                return Some(1_000);
            }
            if p1.text.is_empty() || p2.text.is_empty() {
                return Some(500);
            }
            let w1: HashSet<&str> = p1.text.split_whitespace().collect();
            let w2: HashSet<&str> = p2.text.split_whitespace().collect();
            let inter = w1.intersection(&w2).count();
            let union = w1.union(&w2).count();
            if union == 0 {
                return None;
            }
            if inter * MIN_SIMILARITY_DEN >= union * MIN_SIMILARITY_NUM {
                Some(inter * 1_000 / union)
            } else {
                None
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
