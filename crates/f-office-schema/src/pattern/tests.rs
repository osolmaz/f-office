use super::{PatternError, matches};

/// Each pattern of the schemas, with values that it takes and values that it refuses.
const CASES: &[(&str, &[&str], &[&str])] = &[
    (
        r"-?[0-9]+(\.[0-9]+)?%",
        &["50%", "-12.5%", "0%"],
        &["50", "%", "1.%", "--1%"],
    ),
    (
        r"0*(([0-9])|([1-9][0-9])|([1-4][0-9][0-9])|500)%",
        &["0%", "500%", "0050%", "499%"],
        &["501%", "600%", "50"],
    ),
    (
        r"-?[0-9]+(\.[0-9]+)?(mm|cm|in|pt|pc|pi)",
        &["12pt", "-1.5in", "3pi"],
        &["12", "pt", "12px"],
    ),
    (
        r"\{[0-9A-F]{8}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{12}\}",
        &["{0E3F7B5A-1111-2222-3333-444455556666}"],
        &[
            "{0e3f7b5a-1111-2222-3333-444455556666}",
            "0E3F7B5A-1111-2222-3333-444455556666",
        ],
    ),
    (
        r"\s*[0-9]*\.[0-9]{4}\s*",
        &[" 1.2500 ", ".0000"],
        &["1.25", "1.25000"],
    ),
    (
        r"\s*0x[0-9A-Za-z]{8}\s*",
        &["0x0000ffFF", " 0x12345678"],
        &["0x123", "12345678"],
    ),
    (r"[01]*", &["", "0101"], &["012"]),
    (
        r"-?((100)|([0-9][0-9]?))(\.[0-9][0-9]?)?%",
        &["100%", "-9.25%"],
        &["101%", "1.234%"],
    ),
];

#[test]
fn takes_the_values_that_each_pattern_of_the_schemas_allows_and_no_other() {
    for (pattern, takes, refuses) in CASES {
        for value in *takes {
            assert_eq!(matches(pattern, value), Ok(true), "{pattern} {value}");
        }
        for value in *refuses {
            assert_eq!(matches(pattern, value), Ok(false), "{pattern} {value}");
        }
    }
}

#[test]
fn refuses_a_pattern_of_a_form_that_it_does_not_read() {
    for pattern in ["[^a]", "a.b", "(a", "a{2", r"\p{L}", "[a-[b]]"] {
        assert_eq!(matches(pattern, "a"), Err(PatternError), "{pattern}");
    }
}
