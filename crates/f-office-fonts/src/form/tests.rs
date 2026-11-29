use super::{quoted, repeated_key, sections, text_of};

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

#[test]
fn reads_the_sections_of_the_kinds_that_it_knows() {
    let text = "# A comment.\n\n[[face]]\nfamily = \"a\"\n  style = 3  \n[[name]]\n[[other]]\n";
    assert_eq!(
        sections(text, &["face", "name"]),
        Err("[[other]]".to_owned())
    );
    let known = text.replace("[[other]]\n", "");
    let read = sections(&known, &["face", "name"]).unwrap();
    assert_eq!(
        read,
        [
            ("face", pairs(&[("family", "\"a\""), ("style", "3")])),
            ("name", Vec::new()),
        ]
    );
    assert_eq!(sections("key = 1\n", &["face"]), Err("key = 1".to_owned()));
    assert_eq!(
        sections("[[face]]\nno pair\n", &["face"]),
        Err("no pair".to_owned())
    );
}

#[test]
fn finds_a_key_that_a_section_holds_twice() {
    assert_eq!(repeated_key(&pairs(&[("a", "1"), ("b", "2")])), None);
    assert_eq!(
        repeated_key(&pairs(&[("a", "1"), ("b", "2"), ("a", "3")])),
        Some("a")
    );
}

#[test]
fn writes_and_reads_every_text_as_it_is() {
    for text in ["a\\b \"c\"", "Arial İtalik", "arial i\u{307}talik", ""] {
        let value = quoted(text).unwrap();
        let section = pairs(&[("name", value.as_str())]);
        assert_eq!(text_of(&section, "name", || ()), Ok(Some(text.to_owned())));
    }
    assert_eq!(quoted("a\\\"b").unwrap(), "\"a\\\\\\\"b\"");
    assert_eq!(quoted("line\nbreak"), None);
    assert_eq!(text_of(&[], "name", || ()), Ok(None));
}

#[test]
fn refuses_a_text_that_the_form_does_not_decode() {
    for value in [
        "\"arial i\\u{307}talik\"",
        "\"tab\\tthere\"",
        "\"a\"b\"",
        "\"a\\\"",
        "\"a\u{7}b\"",
        "3",
        "\"open",
    ] {
        let section = pairs(&[("name", value)]);
        assert_eq!(
            text_of(&section, "name", || "wrong"),
            Err("wrong"),
            "{value}"
        );
    }
}
