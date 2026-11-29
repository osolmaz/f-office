//! Tests of the character sets and their code pages.

use super::{CharacterSet, Decoded, Loss, latin1, tables};

fn decoded(text: &str, loss: Option<Loss>) -> Decoded {
    Decoded {
        text: text.to_owned(),
        loss,
    }
}

/// The values of MS-WMF 2.1.1.5 read as their sets with the code pages of MS-WMF 2.3.3.5;
/// `DEFAULT_CHARSET`, `MAC_CHARSET` and a value that the enumeration does not name read as
/// ANSI.
#[test]
fn reads_each_character_set_with_its_code_page() {
    let sets = [
        (0, CharacterSet::Ansi, 1252),
        (1, CharacterSet::Ansi, 1252),
        (2, CharacterSet::Symbol, 42),
        (77, CharacterSet::Ansi, 1252),
        (3, CharacterSet::Ansi, 1252),
        (0x80, CharacterSet::ShiftJis, 932),
        (0x81, CharacterSet::Hangul, 949),
        (0x82, CharacterSet::Johab, 1361),
        (0x86, CharacterSet::Gb2312, 936),
        (0x88, CharacterSet::ChineseBig5, 950),
        (0xA1, CharacterSet::Greek, 1253),
        (0xA2, CharacterSet::Turkish, 1254),
        (0xA3, CharacterSet::Vietnamese, 1258),
        (0xB1, CharacterSet::Hebrew, 1255),
        (0xB2, CharacterSet::Arabic, 1256),
        (0xBA, CharacterSet::Baltic, 1257),
        (0xCC, CharacterSet::Russian, 1251),
        (0xDE, CharacterSet::Thai, 874),
        (0xEE, CharacterSet::EastEurope, 1250),
        (0xFF, CharacterSet::Oem, 437),
    ];
    for (value, set, code_page) in sets {
        assert_eq!(CharacterSet::of(value), set, "{value:#04x}");
        assert_eq!(set.code_page(), code_page, "{set:?}");
    }
}

/// Each single-byte page reads a byte from 0x80 on by its own table, and the bytes below 0x80
/// as ASCII.
#[test]
fn decodes_each_single_byte_page_by_its_table() {
    let letters = [
        (CharacterSet::Ansi, 0x80, '\u{20AC}'),
        (CharacterSet::Ansi, 0x82, '\u{201A}'),
        (CharacterSet::Oem, 0x80, '\u{00C7}'),
        (CharacterSet::Thai, 0xA1, '\u{0E01}'),
        (CharacterSet::EastEurope, 0xA5, '\u{0104}'),
        (CharacterSet::Russian, 0xC0, '\u{0410}'),
        (CharacterSet::Greek, 0xC1, '\u{0391}'),
        (CharacterSet::Greek, 0xE2, '\u{03B2}'),
        (CharacterSet::Turkish, 0xD0, '\u{011E}'),
        (CharacterSet::Hebrew, 0xE0, '\u{05D0}'),
        (CharacterSet::Arabic, 0xC7, '\u{0627}'),
        (CharacterSet::Baltic, 0xC0, '\u{0104}'),
        (CharacterSet::Vietnamese, 0xD2, '\u{0309}'),
    ];
    for (set, byte, letter) in letters {
        let text = format!("A{letter}");
        assert_eq!(set.decode(&[b'A', byte]), decoded(&text, None), "{set:?}");
    }
}

/// A byte that the page does not define reads as U+FFFD, and the text loses that byte, so that
/// the player warns.
#[test]
fn reads_a_byte_that_its_page_does_not_define_as_the_replacement_character() {
    assert_eq!(
        CharacterSet::Greek.decode(&[0xAA, b'b']),
        decoded("\u{FFFD}b", Some(Loss::ByteNotDefined))
    );
    assert_eq!(
        CharacterSet::Ansi.decode(&[0x81]),
        decoded("\u{FFFD}", Some(Loss::ByteNotDefined))
    );
}

/// A page of one or two bytes for each character reads as code page 1252; its text loses its
/// page only with a byte from 0x80 on, since below it the pages agree, also where code page
/// 1252 does not define the byte.
#[test]
fn reads_a_double_byte_page_as_1252_lossy_from_0x80_on() {
    assert_eq!(CharacterSet::ShiftJis.decode(b"Ab"), decoded("Ab", None));
    assert_eq!(
        CharacterSet::ShiftJis.decode(&[0x82, 0xA0]),
        decoded("\u{201A}\u{00A0}", Some(Loss::PageNotDecoded))
    );
    assert_eq!(
        CharacterSet::ShiftJis.decode(&[0x81]),
        decoded("\u{FFFD}", Some(Loss::PageNotDecoded))
    );
    assert!(CharacterSet::ChineseBig5.is_double_byte());
    assert!(!CharacterSet::Greek.is_double_byte());
}

/// A symbol font's byte reads as the character at U+F000 plus the byte.
#[test]
fn reads_a_symbol_byte_at_f000_and_up() {
    let text = CharacterSet::Symbol.decode(&[0x41, 0xAA]);
    assert_eq!(text, decoded("\u{F041}\u{F0AA}", None));
}

/// A face name reads as Latin-1, so that 0x80 to 0x9F stay the characters of their numbers.
#[test]
fn reads_a_face_name_as_latin1() {
    assert_eq!(latin1(&[b'A', 0x80, 0xE9]), "A\u{80}\u{E9}");
}

/// Each single-byte page holds the 128 characters of the bytes 0x80 to 0xFF, and every page
/// that a character set names, but the symbol and double-byte ones, has a table.
#[test]
fn holds_128_characters_for_each_single_byte_page() {
    assert_eq!(tables::CODE_PAGES.len(), tables::UPPER_HALVES.len());
    for page in tables::UPPER_HALVES {
        assert_eq!(page.chars().count(), 128);
    }
    for value in 0..=u8::MAX {
        let set = CharacterSet::of(value);
        let with_table = set.upper_half().is_some();
        assert_eq!(
            with_table,
            set != CharacterSet::Symbol && !set.is_double_byte()
        );
    }
}
