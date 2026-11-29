//! The shape types of VML (`v:shapetype`, ECMA-376 Part 4, 14.1.2.20): the values of a type's
//! formulas (`v:f eqn`, 14.1.2.5) and the text rectangle of its path (`v:path textboxrect`,
//! 14.1.2.14), which a format crate lays the text of a shape of the type in.

use f_office_units::{Edges, Length, div_round_i128};

/// The size of a shape type's coordinates on each axis when its `coordsize` does not say
/// otherwise.
pub const COORDINATES: i64 = 21600;

/// The number of the isosceles triangle among the preset shape types (`o:spt`).
const TRIANGLE: i64 = 5;

/// The text rectangle of a shape, in the coordinates of its type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextRect {
    /// The rectangle's left, top, right and bottom, in the type's coordinates.
    pub edges: Edges<i64>,
    /// The size of the type's coordinates across and down (`coordsize`).
    pub size: (i64, i64),
    /// The type's stretch point (`v:path limo`), across and down, in its coordinates.
    pub limo: Option<(i64, i64)>,
}

impl TextRect {
    /// The distances of the rectangle from the edges of an area of `width` by `height`, which
    /// it is laid on: a coordinate lies its share of the coordinates' size across the area. With
    /// a stretch point, the coordinates of the area's longer axis scale as those of the shorter
    /// one do; a coordinate beyond the point keeps its distance from the far edge at that
    /// scale. `None` when a distance does not fit in a length.
    #[must_use]
    pub fn insets_in(&self, width: Length, height: Length) -> Option<Edges<Length>> {
        let (across, down) = self.size;
        if across <= 0 || down <= 0 {
            return None;
        }
        // The area's longer axis is the one of the larger scale.
        let wider = i128::from(width.units()) * i128::from(down)
            > i128::from(height.units()) * i128::from(across);
        let stretch = |coordinate: i64, axis: Axis| -> Option<Length> {
            let (length, size, other, other_size, limo, longer) = match axis {
                Axis::Across => (width, across, height, down, self.limo.map(|l| l.0), wider),
                Axis::Down => (height, down, width, across, self.limo.map(|l| l.1), !wider),
            };
            let place = match limo {
                Some(limo) if longer => {
                    let near = scale(coordinate, other, other_size)?;
                    if coordinate <= limo {
                        near
                    } else {
                        near.checked_add(length.checked_sub(scale(size, other, other_size)?)?)?
                    }
                }
                _ => scale(coordinate, length, size)?,
            };
            Some(place)
        };
        Some(Edges {
            left: stretch(self.edges.left, Axis::Across)?,
            top: stretch(self.edges.top, Axis::Down)?,
            right: width.checked_sub(stretch(self.edges.right, Axis::Across)?)?,
            bottom: height.checked_sub(stretch(self.edges.bottom, Axis::Down)?)?,
        })
    }
}

/// An axis of a shape's coordinates.
#[derive(Clone, Copy)]
enum Axis {
    Across,
    Down,
}

/// `coordinate` coordinates of `size` laid on `length`, to the nearest half-EMU.
fn scale(coordinate: i64, length: Length, size: i64) -> Option<Length> {
    let units = div_round_i128(
        i128::from(coordinate) * i128::from(length.units()),
        i128::from(size),
    );
    i64::try_from(units).ok().map(Length::from_units)
}

/// The values of a shape type's formulas `equations`, each the text of a `v:f eqn`, for the
/// adjust values `adjust` and the coordinates' size `size`: a formula names the adjust values
/// as `#0`, `#1` and so on, the values of the formulas before it as `@0`, `@1` and so on, and
/// the size as `width` and `height`. `None` when a formula has an operation or an argument
/// that F-Office does not read, or a value beyond the range of an `i64`. Each value is a whole
/// number; a product's division rounds to the nearest, a half up.
#[must_use]
pub fn formulas(equations: &[&str], adjust: &[i64], size: (i64, i64)) -> Option<Vec<i64>> {
    let mut values: Vec<i64> = Vec::with_capacity(equations.len());
    for equation in equations {
        let mut words = equation.split_whitespace();
        let operation = words.next()?;
        let mut arguments = [0_i64; 3];
        for (slot, word) in arguments.iter_mut().zip(words) {
            *slot = argument(word, adjust, &values, size)?;
        }
        let value = eval_operation(operation, arguments.map(i128::from))?;
        values.push(i64::try_from(value).ok()?);
    }
    Some(values)
}

fn eval_operation(operation: &str, [a, b, c]: [i128; 3]) -> Option<i128> {
    Some(match operation {
        "val" => a,
        "sum" => a + b - c,
        "prod" if c != 0 => div_round_i128(a * b, c),
        "mid" => div_round_i128(a + b, 2),
        "abs" => a.abs(),
        "min" => a.min(b),
        "max" => a.max(b),
        "if" => {
            if a > 0 {
                b
            } else {
                c
            }
        }
        "sqrt" if a >= 0 => a.isqrt(),
        "mod" => eval_mod(a, b, c)?,
        "ellipse" if b != 0 => eval_ellipse(a, b, c)?,
        _ => return None,
    })
}

fn eval_mod(a: i128, b: i128, c: i128) -> Option<i128> {
    Some(
        a.checked_mul(a)?
            .checked_add(b.checked_mul(b)?)?
            .checked_add(c.checked_mul(c)?)?
            .isqrt(),
    )
}

fn eval_ellipse(a: i128, b: i128, c: i128) -> Option<i128> {
    let diff = b.checked_mul(b)?.checked_sub(a.checked_mul(a)?)?;
    if diff < 0 {
        return None;
    }
    let root = diff.checked_mul(c.checked_mul(c)?)?.isqrt();
    Some(div_round_i128(if c < 0 { -root } else { root }, b.abs()))
}

/// The value of an argument `word` of a formula.
fn argument(word: &str, adjust: &[i64], values: &[i64], size: (i64, i64)) -> Option<i64> {
    if let Some(index) = word.strip_prefix('#') {
        // An adjust value that the shape and its type leave out is 0.
        return Some(
            adjust
                .get(index.parse::<usize>().ok()?)
                .copied()
                .unwrap_or(0),
        );
    }
    if let Some(index) = word.strip_prefix('@') {
        return values.get(index.parse::<usize>().ok()?).copied();
    }
    match word {
        "width" => Some(size.0),
        "height" => Some(size.1),
        "xcenter" => Some(size.0 / 2),
        "ycenter" => Some(size.1 / 2),
        _ => word.parse().ok(),
    }
}

/// The text rectangle of a shape of the preset type `preset` (`o:spt`), whose type gives the
/// rectangles `rect` (`textboxrect`, a list split by `;`) and the formula values `values`, for
/// the adjust values `adjust`, in coordinates of `size`. The rectangle is the list's first. That
/// of the isosceles triangle follows its apex, from half the first adjust value to that plus
/// half the size across, and from half the size down to the bottom, whatever the list gives.
/// `None` when a rectangle does not have four values that read.
#[must_use]
pub fn text_rect(
    preset: Option<i64>,
    rect: &str,
    values: &[i64],
    adjust: &[i64],
    size: (i64, i64),
) -> Option<Edges<i64>> {
    if preset == Some(TRIANGLE) {
        let apex = adjust.first().copied().unwrap_or(size.0 / 2) / 2;
        return Some(Edges {
            left: apex,
            top: size.1 / 2,
            right: apex.checked_add(size.0 / 2)?,
            bottom: size.1,
        });
    }
    let mut edges = rect.split(';').next()?.split(',').map(|word| {
        let word = word.trim();
        match word.strip_prefix('@') {
            Some(index) => values.get(index.parse::<usize>().ok()?).copied(),
            None => word.parse().ok(),
        }
    });
    let edges = Edges {
        left: edges.next()??,
        top: edges.next()??,
        right: edges.next()??,
        bottom: edges.next()??,
    };
    Some(edges)
}

/// A list of whole numbers split by `,`, such as `adj` or `limo`; a missing entry is `None`.
/// `None` when an entry does not read.
#[must_use]
pub fn numbers(text: &str) -> Option<Vec<Option<i64>>> {
    text.split(',')
        .map(|word| {
            let word = word.trim();
            if word.is_empty() {
                Some(None)
            } else {
                word.parse().ok().map(Some)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (i64, i64) = (COORDINATES, COORDINATES);

    #[test]
    fn evaluates_the_formulas_of_a_type_with_its_adjust_values() {
        let equations = [
            "val #0",
            "sum width 0 #0",
            "sum height 0 #0",
            "prod @0 2929 10000",
            "sum width 0 @3",
            "sum height 0 @3",
        ];
        let values = formulas(&equations, &[2700], SIZE);
        assert_eq!(values, Some(vec![2700, 18900, 18900, 791, 20809, 20809]));
        assert_eq!(
            formulas(&["if #0 5 7", "if #1 5 7"], &[1, -1], SIZE),
            Some(vec![5, 7])
        );
        assert_eq!(formulas(&["sin #0 #1"], &[1, 1], SIZE), None);
    }

    #[test]
    fn takes_the_first_text_rectangle_and_the_triangles_by_its_apex() {
        let values = [2700, 791, 20809];
        assert_eq!(
            text_rect(Some(176), "@1,@1,@2,@2", &values, &[2700], SIZE),
            Some(Edges {
                left: 791,
                top: 791,
                right: 20809,
                bottom: 20809
            })
        );
        assert_eq!(
            text_rect(
                Some(5),
                "0,10800,10800,18000;5400,10800,16200,18000",
                &[],
                &[3000],
                SIZE
            ),
            Some(Edges {
                left: 1500,
                top: 10800,
                right: 12300,
                bottom: 21600
            })
        );
        assert_eq!(text_rect(None, "0,@9,1,2", &values, &[], SIZE), None);
    }

    #[test]
    fn lays_a_text_rectangle_on_an_area_with_its_stretch_point() {
        let point = Length::from_units(Length::UNITS_PER_TWIP * 20);
        let rect = TextRect {
            edges: Edges {
                left: 2160,
                top: 2160,
                right: 19440,
                bottom: 19440,
            },
            size: SIZE,
            limo: None,
        };
        let plain = rect.insets_in(point * 200, point * 100);
        assert_eq!(
            plain,
            Some(Edges {
                left: point * 20,
                top: point * 10,
                right: point * 20,
                bottom: point * 10
            })
        );
        let stretched = TextRect {
            limo: Some((10800, 10800)),
            ..rect
        }
        .insets_in(point * 200, point * 100);
        assert_eq!(
            stretched,
            Some(Edges {
                left: point * 10,
                top: point * 10,
                right: point * 10,
                bottom: point * 10
            })
        );
    }
}
