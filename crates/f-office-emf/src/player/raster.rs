//! Runs of raster operations: the bitmap records and the records without a source that combine
//! one box bit by bit with what lies under it, one after the other. The display list cannot
//! combine bits with what lies under an item, so a run draws as one image with an alpha, in one
//! of two ways. A mask and a picture, a bitmap combined into the box by OR and then a bitmap
//! combined into it by AND, draws the second bitmap where the first's blue is above 128 and
//! nothing elsewhere. Any other run with a source bitmap plays over a box of a key color: a pixel that
//! comes out in the key color shows as clear, and any other pixel shows its color. A run without
//! a source bitmap draws nothing.

use f_office_paint::Rgb;

use crate::RecordType;
use crate::command::Raster;
use crate::dib::Pixels;
use crate::geometry::Rectangle;

/// What a raster operation combines with what lies under the box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Operand {
    /// Nothing: the operation reads only what lies under the box.
    Nothing,
    /// The brush's color.
    Brush(Rgb),
    /// The source bitmap's pixels, stretched over the box.
    Pixels(Pixels),
}

/// A run of raster operations in one box, in the order of their records.
#[derive(Debug)]
pub(super) struct Run {
    /// The box in logical units.
    pub(super) corners: Rectangle,
    steps: Vec<(Raster, Operand)>,
    /// The records of the run, which warn when it is left out.
    pub(super) records: Vec<RecordType>,
    /// Whether a record of the run did not read, which leaves the whole run out.
    pub(super) broken: bool,
}

/// The pixels of a run as one image: its width and height, and its pixels from the top down in
/// blue, green, red and a straight alpha.
pub(super) struct Composed {
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) pixels: Vec<u8>,
}

impl Composed {
    /// Whether every pixel is clear, so that the run draws nothing.
    pub(super) fn clear(&self) -> bool {
        self.pixels.chunks(4).all(|pixel| pixel.get(3) == Some(&0))
    }
}

impl Run {
    /// A run in the box `corners` without operations yet.
    pub(super) const fn new(corners: Rectangle) -> Self {
        Self {
            corners,
            steps: Vec::new(),
            records: Vec::new(),
            broken: false,
        }
    }

    /// Adds the operation `raster` with `operand` of a record of the type `record`.
    pub(super) fn push(&mut self, raster: Raster, operand: Operand, record: RecordType) {
        self.steps.push((raster, operand));
        self.records.push(record);
    }

    /// The run's image: one pixel for each pixel of the first source bitmap, or of the bitmap
    /// of a mask and a picture, or one clear pixel when no operation reads a source bitmap.
    pub(super) fn composed(&self) -> Composed {
        if let [
            (Raster::SourceOr, Operand::Pixels(mask)),
            (Raster::SourceAnd, Operand::Pixels(picture)),
        ] = self.steps.as_slice()
        {
            return masked(mask, picture);
        }
        let Some((width, height)) = self.steps.iter().find_map(|(_, operand)| match operand {
            Operand::Pixels(pixels) => Some((pixels.width, pixels.height)),
            Operand::Nothing | Operand::Brush(_) => None,
        }) else {
            return Composed {
                width: 1,
                height: 1,
                pixels: vec![0; 4],
            };
        };
        let pixels = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .flat_map(|cell| self.pixel(cell, (width, height)))
            .collect();
        Composed {
            width,
            height,
            pixels,
        }
    }

    /// The pixel of the cell `cell` of a grid of `grid` cells, played over the key color, in
    /// blue, green, red and alpha.
    fn pixel(&self, cell: (usize, usize), grid: (usize, usize)) -> [u8; 4] {
        let key = [KEY.r, KEY.g, KEY.b];
        let played = self.steps.iter().fold(key, |bytes, (raster, operand)| {
            let Rgb { r, g, b } = match operand {
                Operand::Nothing => BLACK,
                Operand::Brush(color) => *color,
                Operand::Pixels(pixels) => pixels.sample(cell, grid),
            };
            let [red, green, blue] = bytes;
            [
                raster.apply(red, r),
                raster.apply(green, g),
                raster.apply(blue, b),
            ]
        });
        if played == key {
            return [0; 4];
        }
        let [r, g, b] = played;
        [b, g, r, u8::MAX]
    }
}

/// The color that a run other than a mask and a picture plays over; a pixel that keeps it
/// shows as clear.
const KEY: Rgb = Rgb {
    r: 13,
    g: 11,
    b: 12,
};

const BLACK: Rgb = Rgb { r: 0, g: 0, b: 0 };

/// Whether a mask's pixel lets the picture show: its blue is above 128, whatever its red and
/// green.
const fn light(color: Rgb) -> bool {
    color.b > 128
}

/// The image of a mask and a picture: the picture's pixels where the mask's blue is above 128,
/// and clear elsewhere.
fn masked(mask: &Pixels, picture: &Pixels) -> Composed {
    let (width, height) = (picture.width, picture.height);
    let pixels = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .flat_map(|cell| {
            let Rgb { r, g, b } = picture.sample(cell, (width, height));
            if light(mask.sample(cell, (width, height))) {
                [b, g, r, u8::MAX]
            } else {
                [0; 4]
            }
        })
        .collect();
    Composed {
        width,
        height,
        pixels,
    }
}

#[cfg(test)]
mod tests;
