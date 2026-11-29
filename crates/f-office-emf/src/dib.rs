//! Device-independent bitmaps of records as BMP files.
//!
//! A bitmap record holds the header and the pixel bits of a DIB (MS-WMF 2.2.2.9): a
//! `BitmapCoreHeader` of 12 bytes, with 16-bit sizes and colors of 3 bytes, or a
//! `BitmapInfoHeader` of 40 bytes or a later header that extends it, with colors of 4 bytes and
//! the color masks that its compression needs. A BMP file is the same two parts after a 14-byte
//! file header, so the bitmap becomes an image item in the BMP format, which the output crates
//! decode.

use crate::codes;

/// The size of a `BitmapCoreHeader`.
const CORE_HEADER: u32 = 12;

/// The size of a `BitmapInfoHeader`, and the least size of the headers that extend it.
const INFO_HEADER: u32 = 40;

/// The compression of a `BitmapInfoHeader` whose bits four color masks read: red, green, blue
/// and alpha, after the header (the Windows `BITMAPINFOHEADER`).
const BI_ALPHABITFIELDS: u32 = 6;

/// What the header of a DIB says of its bitmap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Header {
    /// The width in pixels.
    pub(crate) width: i32,
    /// The signed height in pixels: a positive height counts the rows from the bottom up.
    pub(crate) height: i32,
    /// The entries of the color table.
    pub(crate) colors: u32,
    /// The bytes of the header, its color table and its color masks.
    pub(crate) len: usize,
}

/// The fields of a header that give the size of its bitmap and of its color table and masks.
struct Fields {
    /// The width in pixels.
    width: i32,
    /// The signed height in pixels.
    height: i32,
    /// The bits of a pixel.
    bits: u32,
    /// The colors that the header counts, or 0.
    used: u32,
    /// The bytes of a color.
    entry: u32,
    /// The bytes of the color masks after the header.
    masks: u32,
}

/// The little-endian unsigned field of `len` bytes at `at` in `dib`.
fn field(dib: &[u8], at: usize, len: usize) -> Option<u32> {
    let bytes = dib.get(at..at.checked_add(len)?)?;
    Some(
        bytes
            .iter()
            .rev()
            .fold(0, |value, byte| value << 8 | u32::from(*byte)),
    )
}

/// The little-endian signed 32-bit field at `at` in `dib`.
fn signed(dib: &[u8], at: usize) -> Option<i32> {
    Some(i32::from_le_bytes(
        dib.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}

/// The fields of a `BitmapCoreHeader`: 16-bit sizes and bit count, and colors of 3 bytes.
fn core(dib: &[u8]) -> Option<Fields> {
    Some(Fields {
        width: i32::try_from(field(dib, 4, 2)?).ok()?,
        height: i32::try_from(field(dib, 6, 2)?).ok()?,
        bits: field(dib, 10, 2)?,
        used: 0,
        entry: 3,
        masks: 0,
    })
}

/// The fields of a `BitmapInfoHeader` of `size` bytes or of a later header that extends it:
/// colors of 4 bytes, and the masks that only an info header keeps after it, since a later
/// header holds them.
fn info(dib: &[u8], size: u32) -> Option<Fields> {
    let masks = match field(dib, 16, 4)? {
        codes::BI_BITFIELDS if size == INFO_HEADER => 12,
        BI_ALPHABITFIELDS if size == INFO_HEADER => 16,
        _ => 0,
    };
    Some(Fields {
        width: signed(dib, 4)?,
        height: signed(dib, 8)?,
        bits: field(dib, 14, 2)?,
        used: field(dib, 32, 4)?,
        entry: 4,
        masks,
    })
}

impl Header {
    /// Reads the header at the start of `dib`: `None` for a header of another size than a core
    /// header or an info header and the headers that extend it, or one whose fields are not all
    /// there.
    pub(crate) fn read(dib: &[u8]) -> Option<Self> {
        let size = field(dib, 0, 4)?;
        let fields = match size {
            CORE_HEADER => core(dib)?,
            INFO_HEADER.. => info(dib, size)?,
            _ => return None,
        };
        // A bit count of 0, a JPEG or PNG bitmap, and one above 8 have no table unless the
        // header counts its colors.
        let colors = match (fields.used, fields.bits) {
            (0, bits @ 1..=8) => 1 << bits,
            (used, _) => used,
        };
        let len = size
            .checked_add(colors.checked_mul(fields.entry)?)?
            .checked_add(fields.masks)?;
        Some(Self {
            width: fields.width,
            height: fields.height,
            colors,
            len: usize::try_from(len).ok()?,
        })
    }
}

/// The BMP file of a bitmap header and its bits.
pub(crate) fn bmp(info: &[u8], bits: &[u8]) -> Option<Vec<u8>> {
    let offset = u32::try_from(14usize.checked_add(info.len())?).ok()?;
    let size = offset.checked_add(u32::try_from(bits.len()).ok()?)?;
    let mut file = Vec::with_capacity(usize::try_from(size).ok()?);
    file.extend_from_slice(b"BM");
    file.extend_from_slice(&size.to_le_bytes());
    file.extend_from_slice(&[0; 4]);
    file.extend_from_slice(&offset.to_le_bytes());
    file.extend_from_slice(info);
    file.extend_from_slice(bits);
    Some(file)
}

/// The size of a `BitmapV4Header`, the first header that holds an alpha mask.
const V4_HEADER: u32 = 108;

/// The color masks of 32-bit pixels in the order blue, green, red and a fourth byte: red,
/// green, blue and alpha.
const MASKS: [u32; 4] = [0x00FF_0000, 0x0000_FF00, 0x0000_00FF, 0xFF00_0000];

/// The color space `LCS_sRGB` of a `BitmapV4Header`.
const LCS_SRGB: u32 = 0x7352_4742;

/// The BMP file of a 32-bit bitmap whose pixels hold their alpha in the fourth byte and colors
/// premultiplied by it: the pixels with straight colors and the same alpha. `None` for another
/// bitmap than one of 32 bits without compression or with the masks of blue, green and red in
/// their bytes, and for bits that are too few.
pub(crate) fn blended(info: &[u8], bits: &[u8]) -> Option<Vec<u8>> {
    let header = Header::read(info)?;
    if !plain_32_bits(info)? {
        return None;
    }
    let pixels = usize::try_from(header.width)
        .ok()?
        .checked_mul(usize::try_from(header.height.unsigned_abs()).ok()?)?;
    let straight: Vec<u8> = bits
        .get(..pixels.checked_mul(4)?)?
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|&[blue, green, red, alpha]| {
            [blue, green, red]
                .map(|value| straight(value, alpha))
                .into_iter()
                .chain([alpha])
        })
        .collect();
    with_alpha(header.width, header.height, &straight)
}

/// The BMP file of `width` by `height` pixels of blue, green, red and a straight alpha (a
/// negative height counts the rows from the top down), with a `BitmapV4Header` that holds the
/// alpha mask; `None` for too many pixels.
pub(crate) fn with_alpha(width: i32, height: i32, pixels: &[u8]) -> Option<Vec<u8>> {
    let mut v4 = Vec::with_capacity(usize::try_from(V4_HEADER).ok()?);
    v4.extend_from_slice(&V4_HEADER.to_le_bytes());
    v4.extend_from_slice(&width.to_le_bytes());
    v4.extend_from_slice(&height.to_le_bytes());
    v4.extend_from_slice(&1_u16.to_le_bytes());
    v4.extend_from_slice(&32_u16.to_le_bytes());
    v4.extend_from_slice(&codes::BI_BITFIELDS.to_le_bytes());
    v4.extend_from_slice(&u32::try_from(pixels.len()).ok()?.to_le_bytes());
    v4.extend_from_slice(&[0; 16]);
    for mask in MASKS {
        v4.extend_from_slice(&mask.to_le_bytes());
    }
    v4.extend_from_slice(&LCS_SRGB.to_le_bytes());
    v4.resize(usize::try_from(V4_HEADER).ok()?, 0);
    bmp(&v4, pixels)
}

/// Whether the header `info` holds a bitmap of 32 bits without compression or with the masks
/// of blue, green and red in their bytes; `None` when its fields do not read.
fn plain_32_bits(info: &[u8]) -> Option<bool> {
    let masks = (0..3)
        .map(|index| field(info, 40 + 4 * index, 4))
        .collect::<Option<Vec<_>>>();
    let plain = match field(info, 16, 4)? {
        codes::BI_RGB => true,
        codes::BI_BITFIELDS => masks.as_deref() == Some(&MASKS[..3]),
        _ => false,
    };
    Some(field(info, 14, 2)? == 32 && plain)
}

/// The straight value of a color `value` premultiplied by `alpha`: 0 for a clear pixel.
fn straight(value: u8, alpha: u8) -> u8 {
    match u32::from(alpha) {
        0 => 0,
        alpha => {
            let straight = (u32::from(value) * 255 + alpha / 2) / alpha;
            u8::try_from(straight.min(255)).unwrap_or(u8::MAX)
        }
    }
}

/// A DIB that holds its header and its bits in one block, as WMF records do, split into the
/// two: the header, its color table and its color masks, and then the bits.
pub(crate) fn split(dib: &[u8]) -> Option<(&[u8], &[u8])> {
    dib.split_at_checked(Header::read(dib)?.len)
}

mod pixels;

pub(crate) use pixels::{Pixels, pixels};

#[cfg(test)]
mod tests;
