//! Text for new XML of an edit.

/// `text` with the characters that XML text and an attribute value in double quotes reserve
/// (`&`, `<`, `>` and `"`) written as references.
#[must_use]
pub fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

/// The name `local` with the prefix `prefix`, if any, as a tag or an attribute writes it.
#[must_use]
pub fn qualified(prefix: Option<&str>, local: &str) -> String {
    prefix.map_or_else(|| local.to_owned(), |prefix| format!("{prefix}:{local}"))
}

/// The empty element `name` with the attributes `attributes` in their order, each a qualified
/// name and its value, which this writes escaped ([`escaped`]).
#[must_use]
pub fn empty_element(name: &str, attributes: &[(&str, &str)]) -> String {
    let mut out = format!("<{name}");
    for (attribute, value) in attributes {
        out.push(' ');
        out.push_str(attribute);
        out.push_str("=\"");
        out.push_str(&escaped(value));
        out.push('"');
    }
    out.push_str("/>");
    out
}

#[cfg(test)]
mod tests {
    use super::{empty_element, escaped, qualified};
    use crate::{Document, Limits};

    #[test]
    fn writes_the_reserved_characters_as_references() {
        assert_eq!(
            escaped(r#"a & b < c > d "e" 'f'"#),
            "a &amp; b &lt; c &gt; d &quot;e&quot; 'f'"
        );
        assert_eq!(escaped("plain"), "plain");
    }

    #[test]
    fn reads_back_as_the_text_and_the_attribute_value() {
        let text = r#"<&>" x"#;
        let xml = format!(r#"<a b="{0}">{0}</a>"#, escaped(text));
        let doc = Document::parse(xml.as_bytes(), &Limits::default()).unwrap();
        let root = doc.root().unwrap();
        assert_eq!(doc.attribute(root, None, "b"), Some(text));
        assert_eq!(doc.text_content(root), text);
    }

    #[test]
    fn writes_an_empty_element_with_its_attributes_in_order() {
        assert_eq!(
            empty_element("x:Default", &[("Extension", "png"), ("ContentType", "a&b")]),
            r#"<x:Default Extension="png" ContentType="a&amp;b"/>"#
        );
        assert_eq!(empty_element("a", &[]), "<a/>");
        assert_eq!(qualified(Some("x"), "Override"), "x:Override");
        assert_eq!(qualified(None, "Override"), "Override");
    }
}
