use super::{
    ALL_LEVELS, EntryField, EntryFields, Switches, entry_field, levels, linked_bookmark,
    lists_figures, style_levels, switches,
};
use crate::body::Paragraph;

#[test]
fn reads_the_ranges_of_levels_from_1_as_levels_from_0() {
    assert_eq!(levels("1-3"), Some(0..=2));
    assert_eq!(levels("2"), Some(1..=1));
    assert_eq!(levels("3-1"), None);
    assert_eq!(levels("0-2"), None);
    assert_eq!(levels("1-10"), None);
}

#[test]
fn reads_the_styles_of_t_in_pairs_of_a_name_and_a_level() {
    let pairs = |pairs: &[(&str, u8)]| {
        (pairs.iter())
            .map(|(name, level)| ((*name).to_owned(), *level))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        style_levels("Style1,1,Style2,2"),
        pairs(&[("Style1", 0), ("Style2", 1)])
    );
    assert_eq!(
        style_levels("Heading 1;1;Note"),
        pairs(&[("Heading 1", 0), ("Note", 0)])
    );
}

#[test]
fn reads_the_switches_that_select_entries_with_their_arguments() {
    assert_eq!(
        switches(r#"TOC \h \z \t "Style1,1,Style2,1""#),
        Switches {
            styles: vec![("Style1".to_owned(), 0), ("Style2".to_owned(), 0)],
            ..Switches::default()
        }
    );
    assert_eq!(
        switches(r#"TOC \o "1-3" \h \z \u"#),
        Switches {
            outline_levels: Some(0..=2),
            ..Switches::default()
        }
    );
    // `\u` alone takes every outline level, as a code without selecting switches does.
    for code in [r"TOC \u", r"TOC \h \z"] {
        assert_eq!(switches(code).outline_levels, Some(ALL_LEVELS), "{code}");
    }
    assert_eq!(
        switches(r#"TOC \f x \l "2-3""#).entry_fields,
        Some(EntryFields {
            identifier: Some("x".to_owned()),
            levels: 1..=2,
        })
    );
}

#[test]
fn tells_a_table_of_figures_by_c_or_a() {
    assert!(lists_figures(r#"TOC \h \z \c "Figure""#));
    assert!(lists_figures(r#"TOC \a "Table""#));
    assert!(!lists_figures(r#"TOC \o "1-3" \h"#));
}

#[test]
fn reads_the_level_and_the_identifier_of_a_tc_field() {
    let id = Paragraph::empty().id;
    let field = |level, identifier: Option<&str>| EntryField {
        paragraph: id,
        level,
        identifier: identifier.map(str::to_owned),
    };
    assert_eq!(
        entry_field(r#"TC "Entry" \l 3 \f x"#, id),
        field(2, Some("x"))
    );
    assert_eq!(entry_field(r#"TC "Entry""#, id), field(0, None));
    let any = EntryFields {
        identifier: None,
        levels: ALL_LEVELS,
    };
    assert!(any.lists(&field(0, None)));
    assert!(any.lists(&field(0, Some("c"))));
    assert!(!any.lists(&field(0, Some("x"))));
}

#[test]
fn takes_the_bookmark_of_a_pageref_or_of_a_hyperlinks_l() {
    assert_eq!(
        linked_bookmark(r"PAGEREF _Toc185 \h").as_deref(),
        Some("_Toc185")
    );
    assert_eq!(
        linked_bookmark(r#"HYPERLINK \l "_Toc186""#).as_deref(),
        Some("_Toc186")
    );
    assert_eq!(linked_bookmark(r#"HYPERLINK "https://example.com""#), None);
    assert_eq!(linked_bookmark(r"PAGE"), None);
}
