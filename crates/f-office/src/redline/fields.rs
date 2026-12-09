//! The hyperlinks of a redline that a change touches, written as HYPERLINK fields.
//!
//! A comparison of two documents writes each hyperlink that a change touches as a HYPERLINK
//! field: a hyperlink with a change inside its text, or one that a change inserts or deletes
//! whole. The field's result holds the hyperlink's content with its change marks, so that each
//! mark stands at the level of the paragraph; a hyperlink inserted or deleted whole is one mark
//! around the whole field. A hyperlink that no change touches stays as it is.
//!
//! The field's instruction is `HYPERLINK`, then the target in quotes when the hyperlink has
//! one, `\l` and the bookmark in quotes when it has one, `\t` and the target frame in quotes
//! when it has one, `\o` and the tooltip in quotes when it has one, and `\h` when its
//! `w:history` is off or absent.
//! The runs of the field's characters and instruction carry no properties.

use std::ops::Range;

use f_office_opc::{Package, PartChange, write_package};
use f_office_xml::{Document as XmlDoc, NodeId, escaped};

use super::import::RELATIONSHIP_ATTRIBUTES;
use super::markup::{Names, inner, slice, start_tag};
use super::{W_NS, XML_ALIASES, package_error};
use crate::Warned;
use crate::edit::{EditError, EditFault, EditLimits, Edited, PatchFault};

/// The redline `edited` with each hyperlink of its main part that a change touches written as
/// a HYPERLINK field. Its expected text blocks are none when a hyperlink changed, as for any
/// change of the main part's XML whose effect on the blocks F-Office does not know.
///
/// # Errors
///
/// Returns [`EditError`] when the redline's package or main part does not read, or when the
/// package cannot be written with the new main part.
pub(super) fn with_touched_hyperlinks_as_fields(
    edited: Warned<Edited>,
    limits: &EditLimits,
) -> Result<Warned<Edited>, EditError> {
    let docx = &edited.value.docx;
    let package = Package::open(docx, &limits.package).map_err(package_error)?;
    let main = package.main_document().map_err(package_error)?;
    let Some(xml) = package
        .part(&main)
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
    else {
        return Ok(edited);
    };
    let doc = XmlDoc::parse_with_aliases(xml.as_bytes(), &limits.package.xml, XML_ALIASES)
        .map_err(|err| EditError {
            edit: None,
            fault: EditFault::Patch(PatchFault::PartNotXml(err)),
        })?;
    let relationships = &package
        .relationships(&main)
        .map_err(package_error)?
        .relationships;
    let target = |id: &str| {
        relationships
            .iter()
            .find(|relationship| relationship.id == id && relationship.external)
            .map(|relationship| relationship.target.clone())
    };
    let Some(rewritten) = touched_hyperlinks_as_fields(&doc, xml, &target) else {
        return Ok(edited);
    };
    let change = PartChange::Replace {
        name: &main,
        data: rewritten.as_bytes(),
    };
    let docx = write_package(docx, &[change], &limits.package).map_err(|err| EditError {
        edit: None,
        fault: EditFault::Write(err),
    })?;
    Ok(Warned::new(
        Edited {
            docx,
            expected: None,
        },
        edited.warnings,
    ))
}

#[cfg(test)]
mod tests;

/// Elements that may stand between the marks of a hyperlink's content without making it
/// content that no mark covers: range markers and proofing marks.
const MARKERS: [&str; 8] = [
    "bookmarkStart",
    "bookmarkEnd",
    "commentRangeStart",
    "commentRangeEnd",
    "permStart",
    "permEnd",
    "proofErr",
    "lastRenderedPageBreak",
];

/// A change mark that holds content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mark {
    Inserted,
    Deleted,
}

impl Mark {
    fn of(doc: &XmlDoc, node: NodeId) -> Option<Self> {
        if doc.is(node, W_NS, "ins") {
            Some(Self::Inserted)
        } else if doc.is(node, W_NS, "del") {
            Some(Self::Deleted)
        } else {
            None
        }
    }
}

/// How a change touches a hyperlink.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Touch {
    /// A mark around the hyperlink holds it whole: the field goes inside that mark.
    Within(Mark),
    /// Each piece of the hyperlink's content is inside a mark of one kind: one mark of that
    /// kind, with the attributes of the first, goes around the whole field.
    Whole(Mark),
    /// Marks inside the hyperlink's content, and content outside them: the field's characters
    /// stand outside every mark.
    Inside,
}

/// One rewrite of the part: the span of a hyperlink and the field that replaces it.
struct Rewrite {
    span: Range<usize>,
    field: String,
}

/// Returns `xml`, the main part of a redline, with each hyperlink that a change touches
/// written as a HYPERLINK field, or `None` when no change touches a hyperlink. `target` gives
/// the target of a relationship of the part by its ID.
fn touched_hyperlinks_as_fields(
    doc: &XmlDoc,
    xml: &str,
    target: &dyn Fn(&str) -> Option<String>,
) -> Option<String> {
    let root = doc.root().ok()?;
    let mut rewrites = Vec::new();
    visit(doc, xml, root, None, target, &mut rewrites);
    if rewrites.is_empty() {
        return None;
    }
    let mut out = String::with_capacity(xml.len());
    let mut at = 0;
    for rewrite in rewrites {
        out.push_str(xml.get(at..rewrite.span.start)?);
        out.push_str(&rewrite.field);
        at = rewrite.span.end;
    }
    out.push_str(xml.get(at..)?);
    Some(out)
}

fn visit(
    doc: &XmlDoc,
    xml: &str,
    node: NodeId,
    outer: Option<Mark>,
    target: &dyn Fn(&str) -> Option<String>,
    rewrites: &mut Vec<Rewrite>,
) {
    for child in doc.child_elements(node) {
        if doc.is(child, W_NS, "hyperlink") {
            if let Some(rewrite) = field_of(doc, xml, child, outer, target) {
                rewrites.push(rewrite);
            }
            continue;
        }
        visit(
            doc,
            xml,
            child,
            Mark::of(doc, child).or(outer),
            target,
            rewrites,
        );
    }
}

/// How a change touches the hyperlink `link` inside the mark `outer`, if one does.
fn touch(doc: &XmlDoc, link: NodeId, outer: Option<Mark>) -> Option<Touch> {
    if let Some(mark) = outer {
        return Some(Touch::Within(mark));
    }
    let mut kinds = doc.child_elements(link).filter_map(|child| {
        Mark::of(doc, child).map(Some).or_else(|| {
            let marker = MARKERS.iter().any(|name| doc.is(child, W_NS, name));
            (!marker).then_some(None)
        })
    });
    let first = kinds.next()?;
    if let Some(mark) = first
        && kinds.all(|kind| kind == Some(mark))
    {
        return Some(Touch::Whole(mark));
    }
    has_mark(doc, link).then_some(Touch::Inside)
}

fn has_mark(doc: &XmlDoc, node: NodeId) -> bool {
    doc.child_elements(node)
        .any(|child| Mark::of(doc, child).is_some() || has_mark(doc, child))
}

fn field_of(
    doc: &XmlDoc,
    xml: &str,
    link: NodeId,
    outer: Option<Mark>,
    target: &dyn Fn(&str) -> Option<String>,
) -> Option<Rewrite> {
    let touch = touch(doc, link, outer)?;
    let instruction = instruction(doc, link, target)?;
    let span = doc.span(link).ok()?;
    let names = Names::of(doc, link);
    let content = match touch {
        Touch::Whole(_) => doc
            .child_elements(link)
            .map(|child| {
                if Mark::of(doc, child).is_some() {
                    inner(doc, xml, child)
                } else {
                    slice(doc, xml, child)
                }
            })
            .collect::<Option<String>>()?,
        Touch::Within(_) | Touch::Inside => inner(doc, xml, link)?,
    };
    let deleted = matches!(
        touch,
        Touch::Within(Mark::Deleted) | Touch::Whole(Mark::Deleted)
    );
    let field = names.field(&instruction, deleted, &content);
    let field = match touch {
        Touch::Whole(mark) => {
            let first = doc
                .child_elements(link)
                .find(|child| Mark::of(doc, *child) == Some(mark))?;
            let open = start_tag(doc, xml, first)?;
            format!("{open}{field}</{}{}>", names.prefix, local(mark))
        }
        Touch::Within(_) | Touch::Inside => field,
    };
    Some(Rewrite { span, field })
}

const fn local(mark: Mark) -> &'static str {
    match mark {
        Mark::Inserted => "ins",
        Mark::Deleted => "del",
    }
}

/// The instruction of the field of `link`; none for a hyperlink that names neither a target
/// nor a bookmark.
fn instruction(
    doc: &XmlDoc,
    link: NodeId,
    target: &dyn Fn(&str) -> Option<String>,
) -> Option<String> {
    let address = RELATIONSHIP_ATTRIBUTES
        .iter()
        .find_map(|namespace| doc.attribute(link, Some(namespace), "id"))
        .and_then(target);
    let bookmark = doc.attribute(link, Some(W_NS), "anchor");
    if address.is_none() && bookmark.is_none() {
        return None;
    }
    let mut out = String::from("HYPERLINK");
    if let Some(address) = &address {
        push_argument(&mut out, None, address);
    }
    if let Some(bookmark) = bookmark {
        push_argument(&mut out, Some("\\l"), bookmark);
    }
    for (switch, attribute) in [("\\t", "tgtFrame"), ("\\o", "tooltip")] {
        if let Some(value) = doc.attribute(link, Some(W_NS), attribute) {
            push_argument(&mut out, Some(switch), value);
        }
    }
    let history = doc
        .attribute(link, Some(W_NS), "history")
        .is_some_and(|value| f_office_docx::on_off::read(value) == Some(true));
    if !history {
        out.push_str(" \\h");
    }
    Some(out)
}

/// Appends ` SWITCH "VALUE"` to a field instruction, with each quote and backslash of the
/// value escaped by a backslash.
fn push_argument(out: &mut String, switch: Option<&str>, value: &str) {
    if let Some(switch) = switch {
        out.push(' ');
        out.push_str(switch);
    }
    out.push_str(" \"");
    for ch in value.chars() {
        if matches!(ch, '"' | '\\') {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('"');
}

impl Names {
    fn character(&self, kind: &str) -> String {
        let Self {
            prefix,
            attribute,
            declaration,
        } = self;
        format!(
            "<{prefix}r><{prefix}fldChar{declaration} {attribute}fldCharType=\"{kind}\"/></{prefix}r>"
        )
    }

    fn field(&self, instruction: &str, deleted: bool, content: &str) -> String {
        let prefix = &self.prefix;
        let element = if deleted { "delInstrText" } else { "instrText" };
        format!(
            "{}<{prefix}r><{prefix}{element}>{}</{prefix}{element}></{prefix}r>{}{content}{}",
            self.character("begin"),
            escaped(instruction),
            self.character("separate"),
            self.character("end"),
        )
    }
}
