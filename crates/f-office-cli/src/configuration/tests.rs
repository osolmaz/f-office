//! Tests of the configuration's layers: the parts of `--set` and the keys that `foffice config`
//! prints.

use super::{quoted, split_set};

#[test]
fn splits_a_set_at_its_first_equals_sign_outside_quotes() {
    assert_eq!(
        split_set("printer.dots_per_inch=1200"),
        Some(("printer.dots_per_inch", "1200"))
    );
    assert_eq!(
        split_set(r#"fonts.installed."A=B"=true"#),
        Some((r#"fonts.installed."A=B""#, "true"))
    );
    assert_eq!(
        split_set("fonts.use.Arial=My = Arial"),
        Some(("fonts.use.Arial", "My = Arial"))
    );
    assert_eq!(split_set("zone_minutes"), None);
}

#[test]
fn quotes_a_text_as_toml() {
    assert_eq!(quoted("a\"b\\c\n"), r#""a\"b\\c\u000A""#);
}
