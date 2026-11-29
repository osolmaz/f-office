//! Reading the little-endian fields of a record.

use f_office_paint::Rgb;

use crate::RecordType;
use crate::codes;
use crate::command::Bitmap;
use crate::geometry::{Point, Rectangle, Size};

/// One record: its type and its bytes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Record<'a> {
    /// The record's type in the numbering of its format.
    pub(crate) record_type: RecordType,
    /// The whole record, with its type and size, which the offsets inside records count from.
    pub(crate) bytes: &'a [u8],
}

impl<'a> Record<'a> {
    /// The number of the record's type, which the players compare with the codes of its format.
    pub(crate) fn kind(&self) -> u32 {
        match self.record_type {
            RecordType::Emf(kind) => kind,
            RecordType::Wmf(function) => u32::from(function),
        }
    }

    /// The unsigned 32-bit field at a byte offset from the start of the record.
    pub(crate) fn u32(&self, offset: usize) -> Option<u32> {
        let field = self.bytes.get(offset..offset.checked_add(4)?)?;
        Some(u32::from_le_bytes(field.try_into().ok()?))
    }

    /// The signed 32-bit field at a byte offset.
    pub(crate) fn i32(&self, offset: usize) -> Option<i32> {
        let field = self.bytes.get(offset..offset.checked_add(4)?)?;
        Some(i32::from_le_bytes(field.try_into().ok()?))
    }

    /// The unsigned 16-bit field at a byte offset.
    pub(crate) fn u16(&self, offset: usize) -> Option<u16> {
        let field = self.bytes.get(offset..offset.checked_add(2)?)?;
        Some(u16::from_le_bytes(field.try_into().ok()?))
    }

    /// The signed 16-bit field at a byte offset.
    pub(crate) fn i16(&self, offset: usize) -> Option<i16> {
        let field = self.bytes.get(offset..offset.checked_add(2)?)?;
        Some(i16::from_le_bytes(field.try_into().ok()?))
    }

    /// The 32-bit float at a byte offset.
    pub(crate) fn f32(&self, offset: usize) -> Option<f32> {
        self.u32(offset).map(f32::from_bits)
    }

    /// The byte at an offset.
    pub(crate) fn u8(&self, offset: usize) -> Option<u8> {
        self.bytes.get(offset).copied()
    }

    /// The bytes of `len` from an offset, an offset and length that a record gives itself.
    pub(crate) fn slice(&self, offset: u32, len: u32) -> Option<&'a [u8]> {
        let start = usize::try_from(offset).ok()?;
        let end = start.checked_add(usize::try_from(len).ok()?)?;
        self.bytes.get(start..end)
    }

    /// The bitmap that the record holds, from the offsets of the fields that give the header's
    /// offset and size, the bits' offset and size, and the color usage.
    pub(crate) fn dib(
        &self,
        [info, info_len, bits, bits_len, usage]: [usize; 5],
    ) -> Option<Bitmap<'a>> {
        Some(Bitmap {
            info: self.slice(self.u32(info)?, self.u32(info_len)?)?,
            bits: self.slice(self.u32(bits)?, self.u32(bits_len)?)?,
            usage: self.u32(usage)?,
        })
    }

    /// A point of two signed 32-bit fields at an offset, x first.
    pub(crate) fn point(&self, offset: usize) -> Option<Point> {
        let coordinate = |at| self.i32(at).map(f64::from);
        Some(Point::new(coordinate(offset)?, coordinate(offset + 4)?))
    }

    /// A size of two signed 32-bit fields at an offset, the width first.
    pub(crate) fn size(&self, offset: usize) -> Option<Size> {
        self.point(offset).map(|Point { x, y }| Size::new(x, y))
    }

    /// The rectangle `RECTL` at an offset: left, top, right and bottom, each a signed 32-bit
    /// field.
    pub(crate) fn rect(&self, offset: usize) -> Option<Rectangle> {
        let (corner, across) = (self.point(offset)?, self.point(offset + 8)?);
        Some(Rectangle {
            left: corner.x,
            top: corner.y,
            right: across.x,
            bottom: across.y,
        })
    }

    /// The points of a record that has a bounds rectangle, a count and then the points, with
    /// 16-bit coordinates when `short`.
    pub(crate) fn points(&self, short: bool) -> Option<Vec<Point>> {
        let count = usize::try_from(self.u32(24)?).ok()?;
        self.points_at(28, count, short)
    }

    /// `count` points from an offset, with 16-bit coordinates when `short`.
    pub(crate) fn points_at(&self, offset: usize, count: usize, short: bool) -> Option<Vec<Point>> {
        let size = if short { 4 } else { 8 };
        let end = offset.checked_add(count.checked_mul(size)?)?;
        if end > self.bytes.len() {
            return None;
        }
        (0..count)
            .map(|index| {
                let at = offset + index * size;
                if short {
                    Some(Point::new(
                        f64::from(self.i16(at)?),
                        f64::from(self.i16(at + 2)?),
                    ))
                } else {
                    self.point(at)
                }
            })
            .collect()
    }
}

/// A `COLORREF`: red in the low byte, then green and blue.
pub(crate) fn color(value: u32) -> Rgb {
    let [r, g, b, _] = value.to_le_bytes();
    Rgb { r, g, b }
}

/// The records of a file, in order, up to the end-of-file record. A record whose size is not a
/// multiple of 4 or runs past the file ends the list.
pub(crate) fn records(file: &[u8]) -> impl Iterator<Item = Record<'_>> {
    let mut offset = 0usize;
    let mut done = false;
    std::iter::from_fn(move || {
        if done {
            return None;
        }
        let head = file.get(offset..offset.checked_add(8)?)?;
        let kind = u32::from_le_bytes(head.get(..4)?.try_into().ok()?);
        let size = usize::try_from(u32::from_le_bytes(head.get(4..)?.try_into().ok()?)).ok()?;
        if size < 8 || size % 4 != 0 {
            return None;
        }
        let bytes = file.get(offset..offset.checked_add(size)?)?;
        offset += size;
        done = kind == codes::EMR_EOF;
        Some(Record {
            record_type: RecordType::Emf(kind),
            bytes,
        })
    })
}
