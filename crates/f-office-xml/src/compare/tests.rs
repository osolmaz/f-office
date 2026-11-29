//! Tests of the two equalities of [`Document::same_tree`].

use crate::{Document, Equality, Limits};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

/// Whether the root elements of two parts are the same under `equality`.
fn same(left: &str, right: &str, equality: Equality) -> bool {
    let limits = Limits::default();
    let (a, b) = (
        Document::parse(left.as_bytes(), &limits).unwrap(),
        Document::parse(right.as_bytes(), &limits).unwrap(),
    );
    a.same_tree(a.root().unwrap(), (&b, b.root().unwrap()), equality)
}

#[test]
fn as_written_compares_prefixes_declarations_and_attribute_order() {
    let element = format!(r#"<w:p xmlns:w="{W}" w:a="1" w:b="2"><w:t>x</w:t></w:p>"#);
    assert!(same(&element, &element, Equality::AsWritten));
    let quoted = format!(r"<w:p  xmlns:w='{W}' w:a='1' w:b='2'><w:t>x</w:t></w:p>");
    assert!(same(&element, &quoted, Equality::AsWritten));
    let prefix = format!(r#"<v:p xmlns:v="{W}" v:a="1" v:b="2"><v:t>x</v:t></v:p>"#);
    assert!(!same(&element, &prefix, Equality::AsWritten));
    let order = format!(r#"<w:p xmlns:w="{W}" w:b="2" w:a="1"><w:t>x</w:t></w:p>"#);
    assert!(!same(&element, &order, Equality::AsWritten));
}

#[test]
fn by_namespace_compares_names_by_their_uri_and_attributes_in_any_order() {
    let element = format!(r#"<w:p xmlns:w="{W}" w:a="1" w:b="2"><w:t>x</w:t></w:p>"#);
    let other = format!(r#"<v:p w:b="2" xmlns:v="{W}" xmlns:w="{W}" v:a="1"><v:t>x</v:t></v:p>"#);
    assert!(same(&element, &other, Equality::ByNamespace));
    let value = format!(r#"<w:p xmlns:w="{W}" w:a="1" w:b="3"><w:t>x</w:t></w:p>"#);
    assert!(!same(&element, &value, Equality::ByNamespace));
    let extra = format!(r#"<w:p xmlns:w="{W}" w:a="1" w:b="2" w:c="3"><w:t>x</w:t></w:p>"#);
    assert!(!same(&element, &extra, Equality::ByNamespace));
    let uri = r#"<w:p xmlns:w="urn:other" w:a="1" w:b="2"><w:t>x</w:t></w:p>"#;
    assert!(!same(&element, uri, Equality::ByNamespace));
}

#[test]
fn by_namespace_compares_text_exactly_and_names_without_a_namespace_by_prefix() {
    let text = format!(r#"<w:t xmlns:w="{W}" xml:space="preserve"> x </w:t>"#);
    let trimmed = format!(r#"<w:t xmlns:w="{W}" xml:space="preserve">x</w:t>"#);
    assert!(!same(&text, &trimmed, Equality::ByNamespace));
    let spaced = format!(r#"<w:p xmlns:w="{W}"> <w:t>x</w:t></w:p>"#);
    let tight = format!(r#"<w:p xmlns:w="{W}"><w:t>x</w:t></w:p>"#);
    assert!(!same(&spaced, &tight, Equality::ByNamespace));
    assert!(same("<p><t/></p>", "<p><t/></p>", Equality::ByNamespace));
    assert!(!same("<p/>", "<q/>", Equality::ByNamespace));
}
