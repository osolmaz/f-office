//! Embedded OpenType / ODTTF font extraction from `word/fontTable.xml` and its relationships.
//!
//! OOXML documents can embed fonts in `word/fonts/*.odttf` (obfuscated with a 16-byte GUID per
//! ECMA-376 Part 2, 14.2.1) or unobfuscated `.ttf`/`.otf` parts, referenced by `w:embedRegular`,
//! `w:embedBold`, `w:embedItalic`, and `w:embedBoldItalic` elements in `word/fontTable.xml`.

use std::collections::HashSet;

use f_office_fonts::FontDb;
use f_office_opc::Package;
use f_office_warnings::Name;

use crate::params::{MAX_EMBEDDED_FONT_PARTS, ODTTF_KEY_BYTES, ODTTF_XOR_BYTES};
use crate::styles::EmbeddedFontRef;
use crate::warnings::{Reason, Warning, Warnings};
use crate::{Error, parts};

/// Extracts and decodes all valid embedded fonts referenced by `word/fontTable.xml` into a
/// standalone [`FontDb`] tagged with [`f_office_fonts::FaceOrigin::Embedded`].
///
/// Returns `Ok(None)` when the package has no font table part, the document declares no
/// embedded fonts or none of them decode cleanly.
/// Missing, external, malformed, or unreadable embedded font parts emit [`Warning::PartSkipped`]
/// without aborting document open.
pub(crate) fn load(
    package: &Package,
    (font_table_part, refs): (Option<String>, &[EmbeddedFontRef]),
    warnings: &mut Warnings,
) -> Result<Option<FontDb>, Error> {
    let Some(font_table_part) = font_table_part.filter(|_| !refs.is_empty()) else {
        return Ok(None);
    };
    let font_table_part = font_table_part.as_str();
    let relationships = parts::relationships(package, font_table_part, warnings)?;
    let mut db = FontDb::new();
    let mut seen_targets = HashSet::new();
    let mut loaded_parts = 0usize;

    for entry in refs {
        if loaded_parts >= MAX_EMBEDDED_FONT_PARTS {
            break;
        }
        let Some(rel) = relationships.iter().find(|rel| rel.id == entry.rel_id) else {
            warnings.push(Warning::PartSkipped {
                part: Name::new(font_table_part),
                reason: Reason::Unlinked,
            });
            continue;
        };
        if rel.external {
            warnings.push(Warning::PartSkipped {
                part: Name::new(&rel.target),
                reason: Reason::Unlinked,
            });
            continue;
        }
        if !seen_targets.insert((rel.target.clone(), entry.font_key.clone())) {
            continue;
        }
        let bytes = match package.read_part(&rel.target) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => {
                warnings.push(Warning::PartSkipped {
                    part: Name::new(&rel.target),
                    reason: Reason::Missing,
                });
                continue;
            }
            Err(_) => {
                warnings.push(Warning::PartSkipped {
                    part: Name::new(&rel.target),
                    reason: Reason::Unsupported,
                });
                continue;
            }
        };
        let decoded = if let Some(key_str) = entry.font_key.as_deref() {
            let Some(key) = parse_font_key(key_str) else {
                warnings.push(Warning::PartSkipped {
                    part: Name::new(&rel.target),
                    reason: Reason::Unsupported,
                });
                continue;
            };
            let mut decoded = bytes;
            deobfuscate_odttf(&mut decoded, &key);
            decoded
        } else {
            bytes
        };
        match db.add_embedded_font(decoded) {
            Ok(_) => {
                loaded_parts += 1;
            }
            Err(_) => {
                warnings.push(Warning::PartSkipped {
                    part: Name::new(&rel.target),
                    reason: Reason::Unsupported,
                });
            }
        }
    }

    Ok((!db.is_empty()).then_some(db))
}

/// Parses an OOXML `w:fontKey` GUID (such as `{1A889E35-5035-426C-8991-AC4C48147CC6}`) into its
/// 16-byte XOR key in reversed byte order per ECMA-376 Part 2, 14.2.1.
pub(crate) fn parse_font_key(guid: &str) -> Option<[u8; ODTTF_KEY_BYTES]> {
    let trimmed = guid.trim();
    let inner = trimmed
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .unwrap_or(trimmed);
    let mut hex_bytes = [0u8; ODTTF_KEY_BYTES * 2];
    let mut count = 0usize;
    for byte in inner.bytes() {
        if byte == b'-' {
            continue;
        }
        if !byte.is_ascii_hexdigit() {
            return None;
        }
        let slot = hex_bytes.get_mut(count)?;
        *slot = byte;
        count += 1;
    }
    if count != hex_bytes.len() {
        return None;
    }
    let mut key = [0u8; ODTTF_KEY_BYTES];
    // ECMA-376 Part 2 §14.2.1 reverses the 16 GUID bytes before XORing.
    for (slot, pair) in key
        .iter_mut()
        .zip(hex_bytes.as_chunks::<2>().0.iter().rev())
    {
        let pair_str = std::str::from_utf8(pair).ok()?;
        *slot = u8::try_from(crate::numbers::hex(pair_str)?).ok()?;
    }
    Some(key)
}

/// XORs the first 32 bytes (or fewer for shorter buffers) of an ODTTF stream in place with the
/// reversed 16-byte GUID key repeated twice (ECMA-376 Part 2, 14.2.1).
pub(crate) fn deobfuscate_odttf(bytes: &mut [u8], key: &[u8; ODTTF_KEY_BYTES]) {
    for (byte, &mask) in bytes
        .iter_mut()
        .take(ODTTF_XOR_BYTES)
        .zip(key.iter().cycle())
    {
        *byte ^= mask;
    }
}

#[cfg(test)]
mod tests {
    use super::{deobfuscate_odttf, load, parse_font_key};
    use crate::styles::EmbeddedFontRef;
    use crate::warnings::{Reason, Warning, Warnings};
    use f_office_fonts::{FaceOrigin, FamilyName};
    use f_office_opc::testing::Builder;
    use f_office_opc::{Limits, Package};

    const CARLITO: &[u8] = include_bytes!(concat!(
        env!(
            "F_OFFICE_UNIT_TEST_FONTS",
            "set F_OFFICE_UNIT_TEST_FONTS to the folder of the test fonts, which holds Carlito-Regular.ttf"
        ),
        "/Carlito-Regular.ttf"
    ));

    #[test]
    fn parses_font_key_and_reverses_guid_bytes() {
        let key = parse_font_key("{1A889E35-5035-426C-8991-AC4C48147CC6}").unwrap();
        assert_eq!(
            key,
            [
                0xC6, 0x7C, 0x14, 0x48, 0x4C, 0xAC, 0x91, 0x89, 0x6C, 0x42, 0x35, 0x50, 0x35, 0x9E,
                0x88, 0x1A,
            ]
        );
        // Unbraced lowercase works identically.
        assert_eq!(
            parse_font_key("1a889e35-5035-426c-8991-ac4c48147cc6"),
            Some(key)
        );
        assert_eq!(parse_font_key("not-a-guid"), None);
        assert_eq!(
            parse_font_key("{1A889E35-5035-426C-8991-AC4C48147CC}"),
            None
        );
    }

    #[test]
    fn deobfuscates_only_first_32_bytes_reversibly() {
        let key = parse_font_key("{1A889E35-5035-426C-8991-AC4C48147CC6}").unwrap();
        let mut obfuscated = CARLITO.to_vec();
        deobfuscate_odttf(&mut obfuscated, &key);
        assert_ne!(&obfuscated[..32], &CARLITO[..32]);
        assert_eq!(&obfuscated[32..], &CARLITO[32..]);

        deobfuscate_odttf(&mut obfuscated, &key);
        assert_eq!(obfuscated.as_slice(), CARLITO);
    }

    #[test]
    fn loads_obfuscated_odttf_and_warns_on_missing_or_malformed_entries() {
        let guid = "{1A889E35-5035-426C-8991-AC4C48147CC6}";
        let key = parse_font_key(guid).unwrap();
        let mut obfuscated = CARLITO.to_vec();
        deobfuscate_odttf(&mut obfuscated, &key);

        let zip = Builder::default()
            .relationship("", "rMain", "officeDocument", "word/document.xml")
            .part("word/document.xml", b"<w:document/>")
            .relationship("word/fontTable.xml", "rOk", "font", "fonts/font1.odttf")
            .part("word/fonts/font1.odttf", obfuscated)
            .relationship("word/fontTable.xml", "rMiss", "font", "fonts/missing.odttf")
            .relationship("word/fontTable.xml", "rBad", "font", "fonts/bad.odttf")
            .part("word/fonts/bad.odttf", b"not a font")
            .zip()
            .unwrap();
        let package = Package::open(&zip, &Limits::default()).unwrap();

        let refs = vec![
            EmbeddedFontRef {
                rel_id: "rOk".to_owned(),
                font_key: Some(guid.to_owned()),
            },
            EmbeddedFontRef {
                rel_id: "rMiss".to_owned(),
                font_key: Some(guid.to_owned()),
            },
            EmbeddedFontRef {
                rel_id: "rBad".to_owned(),
                font_key: Some("invalid-guid".to_owned()),
            },
        ];
        let mut warnings = Warnings::new();
        let db = load(
            &package,
            (Some("word/fontTable.xml".to_owned()), &refs),
            &mut warnings,
        )
        .unwrap()
        .expect("valid odttf should load");
        let id = db
            .query(&FamilyName::from_static("Carlito"), false, false)
            .expect("Carlito should be indexed");
        assert_eq!(db.origin(id), Some(FaceOrigin::Embedded));

        let skipped: Vec<_> = warnings
            .into_iter()
            .filter_map(|(w, _)| match w {
                Warning::PartSkipped { part, reason } => Some((part.to_string(), reason)),
                _ => None,
            })
            .collect();
        assert!(skipped.contains(&("word/fonts/missing.odttf".to_owned(), Reason::Missing)));
        assert!(skipped.contains(&("word/fonts/bad.odttf".to_owned(), Reason::Unsupported)));
    }
}
