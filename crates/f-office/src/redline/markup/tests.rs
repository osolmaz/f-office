//! Tests of the markup helpers: an element written again by the places of its attribute values,
//! the attributes of a fragment, the namespaces that an element lacks, the start tag and new
//! last children of a part's root.

use f_office_xml::{Document as XmlDoc, Limits, NodeId};

use super::{
    fragment_attributes, placed_attributes, rewritten, start_tag, undeclared, with_last_children,
    with_values,
};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// A body that declares `w`, `r` and `a`, with the content `content`.
fn body(content: &str) -> String {
    format!(r#"<w:body xmlns:w="{W}" xmlns:r="{R}" xmlns:a="urn:a">{content}</w:body>"#)
}

fn parse(xml: &str) -> XmlDoc {
    XmlDoc::parse(xml.as_bytes(), &Limits::default()).unwrap()
}

/// The first child element of the root of `doc`.
fn first(doc: &XmlDoc) -> NodeId {
    doc.child_elements(doc.root().unwrap()).next().unwrap()
}

#[test]
fn rewrites_an_element_by_the_places_of_its_attribute_values() {
    let xml = body(r#"<w:p w:id="1" a:x='q'><w:r w:id = "2"/></w:p>"#);
    let doc = parse(&xml);
    let p = first(&doc);
    let markup = &xml[doc.span(p).unwrap()];
    let ids: Vec<_> = (placed_attributes(&doc, p).into_iter())
        .filter(|attribute| attribute.local == "id")
        .map(|attribute| (attribute.value, attribute.place))
        .collect();
    let [(one, p_id), (two, r_id)] = ids.as_slice() else {
        panic!("{}", ids.len());
    };
    assert_eq!((one.as_str(), two.as_str()), ("1", "2"));
    let values = [
        (p_id.clone(), "7&8".to_owned()),
        (r_id.clone(), "9".to_owned()),
    ];
    let declarations = [("a".to_owned(), "urn:a".to_owned())];
    assert_eq!(
        rewritten(&doc, p, markup, &values, &declarations).as_deref(),
        Some(r#"<w:p w:id="7&amp;8" a:x='q' xmlns:a="urn:a"><w:r w:id = "9"/></w:p>"#)
    );
    // A declaration of an empty-element tag stands before its `/>`.
    let r = doc.child_elements(p).next().unwrap();
    assert_eq!(
        rewritten(&doc, r, &xml[doc.span(r).unwrap()], &[], &declarations).as_deref(),
        Some(r#"<w:r w:id = "2" xmlns:a="urn:a"/>"#)
    );
    // Markup that is not the element's own has no place of it.
    assert_eq!(rewritten(&doc, p, "<w:p/>", &values, &[]), None);
}

#[test]
fn replaces_the_values_of_a_fragment_by_their_places_in_it() {
    let namespaces = [
        ("w".to_owned(), W.to_owned()),
        ("r".to_owned(), R.to_owned()),
    ];
    let fragment = r#"<w:r><w:pict r:id="rId4"/></w:r><w:r r:id='rId4'/>"#;
    let values: Vec<_> =
        (fragment_attributes(fragment, &namespaces, &f_office_xml::Limits::default()).into_iter())
            .filter(|attribute| attribute.namespace.as_deref() == Some(R))
            .map(|attribute| (attribute.place, format!("{}0", attribute.value)))
            .collect();
    assert_eq!(
        with_values(fragment, &values).as_deref(),
        Some(r#"<w:r><w:pict r:id="rId40"/></w:r><w:r r:id='rId40'/>"#)
    );
    // A fragment that does not read has no attributes.
    assert!(
        fragment_attributes(
            r#"<x:r x:id="1"/>"#,
            &namespaces,
            &f_office_xml::Limits::default()
        )
        .is_empty()
    );
}

#[test]
fn lists_the_namespaces_in_scope_that_an_element_does_not_declare_and_the_scope_lacks() {
    let xml = body(r#"<w:p xmlns:a="urn:b"/>"#);
    let doc = parse(&xml);
    let scope = [("r".to_owned(), R.to_owned())];
    assert_eq!(
        undeclared(&doc, first(&doc), &scope),
        [("w".to_owned(), W.to_owned())]
    );
}

#[test]
fn gives_the_start_tag_of_an_element_with_an_end_tag_only() {
    let xml = body(r#"<w:p w:id="1" ><w:r/>text</w:p>"#);
    let doc = parse(&xml);
    let p = first(&doc);
    assert_eq!(
        start_tag(&doc, &xml, p).as_deref(),
        Some(r#"<w:p w:id="1" >"#)
    );
    let r = doc.child_elements(p).next().unwrap();
    assert_eq!(start_tag(&doc, &xml, r), None);
}

#[test]
fn writes_new_last_children_with_the_prefix_of_the_root() {
    let added = |xml: &str| {
        let doc = parse(xml);
        with_last_children(&doc, xml, |prefix| {
            format!(
                "<{}e/>",
                prefix.map_or_else(String::new, |p| format!("{p}:"))
            )
        })
    };
    // After the last child element, before what follows it in the root.
    assert_eq!(
        added(r#"<T xmlns="urn:t"><d/> </T >"#).as_deref(),
        Some(r#"<T xmlns="urn:t"><d/><e/> </T >"#)
    );
    // After the start tag of a root without children, and around an empty-element root.
    assert_eq!(
        added(r#"<?xml version="1.0"?><t:T xmlns:t="urn:t"></t:T>"#).as_deref(),
        Some(r#"<?xml version="1.0"?><t:T xmlns:t="urn:t"><t:e/></t:T>"#)
    );
    assert_eq!(
        added(r#"<t:T xmlns:t="urn:t" />"#).as_deref(),
        Some(r#"<t:T xmlns:t="urn:t"><t:e/></t:T>"#)
    );
}
