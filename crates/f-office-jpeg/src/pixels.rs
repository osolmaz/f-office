//! The pixels of a decoded frame: each component's samples from its blocks by the inverse
//! DCT, brought to the image's size with a triangle filter, and converted to RGB.
//!
//! The triangle filter gives each output sample 3/4 of the nearer input sample and 1/4 of the
//! farther one in each direction that the component is halved in, and repeats the edge
//! samples past the component's edges. Where a component is halved in both directions, the
//! sums of a row round half up for the left output of a pair and half down for the right one;
//! where it is halved across only, the other way round.

use crate::decode::{Component, Frame};
use crate::{Error, Samples, color, dct};

/// The samples of a component over all its blocks, as rows `full.0 * 8` wide.
///
/// # Errors
///
/// Returns an error when a dequantized coefficient leaves `i32`, which no file of 8-bit
/// samples gives.
fn component_samples(frame: &Frame, component: &Component) -> Result<Vec<u8>, Error> {
    let stride = component.full.0 * 8;
    let mut out = vec![0; stride * component.full.1 * 8];
    let table = frame.table(component);
    for (index, block) in component.blocks.iter().enumerate() {
        let (bx, by) = (index % component.full.0, index / component.full.0);
        let mut dequantized = [0; 64];
        for ((slot, &c), &q) in dequantized.iter_mut().zip(block).zip(&table) {
            *slot = c
                .checked_mul(i32::from(q))
                .ok_or(Error::Invalid("coefficient"))?;
        }
        let samples = dct::inverse(&dequantized);
        for (y, row) in samples.as_chunks::<8>().0.iter().enumerate() {
            let at = (by * 8 + y) * stride + bx * 8;
            if let Some(target) = out.get_mut(at..at + 8) {
                target.copy_from_slice(row);
            }
        }
    }
    Ok(out)
}

/// A component's samples as the filter reads them: its own size and the samples of its
/// blocks, with the edge samples repeated past its edges.
struct Plane<'p> {
    samples: &'p [u8],
    stride: usize,
    width: usize,
    height: usize,
}

impl Plane<'_> {
    fn at(&self, x: usize, y: usize) -> i32 {
        let (x, y) = (x.min(self.width - 1), y.min(self.height - 1));
        self.samples
            .get(y * self.stride + x)
            .map_or(0, |&v| i32::from(v))
    }
}

/// How the filter sums across a row: the weight of the nearer column value, the bits that
/// divide the sum, and what the left and the right output of a pair add before the division.
#[derive(Clone, Copy)]
struct Sums {
    weight: i32,
    shift: i32,
    left: i32,
    right: i32,
}

/// Halved across and down: column values of 4 parts, and sums of 16.
const BOTH: Sums = Sums {
    weight: 3,
    shift: 4,
    left: 8,
    right: 7,
};

/// Halved across only: sums of 4 parts.
const ACROSS: Sums = Sums {
    weight: 3,
    shift: 2,
    left: 1,
    right: 2,
};

/// The value of output column `x` from the column values `value(i)` of an input `width`
/// wide that is halved across.
fn across(value: impl Fn(usize) -> i32, x: usize, width: usize, sums: Sums) -> i32 {
    let i = x / 2;
    let this = value(i);
    let sum = if x.is_multiple_of(2) {
        let other = if i == 0 { this } else { value(i - 1) };
        sums.weight * this + other + sums.left
    } else {
        let other = if i + 1 >= width { this } else { value(i + 1) };
        sums.weight * this + other + sums.right
    };
    sum >> sums.shift
}

/// A component brought to the image's size.
fn upsample(
    plane: &Plane<'_>,
    factors: (usize, usize),
    (width, height): (usize, usize),
) -> Result<Vec<u8>, Error> {
    let mut out = Vec::with_capacity(width * height);
    for y in 0..height {
        match factors {
            (1, 1) => out.extend((0..width).map(|x| dct::clamp_sample(plane.at(x, y)))),
            (2, 1) => {
                let value = |i: usize| plane.at(i, y);
                out.extend(
                    (0..width).map(|x| dct::clamp_sample(across(value, x, plane.width, ACROSS))),
                );
            }
            (2, 2) => {
                let j = y / 2;
                let other = if y % 2 == 0 {
                    j.saturating_sub(1)
                } else {
                    j + 1
                };
                let value = |i: usize| 3 * plane.at(i, j) + plane.at(i, other);
                out.extend(
                    (0..width).map(|x| dct::clamp_sample(across(value, x, plane.width, BOTH))),
                );
            }
            _ => return Err(Error::Unsupported("sampling")),
        }
    }
    Ok(out)
}

/// How many pixels across and down each sample of a component with the sampling factors
/// `sampling` covers, in a frame whose largest factors are `most`.
///
/// # Errors
///
/// Returns [`Error::Unsupported`] when a ratio is not whole, such as chroma factors of 2
/// beside a luma factor of 3, which T.81 allows: the whole quotient, 1, would take the chroma
/// at full size.
fn factors(most: (usize, usize), sampling: (usize, usize)) -> Result<(usize, usize), Error> {
    let whole = |most: usize, own: usize| (own > 0 && most.is_multiple_of(own)).then(|| most / own);
    whole(most.0, sampling.0)
        .zip(whole(most.1, sampling.1))
        .ok_or(Error::Unsupported("sampling"))
}

/// The pixels of a frame: gray for one component, RGB for three.
///
/// # Errors
///
/// Returns an error for another number of components, or for sampling factors other than
/// full, halved across, or halved across and down, such as a ratio that is not whole.
pub fn pixels(frame: &Frame) -> Result<Samples, Error> {
    let size = (frame.width, frame.height);
    let h_max = frame
        .components
        .iter()
        .map(|c| c.sampling.0)
        .max()
        .unwrap_or(1);
    let v_max = frame
        .components
        .iter()
        .map(|c| c.sampling.1)
        .max()
        .unwrap_or(1);
    // Every component's factors first, so that a frame that cannot be drawn costs no
    // inverse DCT.
    let each = frame
        .components
        .iter()
        .map(|component| factors((h_max, v_max), component.sampling))
        .collect::<Result<Vec<_>, Error>>()?;
    let mut planes = Vec::with_capacity(frame.components.len());
    for (component, factors) in frame.components.iter().zip(each) {
        let samples = component_samples(frame, component)?;
        let plane = Plane {
            samples: &samples,
            stride: component.full.0 * 8,
            width: (frame.width * component.sampling.0).div_ceil(h_max),
            height: (frame.height * component.sampling.1).div_ceil(v_max),
        };
        planes.push(upsample(&plane, factors, size)?);
    }
    match planes.as_slice() {
        [gray] => Samples::gray(size, gray.clone()).map_err(|_| Error::Invalid("samples")),
        [a, b, c] => {
            let convert = |p: [u8; 3]| if frame.ycc { color::rgb(p) } else { p };
            let data = a
                .iter()
                .zip(b)
                .zip(c)
                .flat_map(|((&a, &b), &c)| convert([a, b, c]))
                .collect();
            Samples::rgb(size, data).map_err(|_| Error::Invalid("samples"))
        }
        _ => Err(Error::Unsupported("components")),
    }
}

#[cfg(test)]
mod tests;
