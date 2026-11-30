//! The shape types of VML (`v:shapetype`, ECMA-376 Part 4, 14.1.2.20): the values of a type's
//! formulas (`v:f eqn`, 14.1.2.5) and the text rectangle of its path (`v:path textboxrect`,
//! 14.1.2.14), which a format crate lays the text of a shape of the type in.

use f_office_units::measure::decimal_thousandths;
use f_office_units::scale::THOUSANDTHS;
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

/// One degree in VML fixed-point angle units (`fd` = 1/65,536 degree).
const FD_PER_DEGREE: i128 = 65_536;

/// A quarter turn (90 degrees) in VML `fd` units.
const FD_QUARTER: i128 = 90 * FD_PER_DEGREE;

/// Fixed-point unit `2^50` for integer trigonometric evaluations in VML formulas.
const TRIG_UNIT: i128 = 1 << 50;

/// Fixed-point π, π/2, π/4, and tan(π/8) in units of `2^-50`.
const TRIG_PI: i128 = 3_537_118_876_014_220;
const TRIG_HALF_PI: i128 = 1_768_559_438_007_110;
const TRIG_QUARTER_PI: i128 = 884_279_719_003_555;
const TRIG_TAN_PI_8: i128 = 466_363_011_288_819;

fn eval_operation(operation: &str, args @ [a, b, c]: [i128; 3]) -> Option<i128> {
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
        _ => return eval_trig_operation(operation, args),
    })
}

fn eval_trig_operation(operation: &str, [a, b, c]: [i128; 3]) -> Option<i128> {
    Some(match operation {
        "sumangle" => a
            .checked_add(b.checked_mul(FD_PER_DEGREE)?)?
            .checked_sub(c.checked_mul(FD_PER_DEGREE)?)?,
        "sin" => div_round_i128(a.checked_mul(sin_cos_fd(b).0)?, TRIG_UNIT),
        "cos" => div_round_i128(a.checked_mul(sin_cos_fd(b).1)?, TRIG_UNIT),
        "tan" => {
            let (s, cs) = sin_cos_fd(b);
            if cs == 0 {
                return None;
            }
            div_round_i128(a.checked_mul(s)?, cs)
        }
        "atan2" => eval_atan2_fd(a, b)?,
        "sinatan2" => eval_trig_atan2(a, c, b, c)?,
        "cosatan2" => eval_trig_atan2(a, b, b, c)?,
        _ => return None,
    })
}

/// Pure-integer `(sin, cos)` of `angle_fd` (in 1/65,536ths of a degree) in units of `2^-50`,
/// using a 10-term Taylor series on `[0, π/2]`.
fn sin_cos_fd(angle_fd: i128) -> (i128, i128) {
    let quarter = angle_fd.div_euclid(FD_QUARTER);
    let rest = angle_fd.rem_euclid(FD_QUARTER);
    let x = div_round_i128(rest * TRIG_HALF_PI, FD_QUARTER);
    let sq = div_round_i128(x * x, TRIG_UNIT);
    let (mut sin, mut cos) = (x, TRIG_UNIT);
    let (mut sin_t, mut cos_t) = (x, TRIG_UNIT);
    for n in 1_i128..=10 {
        let step = 2 * n;
        sin_t = -div_round_i128(div_round_i128(sin_t * sq, TRIG_UNIT), step * (step + 1));
        cos_t = -div_round_i128(div_round_i128(cos_t * sq, TRIG_UNIT), (step - 1) * step);
        sin += sin_t;
        cos += cos_t;
    }
    match quarter.rem_euclid(4) {
        0 => (sin, cos),
        1 => (cos, -sin),
        2 => (-sin, -cos),
        _ => (-cos, sin),
    }
}

/// Pure-integer `atan(t)` for `0 <= t <= TRIG_UNIT` (units of `2^-50`) using reduction at
/// `tan(π/8)` and a 14-term alternating power series.
fn atan_fixed(t: i128) -> i128 {
    let (reduced, offset) = if t > TRIG_TAN_PI_8 {
        (
            div_round_i128((t - TRIG_UNIT) * TRIG_UNIT, t + TRIG_UNIT),
            TRIG_QUARTER_PI,
        )
    } else {
        (t, 0)
    };
    let sq = div_round_i128(reduced * reduced, TRIG_UNIT);
    let mut sum = reduced;
    let mut power = reduced;
    for n in 1_i128..=14 {
        power = -div_round_i128(power * sq, TRIG_UNIT);
        sum += div_round_i128(power, 2 * n + 1);
    }
    offset + sum
}

/// Evaluates VML `atan2 x y` (ECMA-376 Part 4, 14.1.2.5: first arg is `x`, second is `y`) in
/// fixed-point `fd` (`1/65,536` degree) units using pure `i128` arithmetic.
fn eval_atan2_fd(x: i128, y: i128) -> Option<i128> {
    if x == 0 && y == 0 {
        return Some(0);
    }
    let (ax, ay) = (x.abs(), y.abs());
    let first_quad = if ax >= ay {
        atan_fixed(div_round_i128(ay.checked_mul(TRIG_UNIT)?, ax))
    } else {
        TRIG_HALF_PI - atan_fixed(div_round_i128(ax.checked_mul(TRIG_UNIT)?, ay))
    };
    let rad = match (x >= 0, y >= 0) {
        (true, true) => first_quad,
        (false, true) => TRIG_PI - first_quad,
        (false, false) => first_quad - TRIG_PI,
        (true, false) => -first_quad,
    };
    Some(div_round_i128(rad.checked_mul(2 * FD_QUARTER)?, TRIG_PI))
}

/// Evaluates `round(a * num / sqrt(x^2 + y^2))` for `sinatan2` and `cosatan2` in pure `i128`.
fn eval_trig_atan2(a: i128, num: i128, x: i128, y: i128) -> Option<i128> {
    const HYPO_SCALE: i128 = 1 << 20;
    if x == 0 && y == 0 {
        return None;
    }
    let sum_sq = x
        .checked_mul(x)?
        .checked_add(y.checked_mul(y)?)?
        .checked_mul(HYPO_SCALE * HYPO_SCALE)?;
    let hypot_scaled = sum_sq.isqrt();
    if hypot_scaled == 0 {
        return None;
    }
    let numerator = a.checked_mul(num)?.checked_mul(HYPO_SCALE)?;
    Some(div_round_i128(numerator, hypot_scaled))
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
