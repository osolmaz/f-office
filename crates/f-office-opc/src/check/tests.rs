//! Tests of the package layer of the package check, on small packages: a valid package has no
//! finding, and each fault gives its finding at its part and path.

use super::{PackageFindingKind as Kind, percent_decoded, source_of};
use crate::CONTENT_TYPES_PART;
use crate::testing::{Builder, CONTENT_TYPES, zip};
use crate::{Limits, Package};

/// The content type of a header part.
const HEADER: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.header+xml";

/// One finding as a test compares it: its part, its path and its kind.
type Found = (String, Option<String>, Kind);

/// A valid package: its content types, a main document with a styles part, and a hyperlink
/// outside the package.
fn valid() -> Builder {
    valid_with(CONTENT_TYPES)
}

/// The package of [`valid`] with the content types part `types`.
fn valid_with(types: &str) -> Builder {
    Builder::default()
        .part(CONTENT_TYPES_PART, types)
        .relationship("", "main", "officeDocument", "word/document.xml")
        .part("word/document.xml", "<w/>")
        .relationship("word/document.xml", "s", "styles", "styles.xml")
        .part("word/styles.xml", "<s/>")
        .external_relationship(
            "word/document.xml",
            "link",
            "hyperlink",
            "https://example.com",
        )
}

/// The content types part of [`CONTENT_TYPES`] with the elements `entries` added.
fn content_types(entries: &str) -> String {
    CONTENT_TYPES.replace("</Types>", &format!("{entries}</Types>"))
}

/// The findings of the package `bytes`.
fn found(bytes: &[u8]) -> Vec<Found> {
    let package = Package::open(bytes, &Limits::default()).unwrap();
    (package.check().unwrap().into_iter())
        .map(|finding| (finding.part, finding.path, finding.kind))
        .collect()
}

/// The findings of the package of `builder`.
fn found_in(builder: Builder) -> Vec<Found> {
    found(&builder.zip().unwrap())
}

/// A finding of `kind` in `part` at `path`.
fn at(part: &str, path: Option<&str>, kind: Kind) -> Found {
    (part.to_owned(), path.map(str::to_owned), kind)
}

#[test]
fn a_valid_package_has_no_finding() {
    assert_eq!(found_in(valid()), []);
}

#[test]
fn finds_a_package_without_content_types_or_with_content_types_that_do_not_read() {
    let without = Builder::default()
        .relationship("", "main", "officeDocument", "word/document.xml")
        .part("word/document.xml", "<w/>");
    assert_eq!(
        found_in(without),
        [at(CONTENT_TYPES_PART, None, Kind::ContentTypesMissing)]
    );
    let broken = Builder::default()
        .part(CONTENT_TYPES_PART, "<Types>")
        .relationship("", "main", "officeDocument", "word/document.xml")
        .part("word/document.xml", "<w/>");
    assert_eq!(
        found_in(broken),
        [at(CONTENT_TYPES_PART, None, Kind::NotXml)]
    );
}

#[test]
fn finds_each_part_without_a_content_type() {
    let types =
        content_types(r#"<Override PartName="/WORD/media/b.png" ContentType="image/png"/>"#);
    let builder = Builder::default()
        .part(CONTENT_TYPES_PART, types)
        .relationship("", "main", "officeDocument", "word/document.xml")
        .part("word/document.xml", "<w/>")
        .part("word/media/a.png", "a")
        .part("word/media/b.png", "b");
    assert_eq!(
        found_in(builder),
        [at("word/media/a.png", None, Kind::NoContentType)]
    );
}

#[test]
fn finds_each_entry_of_the_content_types_whose_extension_or_part_an_earlier_one_has() {
    let types = content_types(concat!(
        r#"<Default Extension="png" ContentType="image/png"/>"#,
        r#"<Default Extension="PNG" ContentType="image/x-png"/>"#,
        r#"<Override PartName="/word/document.xml" ContentType="a/b"/>"#,
        r#"<Override PartName="/WORD/DOCUMENT.XML" ContentType="a/b"/>"#,
        r#"<Override PartName="/word/styles.xml" ContentType="a/c"/>"#,
    ));
    let builder = valid_with(&types);
    assert_eq!(
        found_in(builder),
        [
            at(
                CONTENT_TYPES_PART,
                Some("Types/Default[4]"),
                Kind::DuplicateContentType
            ),
            at(
                CONTENT_TYPES_PART,
                Some("Types/Override[2]"),
                Kind::DuplicateContentType
            ),
        ]
    );
}

#[test]
fn says_which_entry_of_the_content_types_to_remove() {
    let types = content_types(r#"<Default Extension="xml" ContentType="text/xml"/>"#);
    let bytes = valid_with(&types).zip().unwrap();
    let package = Package::open(&bytes, &Limits::default()).unwrap();
    let messages: Vec<String> = (package.check().unwrap().into_iter())
        .map(|finding| finding.message)
        .collect();
    assert_eq!(
        messages,
        [
            "an earlier Default of this part has the extension xml: keep one Default for each \
          extension, and remove this one"
        ]
    );
}

#[test]
fn finds_a_package_that_names_no_main_document() {
    let builder = Builder::default()
        .part(CONTENT_TYPES_PART, CONTENT_TYPES)
        .part("word/document.xml", "<w/>");
    assert_eq!(
        found_in(builder),
        [at("_rels/.rels", None, Kind::NoMainDocument)]
    );
}

#[test]
fn finds_a_relationship_whose_target_is_missing_and_one_whose_id_an_earlier_one_has() {
    let builder = valid().relationship("word/document.xml", "s", "numbering", "numbering.xml");
    let rels = "word/_rels/document.xml.rels";
    assert_eq!(
        found_in(builder),
        [
            at(
                rels,
                Some("Relationships/Relationship[3]"),
                Kind::DuplicateRelationshipId
            ),
            at(
                rels,
                Some("Relationships/Relationship[3]"),
                Kind::TargetMissing
            ),
        ]
    );
}

#[test]
fn finds_a_relationship_whose_type_does_not_fit_the_content_type_of_its_target() {
    let types = content_types(&format!(
        r#"<Default Extension="png" ContentType="image/png"/><Override PartName="/word/header1.xml" ContentType="{HEADER}"/>"#
    ));
    let builder = Builder::default()
        .part(CONTENT_TYPES_PART, types)
        .relationship("", "main", "officeDocument", "word/document.xml")
        .part("word/document.xml", "<w/>")
        .relationship("word/document.xml", "h", "header", "header1.xml")
        .relationship("word/document.xml", "f", "footer", "header1.xml")
        .relationship("word/document.xml", "i", "image", "media/a.png")
        .relationship("word/document.xml", "x", "header", "media/a.png")
        .part("word/header1.xml", "<h/>")
        .part("word/media/a.png", "a");
    let rels = "word/_rels/document.xml.rels";
    assert_eq!(
        found_in(builder),
        [
            at(
                rels,
                Some("Relationships/Relationship[2]"),
                Kind::TargetTypeMismatch
            ),
            at(
                rels,
                Some("Relationships/Relationship[4]"),
                Kind::TargetTypeMismatch
            ),
        ]
    );
}

#[test]
fn says_the_fix_of_a_type_that_does_not_fit() {
    let types = content_types(&format!(
        r#"<Override PartName="/word/header1.xml" ContentType="{HEADER}"/>"#
    ));
    let builder = Builder::default()
        .part(CONTENT_TYPES_PART, types)
        .relationship("", "main", "officeDocument", "word/document.xml")
        .part("word/document.xml", "<w/>")
        .relationship("word/document.xml", "f", "footer", "header1.xml")
        .part("word/header1.xml", "<h/>");
    let package = Package::open(&builder.zip().unwrap(), &Limits::default()).unwrap();
    let findings = package.check().unwrap();
    let message = &findings.first().unwrap().message;
    assert!(
        message.starts_with(
            "relationship f has the type http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer, and its target word/header1.xml"
        ),
        "{message}"
    );
    assert!(
        message.contains("of the type .../header targets"),
        "{message}"
    );
}

#[test]
fn finds_a_target_whose_name_is_percent_encoded() {
    let types = content_types(r#"<Default Extension="png" ContentType="image/png"/>"#);
    let builder = Builder::default()
        .part(CONTENT_TYPES_PART, types)
        .relationship("", "main", "officeDocument", "word/document.xml")
        .part("word/document.xml", "<w/>")
        .relationship("word/document.xml", "i", "image", "media/a%20b.png")
        .part("word/media/a b.png", "a");
    assert_eq!(found_in(builder), []);
    assert_eq!(
        percent_decoded("a%20b%zz%+1%4"),
        Some("a b%zz%+1%4".to_owned())
    );
    assert_eq!(percent_decoded("plain"), None);
}

#[test]
fn finds_a_relationships_part_that_does_not_read() {
    let mut entries = valid().entries();
    for (name, bytes) in &mut entries {
        if name == "word/_rels/document.xml.rels" {
            *bytes = b"<Relationships>".to_vec();
        }
    }
    assert_eq!(
        found(&zip(entries).unwrap()),
        [at("word/_rels/document.xml.rels", None, Kind::NotXml)]
    );
}

#[test]
fn names_the_part_whose_relationships_a_relationships_part_holds() {
    assert_eq!(source_of("_rels/.rels").as_deref(), Some(""));
    assert_eq!(source_of("_rels/a.xml.rels").as_deref(), Some("a.xml"));
    assert_eq!(
        source_of("word/_rels/Document.XML.RELS").as_deref(),
        Some("word/Document.XML")
    );
    assert_eq!(source_of("word/_rels/x/a.rels"), None);
    assert_eq!(source_of("word_rels/a.rels"), None);
    assert_eq!(source_of("word/_rels/a.xml"), None);
}

#[test]
fn names_each_kind() {
    let kinds = [
        (Kind::ContentTypesMissing, "content-types-missing"),
        (Kind::NotXml, "not-xml"),
        (Kind::NoContentType, "no-content-type"),
        (Kind::DuplicateContentType, "duplicate-content-type"),
        (Kind::NoMainDocument, "no-main-document"),
        (Kind::TargetMissing, "target-missing"),
        (Kind::DuplicateRelationshipId, "duplicate-relationship-id"),
        (Kind::TargetTypeMismatch, "target-type-mismatch"),
    ];
    for (kind, name) in kinds {
        assert_eq!(kind.name(), name);
    }
}
