//! The shape types of VML (`v:shapetype`, ECMA-376 Part 4, 14.1.2.20): the values of a type's
//! formulas (`v:f eqn`, 14.1.2.5) and the text rectangle of its path (`v:path textboxrect`,
//! 14.1.2.14), which a format crate lays the text of a shape of the type in.

use f_office_units::fixed::{ONE, angle_of, product, root, rounded, sin_cos};
use f_office_units::measure::decimal_thousandths;
use f_office_units::scale::{DEGREE, THOUSANDTHS};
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

/// One operation of a VML shape-type formula (`v:f eqn`, ECMA-376 Part 4, 14.1.2.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FormulaOp {
    Val,
    Sum,
    Prod,
    Mid,
    Abs,
    Min,
    Max,
    If,
    Sqrt,
    Mod,
    Ellipse,
    SumAngle,
    Sin,
    Cos,
    Tan,
    Atan2,
    SinAtan2,
    CosAtan2,
}

impl FormulaOp {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "val" => Self::Val,
            "sum" => Self::Sum,
            "prod" => Self::Prod,
            "mid" => Self::Mid,
            "abs" => Self::Abs,
            "min" => Self::Min,
            "max" => Self::Max,
            "if" => Self::If,
            "sqrt" => Self::Sqrt,
            "mod" => Self::Mod,
            "ellipse" => Self::Ellipse,
            "sumangle" => Self::SumAngle,
            "sin" => Self::Sin,
            "cos" => Self::Cos,
            "tan" => Self::Tan,
            "atan2" => Self::Atan2,
            "sinatan2" => Self::SinAtan2,
            "cosatan2" => Self::CosAtan2,
            _ => return None,
        })
    }
}

/// One argument of a VML shape-type formula, parsed once before evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FormulaArg {
    Number(i64),
    Adjust(usize),
    Formula(usize),
    Width,
    Height,
    XCenter,
    YCenter,
}

impl FormulaArg {
    fn parse(word: &str) -> Option<Self> {
        if let Some(index) = word.strip_prefix('#') {
            return Some(Self::Adjust(index.parse().ok()?));
        }
        if let Some(index) = word.strip_prefix('@') {
            return Some(Self::Formula(index.parse().ok()?));
        }
        Some(match word {
            "width" => Self::Width,
            "height" => Self::Height,
            "xcenter" => Self::XCenter,
            "ycenter" => Self::YCenter,
            _ => Self::Number(word.parse().ok()?),
        })
    }

    fn resolve(self, adjust: &[i64], values: &[i64], size: (i64, i64)) -> Option<i64> {
        match self {
            Self::Number(value) => Some(value),
            // An adjust value that the shape and its type leave out is 0.
            Self::Adjust(index) => Some(adjust.get(index).copied().unwrap_or(0)),
            Self::Formula(index) => values.get(index).copied(),
            Self::Width => Some(size.0),
            Self::Height => Some(size.1),
            Self::XCenter => Some(size.0 / 2),
            Self::YCenter => Some(size.1 / 2),
        }
    }
}

/// A parsed VML formula (`v:f eqn`), ready for evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Formula {
    op: FormulaOp,
    args: [FormulaArg; 3],
}

impl Formula {
    fn parse(equation: &str) -> Option<Self> {
        let mut words = equation.split_whitespace();
        let op = FormulaOp::parse(words.next()?)?;
        let mut args = [FormulaArg::Number(0); 3];
        for (slot, word) in args.iter_mut().zip(words) {
            *slot = FormulaArg::parse(word)?;
        }
        Some(Self { op, args })
    }

    fn eval(self, adjust: &[i64], values: &[i64], size: (i64, i64)) -> Option<i64> {
        let resolved = [
            i128::from(self.args[0].resolve(adjust, values, size)?),
            i128::from(self.args[1].resolve(adjust, values, size)?),
            i128::from(self.args[2].resolve(adjust, values, size)?),
        ];
        let value = eval_operation(self.op, resolved)?;
        i64::try_from(value).ok()
    }
}

/// The values of a shape type's formulas `equations`, each the text of a `v:f eqn`, for the
/// adjust values `adjust` and the coordinates' size `size`: a formula names the adjust values
/// as `#0`, `#1` and so on, the values of the formulas before it as `@0`, `@1` and so on, and
/// the size as `width` and `height`. `None` when a formula has an operation or an argument
/// that F-Office does not read, or a value beyond the range of an `i64`. Each value is a whole
/// number, rounded to the nearest, a half away from 0, via [`f_office_units::fixed`].
#[must_use]
pub fn formulas(equations: &[&str], adjust: &[i64], size: (i64, i64)) -> Option<Vec<i64>> {
    let parsed: Vec<Formula> = equations
        .iter()
        .map(|equation| Formula::parse(equation))
        .collect::<Option<_>>()?;
    let mut values: Vec<i64> = Vec::with_capacity(parsed.len());
    for formula in parsed {
        values.push(formula.eval(adjust, &values, size)?);
    }
    Some(values)
}

/// One degree in VML fixed-point angle units (`fd` = 1/65,536 degree), matching `f_office_units::fixed::ONE`.
const FD_PER_DEGREE: i128 = ONE;

/// One degree in DrawingML's 60,000ths of a degree: multiplying a VML `fd` angle by `DEGREE_UNIT`
/// converts it losslessly into `f_office_units::fixed`'s angle unit (`65,536ths of 60,000ths of a degree`).
const DEGREE_UNIT: i128 = DEGREE as i128;

fn eval_operation(op: FormulaOp, args @ [a, b, c]: [i128; 3]) -> Option<i128> {
    Some(match op {
        FormulaOp::Val => a,
        FormulaOp::Sum => a.checked_add(b)?.checked_sub(c)?,
        FormulaOp::Prod if c != 0 => rounded(a.checked_mul(b)?, c),
        FormulaOp::Mid => rounded(a.checked_add(b)?, 2),
        FormulaOp::Abs => a.checked_abs()?,
        FormulaOp::Min => a.min(b),
        FormulaOp::Max => a.max(b),
        FormulaOp::If => {
            if a > 0 {
                b
            } else {
                c
            }
        }
        FormulaOp::Sqrt => root(u128::try_from(a).ok()?),
        FormulaOp::Mod => eval_mod(a, b, c)?,
        FormulaOp::Ellipse if b != 0 => eval_ellipse(a, b, c)?,
        FormulaOp::Prod | FormulaOp::Ellipse => return None,
        other => return eval_trig_operation(other, args),
    })
}

fn eval_trig_operation(op: FormulaOp, [a, b, c]: [i128; 3]) -> Option<i128> {
    Some(match op {
        FormulaOp::SumAngle => a
            .checked_add(b.checked_mul(FD_PER_DEGREE)?)?
            .checked_sub(c.checked_mul(FD_PER_DEGREE)?)?,
        FormulaOp::Sin => product(a, sin_cos(b.checked_mul(DEGREE_UNIT)?)[0]),
        FormulaOp::Cos => product(a, sin_cos(b.checked_mul(DEGREE_UNIT)?)[1]),
        FormulaOp::Tan => {
            let [sin, cos] = sin_cos(b.checked_mul(DEGREE_UNIT)?);
            if cos == 0 {
                return None;
            }
            rounded(a.checked_mul(sin)?, cos)
        }
        FormulaOp::Atan2 => rounded(angle_of(a, b), DEGREE_UNIT),
        FormulaOp::SinAtan2 if b != 0 || c != 0 => product(a, sin_cos(angle_of(b, c))[0]),
        FormulaOp::CosAtan2 if b != 0 || c != 0 => product(a, sin_cos(angle_of(b, c))[1]),
        _ => return None,
    })
}

fn eval_mod(a: i128, b: i128, c: i128) -> Option<i128> {
    let sq = |v: i128| v.unsigned_abs().checked_mul(v.unsigned_abs());
    let sum = sq(a)?.checked_add(sq(b)?)?.checked_add(sq(c)?)?;
    Some(root(sum))
}

fn eval_ellipse(a: i128, b: i128, c: i128) -> Option<i128> {
    let diff = b.checked_mul(b)?.checked_sub(a.checked_mul(a)?)?;
    let mag = u128::try_from(diff)
        .ok()?
        .checked_mul(c.unsigned_abs().checked_mul(c.unsigned_abs())?)?;
    let magnitude = root(mag);
    Some(rounded(if c < 0 { -magnitude } else { magnitude }, b.abs()))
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

/// Computes `(start_fd, sweep_fd)` in VML `ae` fixed-point angle units (`1/65,536` degree,
/// `0` at `+x`, positive counter-clockwise) for a VML `v:arc` given optional `startangle`
/// (default `0°`, 12 o'clock) and `endangle` (default `90°`, 3 o'clock) strings.
/// Returns `None` when the sweep is zero or an angle cannot be parsed.
#[must_use]
pub fn arc_sweep(start_angle: Option<&str>, end_angle: Option<&str>) -> Option<(i64, i64)> {
    const DEFAULT_END_THOUSANDTHS: i64 = 90 * THOUSANDTHS;
    let start_th = match start_angle {
        Some(text) => decimal_thousandths(text.trim())?,
        None => 0,
    };
    let end_th = match end_angle {
        Some(text) => decimal_thousandths(text.trim())?,
        None => DEFAULT_END_THOUSANDTHS,
    };
    let sweep_th = end_th.checked_sub(start_th)?;
    if sweep_th == 0 {
        return None;
    }
    let start_fd = div_round_i128(
        i128::from(DEFAULT_END_THOUSANDTHS.checked_sub(start_th)?) * FD_PER_DEGREE,
        i128::from(THOUSANDTHS),
    );
    let sweep_fd = div_round_i128(
        -i128::from(sweep_th) * FD_PER_DEGREE,
        i128::from(THOUSANDTHS),
    );
    Some((i64::try_from(start_fd).ok()?, i64::try_from(sweep_fd).ok()?))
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
        assert_eq!(formulas(&["unknown #0 #1"], &[1, 1], SIZE), None);
        // Trig formulas: 30 deg = 30 * 65536 = 1_966_080 fd, atan2(3000, 4000) -> cos=3/5, sin=4/5.
        assert_eq!(
            formulas(
                &[
                    "sumangle #0 90 0",
                    "sin 10800 #0",
                    "cos 10800 #0",
                    "tan 10000 #1",
                    "cosatan2 10000 3000 4000",
                    "sinatan2 10000 3000 4000",
                    "atan2 4000 3000",
                    "cos 10000 @6",
                    "sin 10000 @6",
                ],
                &[30 * 65_536, 45 * 65_536],
                SIZE
            ),
            Some(vec![
                120 * 65_536,
                5_400,
                9_353,
                10_000,
                6_000,
                8_000,
                2_416_306,
                8_000,
                6_000,
            ])
        );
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
