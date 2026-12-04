//! Edits of a DOCX file: an edit list of patch operations after XML Patch (RFC 5261), `add`,
//! `replace` and `remove`, made all or none ([`apply`]), each of which names the file as it was
//! before the list. An operation names a node of any XML part by its path ([`Path`]), a block
//! of the body by its address, a range of a paragraph's text, or a whole part, and carries new
//! XML or text, the bytes of a part, or a typed payload: a comment ([`Comment`]) or a picture in
//! line with the text ([`Inline`]). The DOCX crate makes the list into the new bytes of each
//! part that it changes ([`f_office_docx::patch`]).
//!
//! An operation replaces the bytes of a node's span in its part and keeps every other byte of
//! the part ([`f_office_xml::Document::span`]), and the package writer keeps every other byte
//! of the package ([`f_office_opc::write_package`]). With the feature `json`, [`parse`] reads
//! an edit list from its JSON form, and [`list_schema`] gives that form's JSON Schema.

mod image;
#[cfg(feature = "json")]
mod json;
#[cfg(test)]
mod tests;

pub use f_office_docx::patch::{
    At, Comment, ExpectedBlocks, ImageFile, Inline, Mismatch, NewRelationship, NodeText, Operation,
    PatchFault, Path, PathError, Payload, Position, ShapeFault, TextFault, Verb, WholePartFault,
};
pub use image::{ImageError, image_file};
#[cfg(feature = "json")]
pub use json::{EntryFault, ListContext, ListError, list_schema, parse};

use std::collections::HashMap;
use std::fmt;

use f_office_docx::patch::{self, PatchError};
use f_office_opc::{Limits, Package, Relationship, WriteError, write_package};

use f_office_docx::package_check::PackageCheck;

use crate::package_check::{Finding, FindingKind, Severity};
use crate::{ConfigurationError, Target, TextBlock, Warned, Warning, Warnings};

/// What [`apply`] makes: the new file, and the text blocks that it must have.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Edited {
    /// The new DOCX file.
    pub docx: Vec<u8>,
    /// The text blocks that the new file must have, which a caller compares with those of
    /// its layout (`Document::text_blocks`): none when no operation of the list changes a
    /// block in a way that F-Office knows, or when one changes the main document part's XML,
    /// whose effect on the blocks F-Office does not know.
    pub expected: Option<ExpectedBlocks>,
}

/// The limits of an edit list. Start from [`EditLimits::default`] and set the limits that
/// differ, so that a new limit breaks no caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct EditLimits {
    /// The largest edit list that [`parse`] reads, in bytes.
    pub max_list_bytes: usize,
    /// The most operations of one list.
    pub max_edits: usize,
    /// The largest `value`, `expect` or `text` of one operation, in bytes.
    pub max_xml_bytes: usize,
    /// The largest file of one operation, a part's bytes or a picture, in bytes.
    pub max_file_bytes: usize,
    /// The limits of the package and of its XML parts.
    pub package: Limits,
}

impl Default for EditLimits {
    fn default() -> Self {
        Self {
            max_list_bytes: 16 << 20,
            max_edits: 10_000,
            max_xml_bytes: 4 << 20,
            max_file_bytes: 32 << 20,
            package: Limits::default(),
        }
    }
}

/// Why an edit list could not be made: the fault, with the index of the operation that has it,
/// from 0, when one operation has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditError {
    /// The index of the operation in its list, from 0, or `None` for a fault of the whole list.
    pub edit: Option<usize>,
    /// The fault.
    pub fault: EditFault,
}

/// What is wrong with an edit list or with one operation.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum EditFault {
    /// The list holds more operations than [`EditLimits::max_edits`].
    TooManyEdits {
        /// The limit.
        limit: usize,
    },
    /// The file does not open as a package.
    Package(f_office_opc::Error),
    /// The profile of the target, whose Word's open outcomes the package check gives, does not
    /// read.
    Configuration(ConfigurationError),
    /// A `value`, an `expect` or a `text` is larger than [`EditLimits::max_xml_bytes`].
    XmlTooLarge {
        /// The limit.
        limit: usize,
    },
    /// A file is larger than [`EditLimits::max_file_bytes`].
    FileTooLarge {
        /// The limit.
        limit: usize,
    },
    /// The operation does not fit the file.
    Patch(PatchFault),
    /// The package writer could not write the new package.
    Write(WriteError),
    /// The new file has more errors of the package check than the file before of one kind in
    /// one part: the new file's errors of each such kind and part.
    AddsErrors(Vec<Finding>),
}

/// The most findings that the message of [`EditFault::AddsErrors`] names.
const NAMED_FINDINGS: usize = 5;

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.edit {
            Some(index) => write!(f, "edit {index} of the list (from 0): {}", self.fault),
            None => self.fault.fmt(f),
        }
    }
}

impl std::error::Error for EditError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.fault.source()
    }
}

impl fmt::Display for EditFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyEdits { limit } => {
                write!(
                    f,
                    "the list holds more than {limit} edits: split it into several lists"
                )
            }
            Self::Package(_) => f.write_str("the file does not open as a package"),
            Self::Configuration(_) => f.write_str("the target's profile does not read"),
            Self::XmlTooLarge { limit } => write!(
                f,
                "a value, an expect or a text is larger than {limit} bytes: change a smaller node"
            ),
            Self::FileTooLarge { limit } => {
                write!(f, "a file is larger than {limit} bytes: save it smaller")
            }
            Self::Patch(fault) => fault.fmt(f),
            Self::Write(_) => f.write_str("the new package could not be written"),
            Self::AddsErrors(findings) => {
                f.write_str("the edits add errors that the package check finds: ")?;
                for (index, finding) in findings.iter().take(NAMED_FINDINGS).enumerate() {
                    if index > 0 {
                        f.write_str("; ")?;
                    }
                    finding.fmt(f)?;
                }
                if let Some(more) = findings
                    .len()
                    .checked_sub(NAMED_FINDINGS)
                    .filter(|&more| more > 0)
                {
                    write!(f, "; and {more} more")?;
                }
                f.write_str(": change the operations so that they add none")
            }
        }
    }
}

impl std::error::Error for EditFault {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Package(error) => Some(error),
            Self::Configuration(error) => Some(error),
            Self::Patch(fault) => fault.source(),
            Self::Write(error) => Some(error),
            _ => None,
        }
    }
}

/// The relationship type, at its end, of a package's digital signature origin (ECMA-376
/// Part 2, 13.2.4).
const SIGNATURE_ORIGIN: &str = "/digital-signature/origin";

/// The folder of the parts of a package's digital signatures, which signing programs write.
const SIGNATURES_FOLDER: &str = "_xmlsignatures/";

/// Makes the operations `operations` in the DOCX file `docx`, all or none, and gives the new
/// file with the text blocks that it must have. Each operation names the file as it was before
/// the list. An address names a block of `blocks`, the text blocks of the file's layout
/// ([`Document::text_blocks`](crate::Document::text_blocks)); a list without addresses, ranges
/// of text and typed payloads may pass none. With no operation, the new file is `docx`. The
/// warning [`Warning::SignatureBroken`] comes when the list changes a signed package, and
/// [`Warning::NoteKept`] when a removed or replaced element holds the reference of a footnote
/// or an endnote. The new file has no more errors of the package check for `target`
/// ([`crate::package_check::check`]) of any kind in any part than the file before, so an old
/// fault of the file blocks no edit.
///
/// # Errors
///
/// Returns the first fault, with the index of its operation: a list beyond [`EditLimits`], a
/// file that does not open, an operation that does not fit the file, two operations whose
/// targets overlap, or a package that the writer does not write.
pub fn apply(
    docx: &[u8],
    blocks: &[TextBlock],
    operations: &[Operation],
    target: Target,
    limits: &EditLimits,
) -> Result<Warned<Edited>, EditError> {
    if operations.len() > limits.max_edits {
        return Err(whole(EditFault::TooManyEdits {
            limit: limits.max_edits,
        }));
    }
    for (index, operation) in operations.iter().enumerate() {
        check_sizes(operation, limits).map_err(|fault| EditError {
            edit: Some(index),
            fault,
        })?;
    }
    let package =
        Package::open(docx, &limits.package).map_err(|error| whole(EditFault::Package(error)))?;
    let plan = patch::plan(&package, blocks, operations, &limits.package.xml).map_err(
        |PatchError { edit, fault, .. }| EditError {
            edit,
            fault: EditFault::Patch(fault),
        },
    )?;
    let changes = plan.part_changes();
    let bytes = write_package(docx, &changes, &limits.package)
        .map_err(|error| whole(EditFault::Write(error)))?;
    if !changes.is_empty() {
        let check =
            PackageCheck::of(target).map_err(|error| whole(EditFault::Configuration(error)))?;
        let added = added_errors(check, (docx, &bytes), &limits.package)?;
        if !added.is_empty() {
            return Err(whole(EditFault::AddsErrors(added)));
        }
    }
    let mut warnings = Warnings::new();
    if plan.notes_kept {
        warnings.push(Warning::NoteKept);
    }
    if !changes.is_empty() && signed(&package) {
        warnings.push(Warning::SignatureBroken);
    }
    Ok(Warned::new(
        Edited {
            docx: bytes,
            expected: plan.expected,
        },
        warnings,
    ))
}

/// The errors of the package check `check` of the new file `after` of each kind, part and
/// subject of which it has more than the file `before`, in the order of the check. Findings
/// compare by their kind, part and subject only, because an edit can move the path of an old
/// fault and change its message, such as when it adds the part that an old reference names.
fn added_errors(
    check: PackageCheck,
    (before, after): (&[u8], &[u8]),
    limits: &Limits,
) -> Result<Vec<Finding>, EditError> {
    let errors = |docx: &[u8]| -> Result<Vec<Finding>, EditError> {
        let findings = check
            .check(docx, limits)
            .map_err(|error| whole(EditFault::Package(error)))?;
        Ok(findings
            .into_iter()
            .filter(|finding| finding.severity == Severity::Error)
            .collect())
    };
    let before = errors(before)?;
    let after = errors(after)?;
    let (old, new) = (count(&before), count(&after));
    let rose = |finding: &Finding| {
        let key = (
            finding.kind,
            finding.part.as_str(),
            finding.subject.as_deref(),
        );
        new.get(&key).copied().unwrap_or(0) > old.get(&key).copied().unwrap_or(0)
    };
    Ok(after
        .iter()
        .filter(|finding| rose(finding))
        .cloned()
        .collect())
}

/// The number of `findings` of each kind, part and subject.
fn count(findings: &[Finding]) -> HashMap<(FindingKind, &str, Option<&str>), usize> {
    let mut counts: HashMap<(FindingKind, &str, Option<&str>), usize> = HashMap::new();
    for finding in findings {
        let key = (
            finding.kind,
            finding.part.as_str(),
            finding.subject.as_deref(),
        );
        *counts.entry(key).or_default() += 1;
    }
    counts
}

/// Checks the sizes of the values and the files of `operation` against `limits`.
fn check_sizes(operation: &Operation, limits: &EditLimits) -> Result<(), EditFault> {
    let xml_too_large = EditFault::XmlTooLarge {
        limit: limits.max_xml_bytes,
    };
    let file_too_large = EditFault::FileTooLarge {
        limit: limits.max_file_bytes,
    };
    let texts = [operation.text.as_deref(), operation.expect.as_deref()];
    let (payload_text, file) = match &operation.payload {
        Some(Payload::Value(value)) => (Some(value.as_str()), None),
        Some(Payload::Comment(comment)) => (Some(comment.value.as_str()), None),
        Some(Payload::Inline(inline)) => {
            (Some(inline.descr.as_str()), Some(inline.file.data().len()))
        }
        Some(Payload::File(data)) => (None, Some(data.len())),
        _ => (None, None),
    };
    if texts
        .into_iter()
        .chain([payload_text])
        .flatten()
        .any(|text| text.len() > limits.max_xml_bytes)
    {
        return Err(xml_too_large);
    }
    if file.is_some_and(|size| size > limits.max_file_bytes) {
        return Err(file_too_large);
    }
    Ok(())
}

/// Each node of the part `part` of the DOCX file `docx` that `at` matches, in the order of the
/// part, with its own path and its text as an `expect` gives it: the XML of an element as the
/// part holds its bytes, the value of an attribute, or the text of an element. A step without a
/// test, or a descendant step (`//`), can match several elements.
///
/// # Errors
///
/// Returns the fault, with no index: a file that does not open, a part that it does not hold or
/// that is not XML in UTF-8, or a path that matches no node.
pub fn node_texts(
    docx: &[u8],
    part: &str,
    at: &Path,
    limits: &EditLimits,
) -> Result<Vec<NodeText>, EditError> {
    let package =
        Package::open(docx, &limits.package).map_err(|error| whole(EditFault::Package(error)))?;
    patch::node_texts(&package, part, at, &limits.package.xml)
        .map_err(|fault| whole(EditFault::Patch(fault)))
}

/// An error of the whole list or call, with no index.
const fn whole(fault: EditFault) -> EditError {
    EditError { edit: None, fault }
}

/// Whether the package is signed: a package relationship names a digital signature origin, or
/// a part lies in the folder of signatures.
fn signed(package: &Package) -> bool {
    let origin = package
        .relationships("")
        .is_ok_and(|part| Relationship::by_type(&part.relationships, SIGNATURE_ORIGIN).is_some());
    origin
        || package.part_names().any(|name| {
            name.get(..SIGNATURES_FOLDER.len())
                .is_some_and(|folder| folder.eq_ignore_ascii_case(SIGNATURES_FOLDER))
        })
}
