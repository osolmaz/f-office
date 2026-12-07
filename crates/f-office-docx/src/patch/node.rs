//! The splices of a change of one node of a part: an element added next to or inside an
//! element, an element replaced or removed, an attribute added, replaced or removed, and the
//! text of an element replaced or removed.

use std::ops::Range;

use f_office_xml::{Document, Equality, Limits as XmlLimits, NodeId, NodeKind};

use super::build::{end_tag_start, escaped, start_tag_end, wrap_empty};
use super::path::{QualifiedName, Selected};
use super::text::check_characters;
use super::tree::Tree;
use super::{NodeShape, PatchFault, Position, ShapeFault, Side, Splice};

/// The splices of the change `change`, of the operation `edit`, of the node `selected` of
/// `tree`.
pub(super) fn splices(
    tree: &Tree<'_>,
    edit: usize,
    selected: &Selected,
    change: &NodeShape<'_>,
    limits: &XmlLimits,
) -> Result<Vec<Splice>, PatchFault> {
    match selected {
        Selected::Element { node, parent } => element(tree, edit, (*node, *parent), change, limits),
        Selected::Attribute {
            node,
            name,
            namespace,
        } => attribute(tree, edit, *node, (name, namespace.as_deref()), change),
        Selected::Text { node } => text(tree, edit, *node, change),
    }
}

/// The splices of a change of the element `node`, whose parent element is `parent`, none for
/// the root element: the root element takes only an addition inside it, so that the part keeps
/// one root element.
fn element(
    tree: &Tree<'_>,
    edit: usize,
    (node, parent): (NodeId, Option<NodeId>),
    change: &NodeShape<'_>,
    limits: &XmlLimits,
) -> Result<Vec<Splice>, PatchFault> {
    let doc = tree.doc;
    let span = tree.checked_span(node)?;
    let parent = || parent.ok_or(PatchFault::RootElement);
    match change {
        NodeShape::Add { pos, value } => {
            let pos = pos.ok_or(PatchFault::Shape(ShapeFault::NoPos))?;
            let scope = match pos {
                Position::Before | Position::After => parent()?,
                Position::Prepend | Position::Append => node,
            };
            parses_at(doc, scope, value, limits)?;
            let splice = match pos {
                Position::Before => sided(edit, span.start, value, Side::Before),
                Position::After => sided(edit, span.end, value, Side::After),
                Position::Prepend | Position::Append => {
                    match wrap_empty(tree.bytes, &span, value) {
                        Some(wrapped) => Splice::new(edit, span, wrapped),
                        // A prepend stays after the start tag and an append before the end tag, so
                        // that they come first and last among the additions at their place: new
                        // properties stay before the marks of a comment.
                        None if pos == Position::Prepend => sided(
                            edit,
                            start_tag_end(tree.bytes, span.start),
                            value,
                            Side::After,
                        ),
                        None => sided(edit, end_tag_start(tree.bytes, &span), value, Side::Before),
                    }
                }
            };
            Ok(vec![splice])
        }
        NodeShape::Replace { value, expect } => {
            let parent = parent()?;
            expect_element(doc, node, *expect, limits)?;
            let parsed = parses_at(doc, parent, value, limits)?;
            if parsed == 0 {
                return Err(PatchFault::EmptyValue);
            }
            Ok(vec![Splice::new(edit, span, (*value).to_owned())])
        }
        NodeShape::Remove { expect } => {
            parent()?;
            expect_element(doc, node, *expect, limits)?;
            Ok(vec![Splice::new(edit, span, String::new())])
        }
    }
}

/// An addition of `xml` at `point`, on the side `side`.
fn sided(edit: usize, point: usize, xml: &str, side: Side) -> Splice {
    Splice {
        edit,
        range: point..point,
        xml: xml.to_owned(),
        side,
    }
}

/// Checks that `xml` parses as content of the element `scope`, with the namespace declarations
/// in scope there, and gives the number of its nodes besides white space.
fn parses_at(
    doc: &Document,
    scope: NodeId,
    xml: &str,
    limits: &XmlLimits,
) -> Result<usize, PatchFault> {
    let fragment =
        Document::parse_fragment(xml.as_bytes(), &doc.namespaces_in_scope(scope), limits)
            .map_err(PatchFault::XmlNotValid)?;
    let parsed = fragment.document();
    Ok(fragment
        .nodes()
        .iter()
        .filter(|&&node| !matches!(parsed.kind(node), Some(NodeKind::Text(text)) if text.trim().is_empty()))
        .count())
}

/// Checks that the element `node` equals `expect` by namespace: the same names by their
/// namespace URI, the same attributes in any order and the same text, exactly.
pub(super) fn check_expect_element(
    doc: &Document,
    node: NodeId,
    expect: Option<&str>,
    limits: &XmlLimits,
) -> Result<(), PatchFault> {
    expect_element(doc, node, expect, limits)
}

/// Checks that the element `node` equals `expect` by namespace: the same names by their
/// namespace URI, the same attributes in any order and the same text, exactly.
fn expect_element(
    doc: &Document,
    node: NodeId,
    expect: Option<&str>,
    limits: &XmlLimits,
) -> Result<(), PatchFault> {
    let expect = expect.ok_or(PatchFault::Shape(ShapeFault::NoExpect))?;
    let expected =
        Document::parse_fragment(expect.as_bytes(), &doc.namespaces_in_scope(node), limits)
            .map_err(PatchFault::ExpectNotXml)?;
    let found = expected.document();
    let nodes: Vec<NodeId> = expected
        .nodes()
        .iter()
        .copied()
        .filter(|&child| !matches!(found.kind(child), Some(NodeKind::Text(text)) if text.trim().is_empty()))
        .collect();
    let [one] = nodes.as_slice() else {
        return Err(PatchFault::ExpectNotOneElement);
    };
    if found.element(*one).is_none() {
        return Err(PatchFault::ExpectNotOneElement);
    }
    if doc.same_tree(node, (found, *one), Equality::ByNamespace) {
        Ok(())
    } else {
        Err(PatchFault::ExpectDiffers)
    }
}

/// One attribute of a start tag as the part writes it: the bytes from the white space before
/// its name to its closing quote, its name and the bytes of its value between the quotes.
struct Written {
    whole: Range<usize>,
    name: String,
    value: Range<usize>,
}

/// The attributes of the start tag at `start` of `bytes`, as written, which parsed.
fn written_attributes(bytes: &[u8], start: usize) -> Vec<Written> {
    let end = start_tag_end(bytes, start);
    let byte = |index: usize| bytes.get(index).copied().unwrap_or(b'>');
    // The first index from `from` whose byte `go` does not take, or the end of the tag.
    let skip = |from: usize, go: &dyn Fn(u8) -> bool| {
        let mut at = from;
        while at < end && go(byte(at)) {
            at += 1;
        }
        at
    };
    let mut at = skip(start + 1, &|b| {
        !b.is_ascii_whitespace() && !matches!(b, b'/' | b'>')
    });
    let mut found = Vec::new();
    loop {
        let space = at;
        at = skip(at, &|b| b.is_ascii_whitespace());
        if at >= end || matches!(byte(at), b'/' | b'>') {
            return found;
        }
        let name_start = at;
        at = skip(at, &|b| !b.is_ascii_whitespace() && b != b'=');
        let name =
            String::from_utf8_lossy(bytes.get(name_start..at).unwrap_or_default()).into_owned();
        at = skip(at, &|b| b != b'"' && b != b'\'');
        let quote = byte(at);
        let value_start = at + 1;
        at = skip(value_start, &|b| b != quote);
        found.push(Written {
            whole: space..at + 1,
            name,
            value: value_start..at,
        });
        at += 1;
    }
}

/// The splices of a change of the attribute `name`, of the namespace `namespace`, of the
/// element `node`.
fn attribute(
    tree: &Tree<'_>,
    edit: usize,
    node: NodeId,
    (name, namespace): (&QualifiedName, Option<&str>),
    change: &NodeShape<'_>,
) -> Result<Vec<Splice>, PatchFault> {
    let doc = tree.doc;
    let span = tree.checked_span(node)?;
    let current = doc.attribute(node, namespace, &name.local);
    let written = || {
        written_attributes(tree.bytes, span.start)
            .into_iter()
            .find(|attribute| {
                let (prefix, local) = match attribute.name.split_once(':') {
                    Some((prefix, local)) => (Some(prefix), local),
                    None => (None, attribute.name.as_str()),
                };
                prefix != Some("xmlns")
                    && attribute.name != "xmlns"
                    && local == name.local
                    && prefix.and_then(|prefix| doc.prefix_namespace(node, prefix)) == namespace
            })
            .ok_or(PatchFault::NoAttribute)
    };
    match change {
        NodeShape::Add { pos, value } => {
            if pos.is_some() {
                return Err(PatchFault::Shape(ShapeFault::PosNotTaken));
            }
            if current.is_some() {
                return Err(PatchFault::AttributeExists);
            }
            if let Some(prefix) = &name.prefix
                && doc.prefix_namespace(node, prefix) != namespace
            {
                return Err(PatchFault::AttributePrefix(prefix.clone()));
            }
            check_characters(value, false)?;
            let end = start_tag_end(tree.bytes, span.start);
            let point = if tree.bytes.get(end.saturating_sub(2)) == Some(&b'/') {
                end - 2
            } else {
                end - 1
            };
            Ok(vec![Splice::new(
                edit,
                point..point,
                format!(r#" {name}="{}""#, escaped(value)),
            )])
        }
        NodeShape::Replace { value, expect } => {
            let current = current.ok_or(PatchFault::NoAttribute)?;
            if expect.is_some_and(|expect| expect != current) {
                return Err(PatchFault::ExpectDiffers);
            }
            check_characters(value, false)?;
            Ok(vec![Splice::new(edit, written()?.value, escaped(value))])
        }
        NodeShape::Remove { expect } => {
            let current = current.ok_or(PatchFault::NoAttribute)?;
            if expect.is_some_and(|expect| expect != current) {
                return Err(PatchFault::ExpectDiffers);
            }
            Ok(vec![Splice::new(edit, written()?.whole, String::new())])
        }
    }
}

/// The splices of a change of the text of the element `node`, which holds no element.
fn text(
    tree: &Tree<'_>,
    edit: usize,
    node: NodeId,
    change: &NodeShape<'_>,
) -> Result<Vec<Splice>, PatchFault> {
    let doc = tree.doc;
    if doc.child_elements(node).next().is_some() {
        return Err(PatchFault::NotTextOnly);
    }
    let span = tree.checked_span(node)?;
    let current = doc.text_content(node);
    let (value, expect) = match change {
        NodeShape::Add { .. } => return Err(PatchFault::Shape(ShapeFault::AddToText)),
        NodeShape::Replace { value, expect } => (*value, *expect),
        NodeShape::Remove { expect } => ("", *expect),
    };
    if expect.is_some_and(|expect| expect != current) {
        return Err(PatchFault::ExpectDiffers);
    }
    check_characters(value, true)?;
    let content = escaped(value);
    if let Some(wrapped) = wrap_empty(tree.bytes, &span, &content) {
        return Ok(if value.is_empty() {
            Vec::new()
        } else {
            vec![Splice::new(edit, span, wrapped)]
        });
    }
    let open = start_tag_end(tree.bytes, span.start);
    let close = end_tag_start(tree.bytes, &span);
    Ok(vec![Splice::new(edit, open..close, content)])
}
