use f_office_opc::{Limits, Package};

use super::{PartTrees, Reading, Role, parse};
use crate::body::ParagraphIds;
use crate::reader::settings::ReaderSettings;
use crate::testing::{self, Builder, DOCUMENT};
use crate::warnings::{Warning, Warnings};

const HEADER: &str = "word/header1.xml";

fn open(builder: Builder) -> Package {
    Package::open(&builder.zip().unwrap(), &Limits::default()).unwrap()
}

/// A package whose main document names the header part `HEADER` of the XML `xml`.
fn with_header(xml: &str) -> Package {
    open(
        testing::docx("<w:p/>")
            .relationship(DOCUMENT, "rIdHeader", "header", "header1.xml")
            .part(HEADER, xml),
    )
}

/// The warnings, the text of the header and the trees left after the reader of the header
/// reads it from `package` with the trees `trees`.
fn read_header(
    package: &Package,
    trees: PartTrees,
) -> (Vec<(Warning, u32)>, Option<String>, PartTrees) {
    let ids = ParagraphIds::default();
    let mut warnings = Warnings::new();
    let mut reading = Reading::new(&mut warnings, &ids, ReaderSettings::base());
    reading.trees = trees;
    let read = parse(package, Role::Story, HEADER, &mut reading).unwrap();
    let root = read.map(|(doc, root)| doc.text_content(root));
    let trees = std::mem::take(&mut reading.trees);
    let warnings = warnings.iter().map(|(w, n)| (w.clone(), n)).collect();
    (warnings, root, trees)
}

#[test]
fn a_reader_takes_the_kept_tree_and_parses_the_part_no_more() {
    let header = testing::word("hdr", "<w:p><w:r><w:t>kept</w:t></w:r></w:p>");
    let mut trees = PartTrees::default();
    assert!(trees.tree(&with_header(&header), HEADER).is_some());
    // A package without the header: its reader can read only the tree that the trees kept.
    let without = open(testing::docx("<w:p/>"));
    let (_, read, trees) = read_header(&without, trees);
    assert_eq!(read.as_deref(), Some("kept"));
    assert!(trees.kept(HEADER).is_none());
    let (_, read, _) = read_header(&without, trees);
    assert_eq!(read, None);
}

#[test]
fn a_kept_tree_gives_the_warnings_of_its_parse_once_when_its_reader_takes_it() {
    // The prefix `v` has no declaration: the reader warns of it.
    let header = testing::word("hdr", "<w:p><v:shape/></w:p>");
    let package = with_header(&header);
    let (parsed, _, _) = read_header(&package, PartTrees::default());
    let mut trees = PartTrees::default();
    trees.tree(&package, HEADER);
    let (kept, _, _) = read_header(&package, trees);
    assert_eq!(kept, parsed);
    let undeclared = kept
        .iter()
        .filter(|(w, _)| matches!(w, Warning::UndeclaredPrefix { .. }))
        .map(|(_, n)| n)
        .sum::<u32>();
    assert_eq!(undeclared, 1);
}

#[test]
fn a_kept_part_that_does_not_read_is_skipped_as_one_that_its_reader_parses() {
    let package = with_header("<w:hdr");
    let (parsed, read, _) = read_header(&package, PartTrees::default());
    assert_eq!(read, None);
    let mut trees = PartTrees::default();
    assert!(trees.tree(&package, HEADER).is_none());
    let (kept, read, trees) = read_header(&package, trees);
    assert_eq!(read, None);
    assert_eq!(kept, parsed);
    assert!(
        kept.iter()
            .any(|(w, _)| matches!(w, Warning::PartSkipped { .. }))
    );
    assert!(trees.kept(HEADER).is_none());
}

#[test]
fn keeps_no_tree_of_a_part_that_the_package_lacks() {
    let mut trees = PartTrees::default();
    assert!(trees.tree(&open(testing::docx("<w:p/>")), HEADER).is_none());
    assert!(trees.take(HEADER).is_none());
}
