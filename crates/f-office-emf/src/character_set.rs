//! The character set of a WMF font and the code page that decodes its 8-bit text.
//!
//! MS-WMF 2.3.3.5 (`META_EXTTEXTOUT`, String) names the code page of each character set of
//! MS-WMF 2.1.1.5. Each single-byte page is a string of the characters of the bytes 0x80 to
//! 0xFF, from the code page tables that Microsoft published through the Unicode Consortium
//! (`MAPPINGS/VENDORS/MICSFT`), which a generator writes into `tables.rs`;
//! every page reads the bytes below 0x80 as ASCII.

use crate::codes;

mod tables;

/// The character of a byte that its code page does not define.
const REPLACEMENT: char = '\u{FFFD}';

/// The character set of a font (`lfCharSet`), read once, which names the code page of its
/// 8-bit text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CharacterSet {
    /// `ANSI_CHARSET`, and also `DEFAULT_CHARSET`, `MAC_CHARSET` and a value that MS-WMF does
    /// not name: code page 1252.
    Ansi,
    /// `SYMBOL_CHARSET`: each byte names the character at U+F000 plus the byte, where a symbol
    /// font maps its glyphs.
    Symbol,
    /// `OEM_CHARSET`: code page 437.
    Oem,
    /// `SHIFTJIS_CHARSET`: code page 932, of one or two bytes for each character.
    ShiftJis,
    /// `HANGUL_CHARSET`: code page 949, of one or two bytes for each character.
    Hangul,
    /// `JOHAB_CHARSET`: code page 1361, of one or two bytes for each character.
    Johab,
    /// `GB2312_CHARSET`: code page 936, of one or two bytes for each character.
    Gb2312,
    /// `CHINESEBIG5_CHARSET`: code page 950, of one or two bytes for each character.
    ChineseBig5,
    /// `HEBREW_CHARSET`: code page 1255.
    Hebrew,
    /// `ARABIC_CHARSET`: code page 1256.
    Arabic,
    /// `GREEK_CHARSET`: code page 1253.
    Greek,
    /// `TURKISH_CHARSET`: code page 1254.
    Turkish,
    /// `BALTIC_CHARSET`: code page 1257.
    Baltic,
    /// `EASTEUROPE_CHARSET`: code page 1250.
    EastEurope,
    /// `RUSSIAN_CHARSET`: code page 1251.
    Russian,
    /// `THAI_CHARSET`: code page 874.
    Thai,
    /// `VIETNAMESE_CHARSET`: code page 1258.
    Vietnamese,
}

/// 8-bit text in the code page of its character set, and how a byte did not read as that code
/// page asks, if one did not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Decoded {
    /// The text.
    pub(crate) text: String,
    /// How a byte did not read, or `None` when every byte read as its page asks.
    pub(crate) loss: Option<Loss>,
}

/// How a byte of a text did not read as its code page asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Loss {
    /// A byte that a single-byte page does not define, which reads as U+FFFD.
    ByteNotDefined,
    /// A byte from 0x80 on in a page of one or two bytes for each character, which the player
    /// does not decode and reads as in code page 1252.
    PageNotDecoded,
}

impl CharacterSet {
    /// The character set of an `lfCharSet` value.
    pub(crate) const fn of(value: u8) -> Self {
        match value {
            codes::SYMBOL_CHARSET => Self::Symbol,
            codes::OEM_CHARSET => Self::Oem,
            codes::SHIFTJIS_CHARSET => Self::ShiftJis,
            codes::HANGUL_CHARSET => Self::Hangul,
            codes::JOHAB_CHARSET => Self::Johab,
            codes::GB2312_CHARSET => Self::Gb2312,
            codes::CHINESEBIG5_CHARSET => Self::ChineseBig5,
            codes::HEBREW_CHARSET => Self::Hebrew,
            codes::ARABIC_CHARSET => Self::Arabic,
            codes::GREEK_CHARSET => Self::Greek,
            codes::TURKISH_CHARSET => Self::Turkish,
            codes::BALTIC_CHARSET => Self::Baltic,
            codes::EASTEUROPE_CHARSET => Self::EastEurope,
            codes::RUSSIAN_CHARSET => Self::Russian,
            codes::THAI_CHARSET => Self::Thai,
            codes::VIETNAMESE_CHARSET => Self::Vietnamese,
            _ => Self::Ansi,
        }
    }

    /// Whether MS-WMF names the `lfCharSet` value: a value that it does not name reads as
    /// ANSI with a warning on its font.
    pub(crate) const fn names(value: u8) -> bool {
        matches!(
            value,
            codes::ANSI_CHARSET | codes::DEFAULT_CHARSET | codes::MAC_CHARSET
        ) || !matches!(Self::of(value), Self::Ansi)
    }

    /// The number of the code page that MS-WMF 2.3.3.5 gives the set.
    pub(crate) const fn code_page(self) -> u16 {
        match self {
            Self::Ansi => 1252,
            Self::Symbol => 42,
            Self::Oem => 437,
            Self::ShiftJis => 932,
            Self::Hangul => 949,
            Self::Johab => 1361,
            Self::Gb2312 => 936,
            Self::ChineseBig5 => 950,
            Self::Hebrew => 1255,
            Self::Arabic => 1256,
            Self::Greek => 1253,
            Self::Turkish => 1254,
            Self::Baltic => 1257,
            Self::EastEurope => 1250,
            Self::Russian => 1251,
            Self::Thai => 874,
            Self::Vietnamese => 1258,
        }
    }

    /// The 128 characters of the bytes 0x80 to 0xFF in the set's code page, with U+FFFD for a
    /// byte that the page does not define, or `None` for the symbol set and for a page of one
    /// or two bytes for each character, whose code pages have no table.
    fn upper_half(self) -> Option<&'static str> {
        let code_page = self.code_page();
        let at = tables::CODE_PAGES
            .iter()
            .position(|page| *page == code_page)?;
        tables::UPPER_HALVES.get(at).copied()
    }

    /// Whether the set's code page has one or two bytes for each character.
    const fn is_double_byte(self) -> bool {
        matches!(
            self,
            Self::ShiftJis | Self::Hangul | Self::Johab | Self::Gb2312 | Self::ChineseBig5
        )
    }

    /// The text of 8-bit bytes in the set's code page. A page of one or two bytes for each
    /// character reads as code page 1252, and its text loses [`Loss::PageNotDecoded`] when a
    /// byte is at or above 0x80, where the two pages part.
    pub(crate) fn decode(self, bytes: &[u8]) -> Decoded {
        if self == Self::Symbol {
            let text = bytes.iter().map(|byte| symbol(*byte)).collect();
            return Decoded { text, loss: None };
        }
        let page = self.upper_half().or_else(|| Self::Ansi.upper_half());
        let upper: Vec<char> = page.unwrap_or_default().chars().collect();
        let mut loss = None;
        let text = bytes
            .iter()
            .map(|byte| match byte.checked_sub(0x80) {
                None => char::from(*byte),
                Some(index) => {
                    let character = upper.get(usize::from(index)).copied();
                    let character = character.unwrap_or(REPLACEMENT);
                    if self.is_double_byte() {
                        loss = Some(Loss::PageNotDecoded);
                    } else if character == REPLACEMENT {
                        loss = Some(Loss::ByteNotDefined);
                    }
                    character
                }
            })
            .collect();
        Decoded { text, loss }
    }
}

/// The character of a byte of a symbol font: U+F000 plus the byte.
fn symbol(byte: u8) -> char {
    char::from_u32(0xF000 + u32::from(byte)).unwrap_or(REPLACEMENT)
}

/// A face name of 8-bit bytes, which MS-WMF 2.2.1.2 (Font Object) gives as Latin-1: each byte
/// is the character of the same number.
pub(crate) fn latin1(bytes: &[u8]) -> String {
    bytes.iter().copied().map(char::from).collect()
}

#[cfg(test)]
mod tests;
