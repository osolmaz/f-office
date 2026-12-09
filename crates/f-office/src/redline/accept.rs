//! The documents of a redline with their own tracked changes accepted.
//!
//! A comparison of two documents reads each of them as if every tracked change in it were
//! accepted, in the main document and in its headers, footers, footnotes, endnotes and comments:
//! the redline holds only its own changes, from the accepted text of the original to the
//! accepted text of the revised document.

use std::borrow::Cow;

use f_office_docx::{Options as DocxOptions, PreparedDocx};
use f_office_opc::Package;
use f_office_xml::{Document as XmlDoc, NodeId};

use super::{W_NS, XML_ALIASES, docx_as_edit_error, package_error};
use crate::Target;
use crate::edit::{At, EditError, EditLimits, EditOptions, Operation, Verb, apply};

/// The last segment of the relationship types of the main part's stories other than its own
/// body, which can hold tracked changes.
const STORIES: [&str; 5] = ["/header", "/footer", "/footnotes", "/endnotes", "/comments"];

/// The elements of a tracked change: content inserted, deleted or moved, a change of
/// properties, and a change of a table's cells or grid.
const CHANGES: [&str; 22] = [
    "ins",
    "del",
    "moveFrom",
    "moveTo",
    "moveFromRangeStart",
    "moveToRangeStart",
    "rPrChange",
    "pPrChange",
    "sectPrChange",
    "tblPrChange",
    "tblPrExChange",
    "trPrChange",
    "tcPrChange",
    "tblGridChange",
    "numberingChange",
    "cellIns",
    "cellDel",
    "cellMerge",
    "customXmlInsRangeStart",
    "customXmlDelRangeStart",
    "customXmlMoveFromRangeStart",
    "customXmlMoveToRangeStart",
];

/// `docx` with every tracked change of its stories accepted, or `docx` itself when none holds
/// one.
///
/// # Errors
///
/// Returns [`EditError`] when the package or a story does not read, or when accepting the
/// changes fails.
pub(super) fn with_changes_accepted<'a>(
    docx: &'a [u8],
    limits: &EditLimits,
) -> Result<Cow<'a, [u8]>, EditError> {
    let package = Package::open(docx, &limits.package).map_err(package_error)?;
    let main = package.main_document().map_err(package_error)?;
    let stories = package
        .relationships(&main)
        .map_err(package_error)?
        .relationships
        .iter()
        .filter(|relationship| {
            !relationship.external
                && STORIES
                    .iter()
                    .any(|story| relationship.rel_type.ends_with(story))
        })
        .map(|relationship| Some(relationship.target.clone()))
        .collect::<Vec<_>>();
    let operations = std::iter::once(None)
        .chain(stories)
        .filter(|part| {
            package
                .part(part.as_deref().unwrap_or(&main))
                .is_some_and(|xml| holds_changes(xml, limits))
        })
        .map(|part| {
            let mut operation = Operation::new(Verb::Accept);
            operation.part = part;
            operation.at = Some(At::AllRevisions);
            operation
        })
        .collect::<Vec<_>>();
    if operations.is_empty() {
        return Ok(Cow::Borrowed(docx));
    }
    let blocks = PreparedDocx::open(package, &DocxOptions::default())
        .map_err(docx_as_edit_error)?
        .text_blocks();
    let options = EditOptions::with_limits(*limits);
    let accepted = apply(docx, &blocks, &operations, Target::default(), &options)?;
    Ok(Cow::Owned(accepted.value.docx))
}

/// Whether the part `xml` holds an element of a tracked change. A part that does not parse
/// holds none that F-Office could accept.
fn holds_changes(xml: &[u8], limits: &EditLimits) -> bool {
    XmlDoc::parse_with_aliases(xml, &limits.package.xml, XML_ALIASES)
        .is_ok_and(|doc| doc.root().is_ok_and(|root| has_change(&doc, root)))
}

fn has_change(doc: &XmlDoc, node: NodeId) -> bool {
    doc.child_elements(node)
        .any(|child| CHANGES.iter().any(|name| doc.is(child, W_NS, name)) || has_change(doc, child))
}
