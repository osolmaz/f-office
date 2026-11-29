//! Glyph descriptions of the `glyf` table: simple outlines and composites (OpenType
//! specification, "glyf - Glyph Data").

use crate::Error;
use crate::font::{i16_at, u16_at};

/// A simple glyph: its contours' points in font units and its instructions.
#[derive(Clone, Debug, Default)]
pub(crate) struct Simple<'a> {
    /// The index of the last point of each contour.
    pub(crate) ends: Vec<usize>,
    /// The points in font units.
    pub(crate) points: Vec<(i32, i32)>,
    /// Whether each point is on the curve.
    pub(crate) on_curve: Vec<bool>,
    /// The glyph program.
    pub(crate) instructions: &'a [u8],
    /// The smallest x of the glyph's box, from its header.
    pub(crate) x_min: i32,
}

/// A component of a composite glyph.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Component {
    pub(crate) glyph: u16,
    pub(crate) flags: u16,
    /// The offset in font units, or the two point numbers to match.
    pub(crate) args: (i32, i32),
    /// The 2x2 transform in 2.14 units: xx, yx, xy, yy.
    pub(crate) transform: [i32; 4],
}

impl Component {
    /// The arguments are an x and y offset, not point numbers.
    pub(crate) const ARGS_ARE_XY_VALUES: u16 = 0x0002;
    /// The offset rounds to the grid.
    pub(crate) const ROUND_XY_TO_GRID: u16 = 0x0004;
    /// The composite takes its metrics from this component.
    pub(crate) const USE_MY_METRICS: u16 = 0x0200;
}

/// A composite glyph: its components and its instructions.
#[derive(Clone, Debug, Default)]
pub(crate) struct Composite<'a> {
    pub(crate) components: Vec<Component>,
    pub(crate) instructions: &'a [u8],
    /// The smallest x of the glyph's box, from its header.
    pub(crate) x_min: i32,
}

/// A glyph description.
#[derive(Clone, Debug)]
pub(crate) enum Glyph<'a> {
    /// No outline, such as a space.
    Empty,
    Simple(Simple<'a>),
    Composite(Composite<'a>),
}

/// Reads the description of glyph `id` from its bytes in `glyf`.
pub(crate) fn parse(id: u16, data: &[u8]) -> Result<Glyph<'_>, Error> {
    if data.is_empty() {
        return Ok(Glyph::Empty);
    }
    let bad = Error::Glyph(id);
    let contours = i16_at(data, 0).ok_or(bad.clone())?;
    let x_min = i32::from(i16_at(data, 2).ok_or(bad.clone())?);
    if contours >= 0 {
        let count = usize::try_from(contours).map_err(|_| bad.clone())?;
        simple(data, count, x_min).map(Glyph::Simple).ok_or(bad)
    } else {
        composite(data, x_min).map(Glyph::Composite).ok_or(bad)
    }
}

/// A simple glyph with `contours` contours.
fn simple(data: &[u8], contours: usize, x_min: i32) -> Option<Simple<'_>> {
    let mut ends = Vec::with_capacity(contours);
    for i in 0..contours {
        ends.push(usize::from(u16_at(data, 10 + i * 2)?));
    }
    let length_at = 10 + contours * 2;
    let length = usize::from(u16_at(data, length_at)?);
    let instructions = data.get(length_at + 2..length_at + 2 + length)?;
    let count = ends.last().map_or(0, |last| last + 1);
    let mut at = length_at + 2 + length;
    let flags = flags(data, &mut at, count)?;
    let xs = coordinates(data, &mut at, &flags, (0x02, 0x10))?;
    let ys = coordinates(data, &mut at, &flags, (0x04, 0x20))?;
    Some(Simple {
        ends,
        points: xs.into_iter().zip(ys).collect(),
        on_curve: flags.iter().map(|f| f & 1 != 0).collect(),
        instructions,
        x_min,
    })
}

/// The `count` point flags, with their repeats expanded.
fn flags(data: &[u8], at: &mut usize, count: usize) -> Option<Vec<u8>> {
    let mut flags = Vec::with_capacity(count);
    while flags.len() < count {
        let flag = *data.get(*at)?;
        *at += 1;
        let repeat = if flag & 0x08 == 0 {
            0
        } else {
            *at += 1;
            usize::from(*data.get(*at - 1)?)
        };
        flags.extend(std::iter::repeat_n(flag, repeat + 1));
    }
    flags.truncate(count);
    Some(flags)
}

/// One axis of coordinates, with the flag bits `(short, same_or_positive)` of that axis.
fn coordinates(data: &[u8], at: &mut usize, flags: &[u8], bits: (u8, u8)) -> Option<Vec<i32>> {
    let mut value = 0i32;
    let mut out = Vec::with_capacity(flags.len());
    for flag in flags {
        let delta = match (flag & bits.0 != 0, flag & bits.1 != 0) {
            (true, positive) => {
                let v = i32::from(*data.get(*at)?);
                *at += 1;
                if positive { v } else { -v }
            }
            (false, true) => 0,
            (false, false) => {
                let v = i32::from(i16_at(data, *at)?);
                *at += 2;
                v
            }
        };
        value += delta;
        out.push(value);
    }
    Some(out)
}

/// A composite glyph's components and instructions.
fn composite(data: &[u8], x_min: i32) -> Option<Composite<'_>> {
    const WORDS: u16 = 0x0001;
    const MORE: u16 = 0x0020;
    const INSTRUCTIONS: u16 = 0x0100;
    let mut at = 10;
    let mut components = Vec::new();
    loop {
        let flags = u16_at(data, at)?;
        let glyph = u16_at(data, at + 2)?;
        at += 4;
        let args = arguments(data, &mut at, flags, flags & WORDS != 0)?;
        let transform = transform(data, &mut at, flags)?;
        components.push(Component {
            glyph,
            flags,
            args,
            transform,
        });
        if flags & MORE == 0 {
            let instructions = if components.iter().any(|c| c.flags & INSTRUCTIONS != 0) {
                let length = usize::from(u16_at(data, at)?);
                data.get(at + 2..at + 2 + length)?
            } else {
                &[]
            };
            return Some(Composite {
                components,
                instructions,
                x_min,
            });
        }
    }
}

/// A component's two arguments: signed offsets, or unsigned point numbers.
fn arguments(data: &[u8], at: &mut usize, flags: u16, words: bool) -> Option<(i32, i32)> {
    let signed = flags & Component::ARGS_ARE_XY_VALUES != 0;
    let one = |offset: usize| -> Option<i32> {
        Some(match (words, signed) {
            (true, true) => i32::from(i16_at(data, offset)?),
            (true, false) => i32::from(u16_at(data, offset)?),
            (false, true) => i32::from(i8::from_be_bytes([*data.get(offset)?])),
            (false, false) => i32::from(*data.get(offset)?),
        })
    };
    let size = if words { 2 } else { 1 };
    let args = (one(*at)?, one(*at + size)?);
    *at += size * 2;
    Some(args)
}

/// A component's transform in 2.14 units, identity when it has none.
fn transform(data: &[u8], at: &mut usize, flags: u16) -> Option<[i32; 4]> {
    const SCALE: u16 = 0x0008;
    const XY_SCALE: u16 = 0x0040;
    const TWO_BY_TWO: u16 = 0x0080;
    let count = if flags & SCALE != 0 {
        1
    } else if flags & XY_SCALE != 0 {
        2
    } else if flags & TWO_BY_TWO != 0 {
        4
    } else {
        0
    };
    let values = (0..count)
        .map(|i| i16_at(data, *at + i * 2).map(i32::from))
        .collect::<Option<Vec<_>>>()?;
    *at += count * 2;
    Some(match *values.as_slice() {
        [scale] => [scale, 0, 0, scale],
        [x, y] => [x, 0, 0, y],
        [xx, yx, xy, yy] => [xx, yx, xy, yy],
        _ => [0x4000, 0, 0, 0x4000],
    })
}
