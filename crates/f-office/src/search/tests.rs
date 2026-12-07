//! The rule of a text search on a paragraph's text, and the matches of laid out documents.

use f_office_docx::testing::{self, WordParts as _};

use super::{SearchOptions, SearchQuery, TextMatch, snippet};
use crate::test_fonts::{CARLITO_RUN, carlito};
use crate::{Document, Length, Options, TextStory};

/// No match.
const NONE: [&str; 0] = [];

fn found<'a>(query: &str, options: SearchOptions, text: &'a str) -> Vec<&'a str> {
    let query = SearchQuery::new(query, options);
    (query.find_in(text).into_iter())
        .map(|range| &text[range])
        .collect()
}

const fn options(case_sensitive: bool, whole_word: bool) -> SearchOptions {
    SearchOptions {
        case_sensitive,
        whole_word,
    }
}

#[test]
fn folds_the_full_case_of_the_query_and_the_text() {
    let any_case = SearchOptions::default();
    assert_eq!(found("über", any_case, "Über und über"), ["Über", "über"]);
    assert_eq!(found("ÜBER", any_case, "über"), ["über"]);
    assert_eq!(found("strasse", any_case, "Die Straße"), ["Straße"]);
    assert_eq!(
        found("ΣΟΦΟΣ", any_case, "σοφο\u{3C2} σοφός"),
        ["σοφο\u{3C2}"]
    );
}

#[test]
fn matches_a_character_whose_fold_is_longer_only_as_a_whole() {
    let any_case = SearchOptions::default();
    assert_eq!(found("ss", any_case, "ß"), ["ß"]);
    assert_eq!(found("s", any_case, "ß"), NONE);
    // A candidate that ends inside a fold does not hide the match one character after it.
    assert_eq!(found("ss", any_case, "sßa"), ["ß"]);
}

#[test]
fn compares_each_character_as_it_is_when_case_counts() {
    let exact = options(true, false);
    assert_eq!(found("über", exact, "Über"), NONE);
    assert_eq!(found("Über", exact, "Über über"), ["Über"]);
}

#[test]
fn needs_a_character_that_is_not_a_word_character_on_each_side_of_a_whole_word() {
    let whole = options(false, true);
    assert_eq!(found("Tw", whole, "One Two"), NONE);
    assert_eq!(found("two", whole, "One Two, two_x"), ["Two"]);
    assert_eq!(found("ab", whole, "abab ab"), ["ab"]);
}

#[test]
fn finds_nothing_for_an_empty_query_and_crosses_line_breaks() {
    assert!(SearchQuery::new("", SearchOptions::default()).is_empty());
    assert_eq!(found("", SearchOptions::default(), "text"), NONE);
    assert_eq!(
        found("end start", SearchOptions::default(), "the end start"),
        ["end start"]
    );
    assert_eq!(found("a\nb", SearchOptions::default(), "a\nb"), ["a\nb"]);
}

#[test]
fn gives_a_snippet_around_the_match_on_one_line() {
    let text = "a\tb\u{FFFC} match  c\nd";
    let start = text.find("match").unwrap();
    assert_eq!(snippet(text, start..start + 5), "a b match c d");
    let long = format!("{}match{}", "x".repeat(40), "y".repeat(40));
    assert_eq!(
        snippet(&long, 40..45),
        format!("…{}match{}…", "x".repeat(36), "y".repeat(36))
    );
}

/// A paragraph of one Carlito run of `text`.
fn para(text: &str) -> String {
    format!(r#"<w:p><w:r>{CARLITO_RUN}<w:t xml:space="preserve">{text}</w:t></w:r></w:p>"#)
}

/// A page of 200 by 300 points with margins of half an inch and the header `h1`.
const SECTION: &str = r#"<w:sectPr><w:headerReference w:type="default" r:id="h1"/><w:pgSz w:w="4000" w:h="6000"/><w:pgMar w:top="720" w:right="720" w:bottom="720" w:left="720" w:header="360" w:footer="360"/></w:sectPr>"#;

const LONG: &str = "Pages stay pixels, and the engine says where each piece of text lies on them.";

/// Two pages: on the first, the header "Head über" and the long paragraph that wraps; on the
/// second the header and "Über".
fn document() -> Document {
    let body = [
        para(LONG),
        r#"<w:p><w:r><w:br w:type="page"/></w:r></w:p>"#.to_owned(),
        para("Über"),
        SECTION.to_owned(),
    ]
    .concat();
    let docx = testing::docx(&body)
        .plain_styles()
        .word_part("h1", "header", "header1.xml", "hdr", &para("Head über"))
        .zip()
        .unwrap();
    Document::open(&docx, &carlito(), &Options::base())
        .unwrap()
        .value
}

fn summary(found: &TextMatch) -> (TextStory, usize, u32, u32, usize, usize) {
    let lines = found.boxes.len();
    (
        found.story,
        found.paragraph,
        found.start,
        found.end,
        found.page,
        lines,
    )
}

#[test]
fn finds_every_story_in_the_reading_order_of_the_pages() {
    let document = document();
    let matches = document.search(&SearchQuery::new("über", SearchOptions::default()));
    let header = |page| TextStory::Header { page };
    assert_eq!(
        matches.iter().map(summary).collect::<Vec<_>>(),
        [
            (header(0), 0, 5, 10, 0, 1),
            (header(1), 0, 5, 10, 1, 1),
            (TextStory::Body, 2, 0, 5, 1, 1),
        ]
    );
    assert_eq!(matches[2].address, Some("p3".parse().unwrap()));
    assert_eq!(matches[2].snippet, "Über");
    let first = matches[2].boxes[0];
    assert!(first.width > Length::ZERO && first.height > crate::Length::ZERO);
}

#[test]
fn finds_a_phrase_across_the_wrap_of_a_paragraph_with_a_box_on_each_line() {
    let document = document();
    let lines = document.text_map(0);
    let body: Vec<_> = (lines.iter())
        .filter(|line| line.story == TextStory::Body && line.paragraph == 0)
        .collect();
    assert!(body.len() >= 2, "{body:?}");
    let wrap = body[1].start as usize;
    let phrase = &LONG[wrap - 6..wrap + 5];
    let matches = document.search(&SearchQuery::new(phrase, SearchOptions::default()));
    assert_eq!(matches.len(), 1, "{phrase:?}");
    assert_eq!(
        (matches[0].start as usize, matches[0].end as usize),
        (wrap - 6, wrap + 5)
    );
    assert_eq!(matches[0].boxes.len(), 2);
    assert!(matches[0].boxes[1].top > matches[0].boxes[0].top);
}
