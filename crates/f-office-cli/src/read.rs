//! `foffice read`: the paragraphs and tables of the body with their addresses, pages, styles
//! and text, or the XML of one element of a part.

use f_office::edit::{self, EditLimits};
use f_office::{Address, TextBlock, TextBlockKind};
use serde_json::json;

use crate::Environment;
use crate::args::{Cli, ReadArgs, ReadAt};
use crate::document;
use crate::failure::{ErrorKind, Failure};
use crate::output::{Format, Out, escaped, pages_text, shell_word};

/// Runs `foffice read`.
///
/// # Errors
///
/// When the document does not open, or `--at` names a block that the body does not have, or
/// with `--part` an element that the part does not have.
pub(crate) fn run(
    cli: &Cli,
    args: &ReadArgs,
    environment: &Environment,
    out: &mut Out<'_>,
) -> Result<(), Failure> {
    let at = args.at()?;
    if let Some(ReadAt::Element { part, path }) = &at {
        return element(args, (part, path), out);
    }
    let opened = document::open(&args.file, cli, environment, out)?;
    let all = opened.document.text_blocks();
    let blocks: Vec<&TextBlock> = match &at {
        Some(ReadAt::Block(at)) => {
            let within: Vec<_> = all
                .iter()
                .filter(|block| holds(at, &block.address))
                .collect();
            if within.is_empty() {
                return Err(not_found(at, all, &args.file));
            }
            within
        }
        _ => all.iter().collect(),
    };
    match out.format {
        Format::Json => out.json(&json_of(&blocks, opened.document.page_count())),
        Format::Quiet => {
            for block in &blocks {
                out.data(&block.address);
            }
        }
        Format::Agent => {
            out.data("address\tkind\tpages\tstyle\ttext");
            for block in &blocks {
                let row = Row::of(block);
                out.data(format_args!(
                    "{}\t{}\t{}\t{}\t{}",
                    row.address, row.kind, row.pages, row.style, row.text
                ));
            }
        }
        Format::Human => human(&blocks, out),
    }
    hint(&blocks, args, out);
    Ok(())
}

/// Writes the XML of the element at `path` of `part`: the bytes of its span, which a raw edit
/// can take as its `expect`.
fn element(
    args: &ReadArgs,
    (part, path): (&str, &edit::Path),
    out: &mut Out<'_>,
) -> Result<(), Failure> {
    let bytes = document::read(&args.file)?;
    let xml = edit::element_xml(&bytes, part, path, &EditLimits::default())
        .map_err(|error| crate::edit::failure_of_edit(&args.file, &error))?;
    match out.format {
        Format::Json => out.json(&json!({"part": part, "at": path.to_string(), "xml": xml})),
        Format::Agent => {
            out.data("part\tat\txml");
            out.data(format_args!(
                "{}\t{}\t{}",
                escaped(part),
                escaped(&path.to_string()),
                escaped(&xml)
            ));
        }
        Format::Human | Format::Quiet => out.data(&xml),
    }
    out.next(format_args!(
        "foffice edit {} EDITS.json --out OUT.docx  # with {{\"op\": \"xml\", \"part\": \"{part}\", \"at\": \"{path}\", \"expect\": ..., \"xml\": ...}}",
        shell_word(&args.file)
    ));
    Ok(())
}

/// Whether the block at `address` is the block at `at` or lies in it.
fn holds(at: &Address, address: &Address) -> bool {
    address.steps().starts_with(at.steps())
}

/// The failure of an address that names no block, with the blocks that the body has.
fn not_found(at: &Address, all: &[TextBlock], file: &std::path::Path) -> Failure {
    let top = |kind: fn(&TextBlockKind) -> bool| {
        all.iter()
            .filter(|block| block.address.steps().len() == 1 && kind(&block.kind))
            .count()
    };
    let paragraphs = top(|kind| matches!(kind, TextBlockKind::Paragraph { .. }));
    let tables = top(|kind| matches!(kind, TextBlockKind::Table { .. }));
    Failure::new(
        ErrorKind::AddressNotFound,
        format!(
            "the body has no block at {at}: it has {paragraphs} paragraphs (p1 to p{paragraphs}) \
             and {tables} tables at its top; `foffice read {}` lists every address",
            shell_word(file)
        ),
    )
}

/// The fields of a block as text output writes them, each on one line.
struct Row<'b> {
    address: String,
    kind: &'static str,
    pages: String,
    style: std::borrow::Cow<'b, str>,
    text: std::borrow::Cow<'b, str>,
}

impl<'b> Row<'b> {
    fn of(block: &'b TextBlock) -> Self {
        let (kind, style, text) = match &block.kind {
            TextBlockKind::Paragraph { style, text } => (
                "paragraph",
                escaped(style.as_deref().unwrap_or("")),
                escaped(text),
            ),
            TextBlockKind::Table { rows } => (
                "table",
                escaped(""),
                std::borrow::Cow::Owned(format!("{rows} rows")),
            ),
            _ => ("block", escaped(""), escaped("")),
        };
        Self {
            address: block.address.to_string(),
            kind,
            pages: pages_text(block.page_indices.as_ref()),
            style,
            text,
        }
    }
}

/// Writes the blocks as readable lines: the address, the pages and the style in columns as
/// wide as their widest value, then the text.
fn human(blocks: &[&TextBlock], out: &mut Out<'_>) {
    let rows: Vec<Row<'_>> = blocks.iter().map(|block| Row::of(block)).collect();
    let width = |field: fn(&Row<'_>) -> usize| rows.iter().map(field).max().unwrap_or(0);
    let address = width(|row| row.address.chars().count());
    let pages = width(|row| row.pages.chars().count()).max("page".len());
    let style = width(|row| row.style.chars().count());
    for row in &rows {
        let page = if row.pages.is_empty() {
            "-"
        } else {
            &row.pages
        };
        let text = if row.kind == "table" {
            format!("[table, {}]", row.text)
        } else {
            row.text.to_string()
        };
        out.data(format_args!(
            "{:address$}  {:>pages$}  {:style$}  {text}",
            row.address, page, row.style
        ));
    }
}

/// The blocks as one JSON value, with pages from 1.
fn json_of(blocks: &[&TextBlock], page_count: usize) -> serde_json::Value {
    let listed: Vec<_> = blocks
        .iter()
        .map(|block| {
            let pages = block.page_indices.as_ref().map(|span| {
                json!({"first": span.start().saturating_add(1), "last": span.end().saturating_add(1)})
            });
            match &block.kind {
                TextBlockKind::Paragraph { style, text } => json!({
                    "address": block.address.to_string(),
                    "kind": "paragraph",
                    "pages": pages,
                    "style": style,
                    "text": text,
                }),
                TextBlockKind::Table { rows } => json!({
                    "address": block.address.to_string(),
                    "kind": "table",
                    "pages": pages,
                    "rows": rows,
                }),
                _ => json!({"address": block.address.to_string(), "pages": pages}),
            }
        })
        .collect();
    json!({"page_count": page_count, "blocks": listed})
}

/// Writes the next command: the page images of the pages of the blocks.
fn hint(blocks: &[&TextBlock], args: &ReadArgs, out: &mut Out<'_>) {
    let mut spans = blocks
        .iter()
        .filter_map(|block| block.page_indices.as_ref());
    let Some(first) = spans.next() else {
        return;
    };
    let (start, end) = spans.fold((*first.start(), *first.end()), |(start, end), span| {
        (start.min(*span.start()), end.max(*span.end()))
    });
    out.next(format_args!(
        "foffice convert {} --to png --pages {}",
        shell_word(&args.file),
        pages_text(Some(&(start..=end)))
    ));
}
