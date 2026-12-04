use super::{
    enumeration_words, integer, is_base64, is_date_time, is_decimal, is_float, is_language, is_name,
};

#[test]
fn reads_integers_with_a_sign_and_beyond_the_range_of_128_bits() {
    assert_eq!(integer("-12"), Some(-12));
    assert_eq!(integer("+7"), Some(7));
    assert_eq!(integer("1".repeat(50).as_str()), Some(i128::MAX));
    for value in ["", "-", "1.0", "1e3", " 1"] {
        assert_eq!(integer(value), None, "{value}");
    }
}

#[test]
fn reads_decimal_and_floating_point_numbers() {
    for value in ["1", "-1.5", ".5", "5.", "+0.0"] {
        assert!(is_decimal(value), "{value}");
    }
    for value in ["", ".", "1.2.3", "1e3", "a"] {
        assert!(!is_decimal(value), "{value}");
    }
    for value in ["1e3", "-1.5E-2", "INF", "NaN", "2"] {
        assert!(is_float(value), "{value}");
    }
    assert!(!is_float("1e"));
}

#[test]
fn reads_base64_with_white_space_and_padding() {
    for value in ["", "QUJD", "QUI=", "QQ==", "QU JD\nREVG"] {
        assert!(is_base64(value), "{value}");
    }
    for value in ["QUJ", "Q===", "QU=D", "QU*D"] {
        assert!(!is_base64(value), "{value}");
    }
}

#[test]
fn reads_names_and_language_tags() {
    assert!(is_name("_a.b-c1") && is_name("ünï"));
    assert!(!is_name("1a") && !is_name("a:b") && !is_name(""));
    assert!(is_language("en-US") && is_language("") && is_language("zh-Hant-TW"));
    assert!(!is_language("en_US") && !is_language("toolonglanguage"));
}

#[test]
fn reads_dates_with_and_without_a_zone() {
    for value in [
        "2026-12-04T10:20:30Z",
        "2026-12-04T10:20:30.5+01:00",
        "2026-12-04T10:20:30",
    ] {
        assert!(is_date_time(value), "{value}");
    }
    for value in ["2026-12-04", "2026-13-04T10:20:30Z", "2026-12-04T10:20Z"] {
        assert!(!is_date_time(value), "{value}");
    }
}

#[test]
fn names_the_values_of_an_enumeration() {
    assert_eq!(enumeration_words(&["a"]), "`a`");
    assert_eq!(
        enumeration_words(&["a", "b", "c"]),
        "one of `a`, `b` and `c`"
    );
    let many: Vec<String> = (0..20).map(|n| n.to_string()).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    assert!(enumeration_words(&many).ends_with("(20 values)"));
}
