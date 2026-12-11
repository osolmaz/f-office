//! Tests of the content types of a package: the first of two entries counts, an override
//! comes before a default, and a part that does not read is an error.

use super::ContentTypes;
use crate::testing::{Builder, CONTENT_TYPES};
use crate::{CONTENT_TYPES_PART, Error, Limits, Package, XmlLimits};

/// A content types part with the elements `entries`.
fn types(entries: &str) -> String {
    format!(
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">{entries}</Types>"#
    )
}

/// The content types of the part `entries` of [`types`], read within the default limits.
fn parsed(entries: &str) -> ContentTypes {
    ContentTypes::parse(types(entries).as_bytes(), &XmlLimits::default()).unwrap()
}

/// XML limits of two nodes.
fn two_nodes() -> XmlLimits {
    let mut limits = XmlLimits::default();
    limits.max_nodes = 2;
    limits
}

#[test]
fn takes_the_first_of_two_entries_for_one_extension_or_one_part() {
    let read = parsed(concat!(
        r#"<Default Extension="png" ContentType="image/png"/>"#,
        r#"<Default Extension="PNG" ContentType="image/other"/>"#,
        r#"<Override PartName="/word/a.xml" ContentType="first/xml"/>"#,
        r#"<Override PartName="/Word/A.xml" ContentType="second/xml"/>"#,
    ));
    assert_eq!(read.of_extension("Png"), Some("image/png"));
    assert_eq!(read.of("word/media/image1.PNG"), Some("image/png"));
    assert_eq!(read.of_override("word/a.xml"), Some("first/xml"));
    assert_eq!(read.overridden().collect::<Vec<_>>(), ["word/a.xml"]);
}

#[test]
fn gives_a_part_its_override_before_the_default_of_its_extension() {
    let read = parsed(concat!(
        r#"<Default Extension="xml" ContentType="application/xml"/>"#,
        r#"<Override PartName="/word/document.xml" ContentType="main/xml"/>"#,
        r#"<Default ContentType="no/extension"/>"#,
        r#"<Other Extension="bin" ContentType="not/an/entry"/>"#,
    ));
    assert_eq!(read.of("/word/document.xml"), Some("main/xml"));
    assert_eq!(read.of("word/styles.xml"), Some("application/xml"));
    assert_eq!(read.of_override("word/styles.xml"), None);
    assert_eq!(read.of("word/a.bin"), None);
}

#[test]
fn refuses_a_part_that_is_not_xml_within_the_limits() {
    let limits = two_nodes();
    let many = types(
        r#"<Default Extension="a" ContentType="a/a"/><Default Extension="b" ContentType="b/b"/>"#,
    );
    assert_eq!(
        ContentTypes::parse(many.as_bytes(), &limits),
        Err(f_office_xml::Error::TooManyNodes)
    );
    assert!(matches!(
        ContentTypes::parse(b"<Types", &XmlLimits::default()),
        Err(f_office_xml::Error::Syntax(_))
    ));
}

#[test]
fn reads_the_content_types_of_a_package_within_its_limits() {
    let open =
        |builder: Builder, limits: &Limits| Package::open(&builder.zip().unwrap(), limits).unwrap();
    let without = open(
        Builder::default().part("word/document.xml", "<w/>"),
        &Limits::default(),
    );
    assert_eq!(without.content_types(), Ok(None));
    let held = Builder::default().part(CONTENT_TYPES_PART, CONTENT_TYPES);
    let read = open(held, &Limits::default())
        .content_types()
        .unwrap()
        .unwrap();
    assert_eq!(
        read.of("_rels/.rels"),
        Some("application/vnd.openxmlformats-package.relationships+xml")
    );
    let small = Limits {
        xml: two_nodes(),
        ..Limits::default()
    };
    let held = Builder::default().part(CONTENT_TYPES_PART, CONTENT_TYPES);
    let error = open(held, &small).content_types().unwrap_err();
    assert_eq!(
        error,
        Error::ContentTypes(f_office_xml::Error::TooManyNodes)
    );
    assert_eq!(
        error.to_string(),
        "bad content types part: XML has too many nodes"
    );
}
