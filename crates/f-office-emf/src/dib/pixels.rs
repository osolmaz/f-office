//! The colors of a DIB's pixels, for the raster operations that combine a bitmap bit by bit
//! with what lies under it.

use f_office_paint::Rgb;

use super::{BI_ALPHABITFIELDS, CORE_HEADER, Header, INFO_HEADER, field};
use crate::codes;
use crate::geometry::Part;

/// The colors of a bitmap's pixels, the rows from the top down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Pixels {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) colors: Vec<Rgb>,
}

impl Pixels {
    /// The color under the middle of the cell `(x, y)` of a grid of `columns` by `rows` cells
    /// over the whole bitmap.
    pub(crate) fn sample(&self, (x, y): (usize, usize), (columns, rows): (usize, usize)) -> Rgb {
        let column = (x * self.width / columns.max(1)).min(self.width.saturating_sub(1));
        let row = (y * self.height / rows.max(1)).min(self.height.saturating_sub(1));
        self.colors
            .get(row * self.width + column)
            .copied()
            .unwrap_or(Rgb { r: 0, g: 0, b: 0 })
    }

    /// The part `part` of the pixels, its rows counted from the top; `None` for a part that
    /// does not lie inside them or holds no pixel.
    pub(crate) fn part(&self, part: Part) -> Option<Self> {
        let [x, y, width, height] =
            [part.x, part.y, part.width, part.height].map(|value| usize::try_from(value).ok());
        let (x, y, width, height) = (x?, y?, width?, height?);
        if width == 0 || height == 0 || x + width > self.width || y + height > self.height {
            return None;
        }
        let rows = (y..y + height)
            .map(|row| {
                let start = row * self.width + x;
                self.colors.get(start..start + width)
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            width,
            height,
            colors: rows.concat(),
        })
    }
}

/// How the bits of a pixel give its color.
enum Format<'a> {
    /// An index into a color table whose entries take `entry` bytes, blue first.
    Indexed { table: &'a [u8], entry: usize },
    /// Three color masks of red, green and blue.
    Masks([u32; 3]),
}

/// The masks of 16-bit pixels without compression: five bits each of red, green and blue.
const MASKS_555: [u32; 3] = [0x7C00, 0x03E0, 0x001F];
/// The masks of 24-bit and 32-bit pixels without compression.
const MASKS_888: [u32; 3] = [0x00FF_0000, 0x0000_FF00, 0x0000_00FF];

/// The colors of the bitmap of the header `info` (with its color table and masks) and the bits
/// `bits`; `None` for a compressed bitmap, a bit count that no format gives, and bits that are
/// too few.
pub(crate) fn pixels(info: &[u8], bits: &[u8]) -> Option<Pixels> {
    let header = Header::read(info)?;
    let size = field(info, 0, 4)?;
    let core = size == CORE_HEADER;
    let (count, compression) = if core {
        (field(info, 10, 2)?, codes::BI_RGB)
    } else {
        (field(info, 14, 2)?, field(info, 16, 4)?)
    };
    let format = format(info, size, count, compression, core)?;
    let width = usize::try_from(header.width).ok()?;
    let count = usize::try_from(count).ok()?;
    let lines = lines(bits, header.height, width.checked_mul(count)?)?;
    let colors = lines
        .iter()
        .flat_map(|line| (0..width).map(move |column| (*line, column)))
        .map(|(line, column)| color(line, column, count, &format))
        .collect();
    Some(Pixels {
        width,
        height: lines.len(),
        colors,
    })
}

/// The rows of `bits` of `row_bits` bits each, padded to 4 bytes, from the top down: as many
/// rows as `height` says, from the bottom up when it is positive; `None` for bits that are too
/// few.
fn lines(bits: &[u8], height: i32, row_bits: usize) -> Option<Vec<&[u8]>> {
    let stride = row_bits.checked_add(31)? / 32 * 4;
    let rows = usize::try_from(height.unsigned_abs()).ok()?;
    if stride == 0 || bits.len() < stride.checked_mul(rows)? {
        return None;
    }
    let mut lines: Vec<&[u8]> = bits.chunks_exact(stride).take(rows).collect();
    if height > 0 {
        lines.reverse();
    }
    Some(lines)
}

/// How the pixels of a header of `size` bytes with `count` bits and `compression` give their
/// colors; `None` for another compression or bit count.
fn format(info: &[u8], size: u32, count: u32, compression: u32, core: bool) -> Option<Format<'_>> {
    let masks = |at: usize| -> Option<[u32; 3]> {
        Some([
            field(info, at, 4)?,
            field(info, at + 4, 4)?,
            field(info, at + 8, 4)?,
        ])
    };
    match (count, compression) {
        (1 | 4 | 8, codes::BI_RGB) => {
            let entry = if core { 3 } else { 4 };
            let start = usize::try_from(size).ok()?;
            Some(Format::Indexed {
                table: info.get(start..)?,
                entry,
            })
        }
        (16, codes::BI_RGB) => Some(Format::Masks(MASKS_555)),
        (24 | 32, codes::BI_RGB) => Some(Format::Masks(MASKS_888)),
        (16 | 32, codes::BI_BITFIELDS | BI_ALPHABITFIELDS) => {
            let at = usize::try_from(INFO_HEADER).ok()?;
            Some(Format::Masks(masks(at)?))
        }
        _ => None,
    }
}

/// The color of the pixel `column` of the row `line` of `count`-bit pixels.
fn color(line: &[u8], column: usize, count: usize, format: &Format<'_>) -> Rgb {
    let bit = column * count;
    let value = match count {
        1 | 4 | 8 => {
            let byte = u32::from(line.get(bit / 8).copied().unwrap_or(0));
            let shift = 8 - count - bit % 8;
            byte >> shift & ((1 << count) - 1)
        }
        _ => line
            .get(bit / 8..(bit + count) / 8)
            .unwrap_or(&[])
            .iter()
            .rev()
            .fold(0, |value, byte| value << 8 | u32::from(*byte)),
    };
    match format {
        Format::Indexed { table, entry } => {
            let at = usize::try_from(value)
                .unwrap_or(usize::MAX)
                .saturating_mul(*entry);
            match table.get(at..at.saturating_add(3)) {
                Some(&[b, g, r]) => Rgb { r, g, b },
                _ => Rgb { r: 0, g: 0, b: 0 },
            }
        }
        Format::Masks([red, green, blue]) => Rgb {
            r: channel(value, *red),
            g: channel(value, *green),
            b: channel(value, *blue),
        },
    }
}

/// The 8-bit value of the bits of `mask` in `value`, scaled from the mask's width.
fn channel(value: u32, mask: u32) -> u8 {
    if mask == 0 {
        return 0;
    }
    let shifted = (value & mask) >> mask.trailing_zeros();
    let top = mask >> mask.trailing_zeros();
    u8::try_from((u64::from(shifted) * 255 + u64::from(top) / 2) / u64::from(top))
        .unwrap_or(u8::MAX)
}

#[cfg(test)]
mod tests;
