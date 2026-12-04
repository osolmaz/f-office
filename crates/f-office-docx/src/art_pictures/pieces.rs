//! The border pieces: the masks of the pieces of a page border's side of a style such as `wave`,
//! which a target draws as a row of small pictures of the side's color with a mask of one bit a
//! pixel. The caller adds them beside the fonts with the art pictures, in a text form of their
//! own:
//!
//! ```text
//! f-office border pieces 1
//! style <wave|doubleWave|dashDotStroked> <band in device dots>
//! mask <across|down> <start> <length> <columns> <rows> <bits>
//! ```
//!
//! A `mask` line gives the mask of a piece of the last `style` line's style and band: of a side
//! that runs across the page (top and bottom) or down it (left and right), whose start lies
//! `start` device dots past a whole number of full pieces from the page's left or top edge, and
//! which is `length` device dots long. The mask is `columns` × `rows` pixels, and `bits` is one
//! bit for each pixel, row by row from the top left, eight to a byte from the highest bit, the
//! last byte filled with clear bits, each byte as two hexadecimal digits: a set bit is inked.

use std::collections::BTreeMap;

use super::{ART_PICTURES_SIZE_LIMIT, ArtPicturesError, ArtPicturesFault};
use crate::params::HEX_RADIX;
use crate::props::PieceStyle;

/// The first line of the form.
pub(super) const HEADER: &str = "f-office border pieces 1";

/// What chooses the mask of a piece: the side's style and band in device dots, whether the side
/// runs across the page, and the piece's start modulo the length of a full piece and its length,
/// in device dots.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct PieceKey {
    /// The style of the side.
    pub style: PieceStyle,
    /// The band of the side across it.
    pub band: i64,
    /// Whether the side runs across the page, as the top and the bottom sides do.
    pub across: bool,
    /// The piece's start along the side, past a whole number of full pieces from the page's
    /// left or top edge.
    pub start: i64,
    /// The piece's length along the side.
    pub length: i64,
}

/// The mask of a piece: its size in pixels and one bit for each pixel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PieceMask {
    /// The pixels across the picture.
    columns: u32,
    /// The pixels down the picture.
    rows: u32,
    /// The bits, row by row from the top left, eight to a byte from the highest bit.
    bits: Vec<u8>,
}

impl PieceMask {
    /// The size of the mask in pixels, across and down.
    pub(crate) const fn size(&self) -> (u32, u32) {
        (self.columns, self.rows)
    }

    /// Whether each pixel is inked, row by row from the top left.
    pub(crate) fn inked(&self) -> Vec<bool> {
        let count = u64::from(self.columns) * u64::from(self.rows);
        let byte_bits = u64::from(u8::BITS);
        (0..count)
            .map(|at| {
                let byte = usize::try_from(at / byte_bits)
                    .ok()
                    .and_then(|at| self.bits.get(at));
                let bit = u32::try_from(at % byte_bits).unwrap_or(u8::BITS);
                // The first pixel is the byte's highest bit.
                byte.and_then(|byte| byte.checked_shl(bit))
                    .is_some_and(|shifted| shifted.leading_zeros() == 0)
            })
            .collect()
    }
}

/// Whether `text` is a file of border pieces, by its first line.
pub(super) fn is_pieces(text: &str) -> bool {
    text.lines()
        .next()
        .is_some_and(|line| line.trim_end() == HEADER)
}

/// The masks of a file of border pieces, `text`, by their keys, in the order of the file.
pub(super) fn read(text: &str) -> Result<BTreeMap<PieceKey, PieceMask>, ArtPicturesError> {
    let mut style = None;
    let mut masks = BTreeMap::new();
    for (index, line) in text.lines().enumerate().skip(1) {
        let fault = |fault| ArtPicturesError {
            line: index + 1,
            fault,
        };
        let mut words = line.split_ascii_whitespace();
        match words.next() {
            None => {}
            Some("style") => {
                style = Some(read_style(&mut words).ok_or(fault(ArtPicturesFault::Style))?);
            }
            Some("mask") => {
                let (key, mask) = style
                    .and_then(|style| read_mask(style, &mut words))
                    .ok_or(fault(ArtPicturesFault::Mask))?;
                masks.insert(key, mask);
            }
            Some(_) => return Err(fault(ArtPicturesFault::Unknown)),
        }
    }
    Ok(masks)
}

/// The style and the band of a `style` line's words after its kind, the band a whole number of
/// device dots from 1 to [`ART_PICTURES_SIZE_LIMIT`].
fn read_style<'a>(words: &mut impl Iterator<Item = &'a str>) -> Option<(PieceStyle, i64)> {
    let style = PieceStyle::of_name(words.next()?)?;
    let band = small(words.next()?).filter(|&band| band > 0)?;
    words.next().is_none().then_some((style, band))
}

/// The key and the mask of a `mask` line's words after its kind, of the style and the band
/// `style`: a length of at least one dot, and a mask of at least one pixel with as many bytes of
/// bits as its pixels need.
fn read_mask<'a>(
    (style, band): (PieceStyle, i64),
    words: &mut impl Iterator<Item = &'a str>,
) -> Option<(PieceKey, PieceMask)> {
    let across = match words.next()? {
        "across" => true,
        "down" => false,
        _ => return None,
    };
    let [start, length, columns, rows] = [(); 4].map(|()| words.next().and_then(small));
    let (start, length) = (start?, length.filter(|&length| length > 0)?);
    let (columns, rows) = (u32::try_from(columns?).ok()?, u32::try_from(rows?).ok()?);
    let bits = hex_bytes(words.next()?)?;
    let count = u64::from(columns) * u64::from(rows);
    let fits = columns > 0
        && rows > 0
        && u64::try_from(bits.len()).ok()? == count.div_ceil(u64::from(u8::BITS));
    (fits && words.next().is_none()).then_some((
        PieceKey {
            style,
            band,
            across,
            start,
            length,
        },
        PieceMask {
            columns,
            rows,
            bits,
        },
    ))
}

/// A whole number from 0 to [`ART_PICTURES_SIZE_LIMIT`].
fn small(word: &str) -> Option<i64> {
    word.parse::<u32>()
        .ok()
        .filter(|&value| value <= ART_PICTURES_SIZE_LIMIT)
        .map(i64::from)
}

/// The bytes of `text`, two hexadecimal digits each.
fn hex_bytes(text: &str) -> Option<Vec<u8>> {
    let digits = text.as_bytes();
    if !digits.len().is_multiple_of(2) || !digits.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    digits
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, HEX_RADIX).ok())
        .collect()
}
