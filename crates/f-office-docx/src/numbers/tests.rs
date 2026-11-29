use f_office_xml::{Document, Limits};

use super::{NOT_NEGATIVE, decimal, fiftieths, hex, text_scale};
use crate::ns::W;
use crate::reader::PartReader;
use crate::warnings::ReadAs;

#[test]
fn reads_a_decimal_number_with_a_sign_and_drops_the_fraction() {
    let cases = [
        ("2", Some(2)),
        ("+2", Some(2)),
        ("-2", Some(-2)),
        ("2.7", Some(2)),
        ("1.7", Some(1)),
        ("2.", Some(2)),
        ("0", Some(0)),
        (" 2 ", None),
        ("two", None),
        ("2x", None),
        ("2.x", None),
        (".5", None),
        ("+-2", None),
        ("", None),
    ];
    for (text, expected) in cases {
        assert_eq!(decimal(text), expected, "{text}");
    }
}

#[test]
fn reads_hex_digits_in_either_case_with_a_sign_and_leading_zeros() {
    let cases = [
        ("04A0", Some(0x04A0)),
        ("0a20", Some(0x0A20)),
        ("+0420", Some(0x0420)),
        ("00420", Some(0x0420)),
        ("00A1B2C3", Some(0x00A1_B2C3)),
        (" 04A0 ", None),
        ("wide", None),
        ("04A0x", None),
        ("", None),
    ];
    for (text, expected) in cases {
        assert_eq!(hex(text), expected, "{text}");
    }
}

#[test]
fn reads_a_text_scale_with_an_optional_percent_sign_from_1_to_600() {
    let cases = [
        ("150", Some(150)),
        ("150%", Some(150)),
        ("+150", Some(150)),
        ("150.7", Some(150)),
        ("600", Some(600)),
        ("1", Some(1)),
        (" 150 ", None),
        ("wide", None),
        ("150x", None),
        ("-150", None),
        ("700", None),
        ("0", None),
    ];
    for (text, expected) in cases {
        assert_eq!(text_scale(text), expected, "{text}");
    }
}

#[test]
fn reads_the_percent_of_a_preferred_width_in_fiftieths() {
    let cases = [
        ("2500", Some(2_500)),
        ("50%", Some(2_500)),
        ("50.5%", Some(2_500)),
        ("2500.7", Some(2_500)),
        ("+2500", Some(2_500)),
        ("0", Some(0)),
        (" 2500 ", None),
        ("half", None),
        ("2500x", None),
        ("-2500", None),
        ("-50%", None),
    ];
    for (text, expected) in cases {
        assert_eq!(fiftieths(text), expected, "{text}");
    }
}

/// The values that a part reader reads from the attributes of one `w:gridSpan` element, with
/// its warnings.
fn read(attributes: &str, read: impl Fn(&mut PartReader) -> Vec<Option<i64>>) -> Reading {
    let xml = format!(r#"<w:gridSpan xmlns:w="{W}" {attributes}/>"#);
    let doc = Document::parse(xml.as_bytes(), &Limits::default()).unwrap();
    let mut reader = PartReader::new(&doc);
    let values = read(&mut reader);
    let warnings = reader.invalid_values();
    (values, warnings)
}

type Reading = (Vec<Option<i64>>, Vec<(String, Option<String>, ReadAs, u32)>);

#[test]
fn counts_a_number_that_does_not_read_or_lies_outside_its_range_as_missing_with_a_warning() {
    let (values, warnings) = read(
        r#"w:val="2.7" w:a="two" w:b="-2" w:c="300" w:look="0a20" w:w="150%" w:s="700" w:p="50%""#,
        |reader| {
            let root = reader.doc.root().unwrap();
            let byte = |reader: &mut PartReader, name| {
                reader.number::<u8>(root, name, NOT_NEGATIVE).map(i64::from)
            };
            vec![
                byte(reader, "val"),
                byte(reader, "a"),
                byte(reader, "b"),
                byte(reader, "c"),
                byte(reader, "d"),
                reader.number(root, "b", super::ANY),
                reader.hex(root, "look", 0..=0xFFFF),
                reader.hex(root, "a", 0..=0xFFFF),
                reader.text_scale(root, "w"),
                reader.text_scale(root, "s"),
                reader.fiftieths(root, "p"),
                reader.fiftieths(root, "b"),
            ]
        },
    );
    assert_eq!(
        values,
        [
            Some(2),
            None,
            None,
            None,
            None,
            Some(-2),
            Some(0x0A20),
            None,
            Some(150),
            None,
            Some(2_500),
            None,
        ]
    );
    let missing = |name: &str, count| {
        (
            "gridSpan".to_owned(),
            Some(name.to_owned()),
            ReadAs::Missing,
            count,
        )
    };
    assert_eq!(
        warnings,
        [
            missing("a", 2),
            missing("b", 2),
            missing("c", 1),
            missing("s", 1)
        ]
    );
}
