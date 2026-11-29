//! Gradient fills (`a:gradFill`, ECMA-376 Part 1, 20.1.8.33) of a linear shade, which
//! F-Office paints as gradient items.

use f_office_paint::{FillRule, GradientItem, GradientStop, PathCommand, Point, Rgb};
use f_office_units::Length;
use f_office_units::scale::DRAWING_WHOLE;
use f_office_warnings::Warnings;
use f_office_xml::{Document, NodeId};

use crate::color::{
    ColorNames, DrawColor, PlaceholderModifiers, SchemeColors, WORD_2010, percentage,
};
use crate::fixed::{ONE, rounded, sin_cos};
use crate::{A, Warning, attribute_of, integer, integer_of};

mod curve;
#[cfg(test)]
mod tests;

/// The most stops (`a:gs`) of a gradient that F-Office reads; a gradient with more is not
/// painted.
const MOST_STOPS: usize = 256;

/// The fewest stops of a gradient that F-Office paints.
const FEWEST_STOPS: usize = 2;

/// A full turn in 60,000ths of a degree, the bound of `ST_PositiveFixedAngle`.
const FULL_TURN: i64 = 21_600_000;

/// The largest size of a component of an axis direction in [`LinearGradient::axis`], so that
/// its products with lengths and with itself fit in an `i128`.
const DIRECTION_BITS: u32 = 31;

/// A gradient fill with a linear shade (`a:gradFill` with `a:lin`, or with no shade element on
/// a shape) that F-Office paints as Word does, between the colors of its stops along an axis at
/// its angle through the filled box: in straight lines, or along a smooth curve for a gradient
/// of two colors.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct LinearGradient {
    /// Its stops in the order of their places: each place on the axis in thousandths of a
    /// percent (`pos` of `a:gs`), from the axis' start (0) to its end (100,000), and its color.
    stops: Vec<(i64, DrawColor)>,
    /// The angle of its direction (`ang` of `a:lin`), in 60,000ths of a degree, clockwise from
    /// the page's x axis with y down: 90° runs from the top to the bottom.
    angle: i64,
    /// Whether the angle is that of a unit square stretched to the filled box (`scaled` of
    /// `a:lin`), rather than the angle in the box itself.
    scaled: bool,
    /// Whether the gradient rotates and flips with its shape (`rotWithShape`, true by default).
    rot_with_shape: bool,
}

impl LinearGradient {
    /// Reads the gradient fill `fill` (`a:gradFill`), with the warnings of its values in
    /// `warnings`. `None` for a gradient that F-Office does not paint: one with a path shade
    /// (`a:path`) or with no shade, one that tiles or flips (`a:tileRect` other than the whole
    /// box, `flip` other than `none`), an angle beyond the schema's, a stop whose place does not
    /// read or lies beyond the axis, whose color does not read, is not opaque or changes by a
    /// modifier that F-Office does not apply (such as `a:hueOff`), and fewer than two or more
    /// than 256 stops. A missing angle is 0, and a missing `scaled` is false.
    #[must_use]
    pub fn read(doc: &Document, fill: NodeId, warnings: &mut Warnings<Warning>) -> Option<Self> {
        Self::read_inner(doc, fill, false, warnings)
    }

    /// Reads a Word 2010 text gradient fill (`w14:gradFill`, [MS-DOCX] 2.6.1), where elements
    /// and attributes carry the `w14` namespace (`w14:gsLst`, `w14:gs`, `w14:pos`, `w14:lin`,
    /// `w14:ang`, `w14:scaled`). Returns `None` for path shades (`w14:path`), translucent stops,
    /// unsupported modifiers, out-of-range angles or stop positions, or fewer than 2 / more than
    /// 256 stops.
    #[must_use]
    pub fn read_word2010(
        doc: &Document,
        fill: NodeId,
        warnings: &mut Warnings<Warning>,
    ) -> Option<Self> {
        let (angle, scaled) = read_word2010_head(doc, fill)?;
        let list = doc.child(fill, WORD_2010, "gsLst")?;
        let mut stops = Vec::new();
        for stop in doc
            .child_elements(list)
            .filter(|&node| doc.is(node, WORD_2010, "gs"))
        {
            if stops.len() == MOST_STOPS {
                return None;
            }
            let place = percentage(doc.attribute(stop, Some(WORD_2010), "pos")?)?;
            let (color, unread) =
                DrawColor::read_marked(doc, stop, ColorNames::Word2010, warnings)?;
            if !(0..=DRAWING_WHOLE).contains(&place) || unread || !color.opaque() {
                return None;
            }
            stops.push((place, color));
        }
        if stops.len() < FEWEST_STOPS {
            return None;
        }
        stops.sort_by_key(|&(place, _)| place);
        Some(Self {
            stops,
            angle,
            scaled,
            rot_with_shape: true,
        })
    }

    /// Reads a shape's gradient fill (`a:gradFill`), like [`Self::read`] except that an omitted
    /// shade element (neither `a:lin` nor `a:path`) reads as a horizontal unscaled linear
    /// gradient (`ang="0"`, `scaled="0"`).
    pub(crate) fn read_shape(
        doc: &Document,
        fill: NodeId,
        warnings: &mut Warnings<Warning>,
    ) -> Option<Self> {
        Self::read_inner(doc, fill, true, warnings)
    }

    fn read_inner(
        doc: &Document,
        fill: NodeId,
        allow_omitted_lin: bool,
        warnings: &mut Warnings<Warning>,
    ) -> Option<Self> {
        let (angle, scaled, rot_with_shape) =
            read_linear_head(doc, fill, allow_omitted_lin, warnings)?;
        let list = doc.child(fill, A, "gsLst")?;
        let mut stops = Vec::new();
        for stop in doc
            .child_elements(list)
            .filter(|&node| doc.is(node, A, "gs"))
        {
            if stops.len() == MOST_STOPS {
                return None;
            }
            let place = attribute_of(doc, stop, "pos", percentage, warnings)?;
            let (color, unread) =
                DrawColor::read_marked(doc, stop, ColorNames::DrawingMl, warnings)?;
            if !(0..=DRAWING_WHOLE).contains(&place) || unread || !color.opaque() {
                return None;
            }
            stops.push((place, color));
        }
        if stops.len() < FEWEST_STOPS {
            return None;
        }
        stops.sort_by_key(|&(place, _)| place);
        Some(Self {
            stops,
            angle,
            scaled,
            rot_with_shape,
        })
    }

    /// The color of the first stop (lowest position), used as a fallback solid fill when a
    /// caller asks for a single color.
    pub(crate) fn first_color(&self) -> Option<DrawColor> {
        self.stops.first().map(|(_, color)| color.clone())
    }

    /// Whether the gradient rotates and flips with its shape (`rotWithShape`).
    pub(crate) const fn rot_with_shape(&self) -> bool {
        self.rot_with_shape
    }

    /// Resolves the gradient's stops against `scheme`, expanding a two-color gradient along
    /// Word's smooth curve and other gradients by straight linear stops.
    pub(crate) fn resolve_stops(&self, scheme: &SchemeColors) -> Option<Vec<GradientStop>> {
        let colors = self
            .stops
            .iter()
            .map(|(place, color)| Some((*place, color.resolve(scheme)?.0)))
            .collect::<Option<Vec<_>>>()?;
        match two_colors(&colors) {
            Some(colors) => Some(curve_stops(&colors)),
            None => colors
                .iter()
                .map(|&(place, rgb)| {
                    // A place of thousandths of a percent in millionths of the axis.
                    Some(GradientStop::new(u32::try_from(place * 10).ok()?, rgb))
                })
                .collect(),
        }
    }

    /// The axis of the gradient over `corners`.
    pub(crate) fn axis_for(&self, corners: (Point, Point)) -> Option<(Point, Point)> {
        self.axis(corners)
    }

    /// The gradient item that fills `commands` (with `fill_rule`) along the gradient's axis over
    /// the box from `top_left` to `bottom_right`, its colors resolved by `scheme`.
    #[must_use]
    pub fn fill_path(
        &self,
        commands: Vec<PathCommand>,
        fill_rule: FillRule,
        corners: (Point, Point),
        scheme: &SchemeColors,
    ) -> Option<GradientItem> {
        let stops = self.resolve_stops(scheme)?;
        let axis = self.axis(corners)?;
        Some(GradientItem::new(commands, fill_rule, axis, stops))
    }

    /// The gradient item that fills the box from `top_left` to `bottom_right` with the
    /// gradient, its colors resolved by `scheme`, with each stop at its place along the axis.
    /// A gradient of two colors, two stops at the axis' ends or three whose ends have one
    /// color, takes many stops instead, which follow the smooth curve between its colors with
    /// the middle color of three in the middle, as Word paints it.
    /// The axis runs through the box's middle in the gradient's direction, from the line across
    /// it through the corner where the direction starts to the line through the opposite
    /// corner; the direction is the angle's, or, for a scaled gradient, the angle's on a unit
    /// square stretched to the box. `None` when a stop's color is a theme color that `scheme`
    /// lacks, for a scaled gradient over a box with no width and no height, and for a box too
    /// large for the arithmetic.
    #[must_use]
    pub fn item(
        &self,
        (top_left, bottom_right): (Point, Point),
        scheme: &SchemeColors,
    ) -> Option<GradientItem> {
        let stops = self.resolve_stops(scheme)?;
        let (left, top, right, bottom) = (top_left.x, top_left.y, bottom_right.x, bottom_right.y);
        let corner = |x: Length, y: Length| Point { x, y };
        let commands = vec![
            PathCommand::MoveTo(corner(left, top)),
            PathCommand::LineTo(corner(right, top)),
            PathCommand::LineTo(corner(right, bottom)),
            PathCommand::LineTo(corner(left, bottom)),
            PathCommand::Close,
        ];
        let axis = self.axis((top_left, bottom_right))?;
        Some(GradientItem::new(commands, FillRule::NonZero, axis, stops))
    }

    /// The axis of the gradient over the box from `top_left` to `bottom_right`: through the
    /// box's middle in the gradient's direction, from the line across it through the corner
    /// where the direction starts to the line through the opposite corner. The direction is
    /// the angle's, or, for a scaled gradient, the angle's on a unit square stretched to the
    /// box, which has the direction (cos ÷ width, sin ÷ height). `None` for a scaled gradient
    /// over a box with no width and no height, which has no direction, and for a box too large
    /// for the arithmetic.
    fn axis(&self, (top_left, bottom_right): (Point, Point)) -> Option<(Point, Point)> {
        let width = i128::from((bottom_right.x - top_left.x).units());
        let height = i128::from((bottom_right.y - top_left.y).units());
        let [sin, cos] = sin_cos(i128::from(self.angle) * ONE);
        let (across, down) = if self.scaled {
            (cos * height, sin * width)
        } else {
            (cos, sin)
        };
        // Only the direction counts: the larger component moves below 2^31.
        let shift = (128
            - across
                .unsigned_abs()
                .max(down.unsigned_abs())
                .leading_zeros())
        .saturating_sub(DIRECTION_BITS);
        let (across, down) = (across >> shift, down >> shift);
        let square = across * across + down * down;
        if square == 0 {
            return None;
        }
        // The axis' length times the direction's length: times the direction, over the
        // direction's square, it is the axis from its middle to its end in doubled units.
        let reach = across
            .abs()
            .checked_mul(width.abs())?
            .checked_add(down.abs().checked_mul(height.abs())?)?;
        // The ends in doubled units from the doubled middle, so that an axis along an edge ends
        // on the box's edges.
        let offset = |component: i128| Some(rounded(component.checked_mul(reach)?, square));
        let (along, onto) = (offset(across)?, offset(down)?);
        let doubled =
            |low: Length, high: Length| i128::from(low.units()) + i128::from(high.units());
        let (x, y) = (
            doubled(top_left.x, bottom_right.x),
            doubled(top_left.y, bottom_right.y),
        );
        let point = |x: i128, y: i128| {
            Some(Point {
                x: Length::from_units(i64::try_from(rounded(x, 2)).ok()?),
                y: Length::from_units(i64::try_from(rounded(y, 2)).ok()?),
            })
        };
        Some((point(x - along, y - onto)?, point(x + along, y + onto)?))
    }
}

/// The colors of a gradient of two colors at the starts of its pieces and at its end, when
/// `stops`, each a place in thousandths of a percent and a color in the order of the places,
/// make one: two stops at the axis' start and end, or three whose first lies at the start and
/// last at the end in one color, with the middle one at any place between them, which Word
/// puts in the middle. `None` for every other gradient, which Word joins by straight lines.
fn two_colors(stops: &[(i64, Rgb)]) -> Option<Vec<Rgb>> {
    match *stops {
        [(0, first), (DRAWING_WHOLE, last)] => Some(vec![first, last]),
        [(0, first), (place, middle), (DRAWING_WHOLE, last)]
            if first == last && 0 < place && place < DRAWING_WHOLE =>
        {
            Some(vec![first, middle, last])
        }
        _ => None,
    }
}

/// The stops of a gradient through `colors`, from [`two_colors`], as Word samples it: the
/// colors at the [`curve::PIECE_STEPS`] places of each piece between two colors and at the
/// end, each at the place that Word's samples of two tiles, the first mirrored, give it in the
/// second tile, which covers the box.
fn curve_stops(colors: &[Rgb]) -> Vec<GradientStop> {
    let count = curve::PIECE_STEPS * colors.len().saturating_sub(1) + 1;
    let mut stops = Vec::with_capacity(count);
    for (piece, pair) in colors.windows(2).enumerate() {
        let [from, to] =
            [pair.first(), pair.last()].map(|color| color.copied().unwrap_or(Rgb::BLACK));
        // A piece after the first starts with the color that ends the one before it.
        let first = usize::from(piece > 0);
        for step in first..=curve::PIECE_STEPS {
            let rgb = Rgb {
                r: curve::channel(from.r, to.r, step),
                g: curve::channel(from.g, to.g, step),
                b: curve::channel(from.b, to.b, step),
            };
            let place = sample_place(piece * curve::PIECE_STEPS + step, count);
            stops.push(GradientStop::new(place, rgb));
        }
    }
    stops
}

/// The place, in millionths of the axis, of the sample `index` of the `count` of a tile that
/// is the second of two over twice the axis, the first mirrored: (2 index + 1) / (2 count - 1)
/// of the axis, rounded to the nearest, so that the last sample lies at the axis' end.
fn sample_place(index: usize, count: usize) -> u32 {
    let (Ok(index), Ok(count)) = (u64::try_from(index), u64::try_from(count)) else {
        return GradientStop::END;
    };
    let (part, whole) = (2 * index + 1, (2 * count).saturating_sub(1).max(1));
    let end = u64::from(GradientStop::END);
    u32::try_from((2 * part * end + whole) / (2 * whole))
        .map_or(GradientStop::END, |place| place.min(GradientStop::END))
}

/// Reads the linear-shade `(angle, scaled)` header of a Word 2010 `w14:gradFill`, returning
/// `None` for `<w14:path>` or an out-of-range angle.
fn read_word2010_head(doc: &Document, fill: NodeId) -> Option<(i64, bool)> {
    if doc.child(fill, WORD_2010, "path").is_some() {
        return None;
    }
    let Some(shade) = doc.child(fill, WORD_2010, "lin") else {
        return Some((0, false));
    };
    let angle = match doc.attribute(shade, Some(WORD_2010), "ang") {
        Some(text) => integer(text)?,
        None => 0,
    };
    if !(0..FULL_TURN).contains(&angle) {
        return None;
    }
    let scaled = doc
        .attribute(shade, Some(WORD_2010), "scaled")
        .is_some_and(crate::boolean);
    Some((angle, scaled))
}

/// Reads the linear-shade parameters `(angle, scaled, rot_with_shape)` of `a:gradFill`,
/// returning `None` for `<a:path>`, tiled/flipped fills, out-of-range angles, or an omitted
/// `<a:lin>` when `allow_omitted_lin` is false.
fn read_linear_head(
    doc: &Document,
    fill: NodeId,
    allow_omitted_lin: bool,
    warnings: &mut Warnings<Warning>,
) -> Option<(i64, bool, bool)> {
    if doc.child(fill, A, "path").is_some() || !whole_tile(doc, fill) {
        return None;
    }
    let (angle, scaled) = match doc.child(fill, A, "lin") {
        Some(shade) => {
            let angle = integer_of(doc, shade, "ang", warnings).unwrap_or(0);
            if !(0..FULL_TURN).contains(&angle) {
                return None;
            }
            let scaled = doc
                .attribute(shade, None, "scaled")
                .is_some_and(crate::boolean);
            (angle, scaled)
        }
        None if allow_omitted_lin => (0, false),
        None => return None,
    };
    let rot_with_shape = doc
        .attribute(fill, None, "rotWithShape")
        .is_none_or(crate::boolean);
    Some((angle, scaled, rot_with_shape))
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ThemeStopColor {
    Fixed(DrawColor),
    Placeholder(PlaceholderModifiers),
}

/// A linear gradient fill defined in a theme's format scheme (`a:fillStyleLst` or
/// `a:bgFillStyleLst`), whose stops may use either concrete colors or the placeholder color
/// (`phClr`) with [`PlaceholderModifiers`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ThemeGradient {
    stops: Vec<(i64, ThemeStopColor)>,
    angle: i64,
    scaled: bool,
    rot_with_shape: bool,
}

impl ThemeGradient {
    /// Reads a drawable linear gradient fill element (`a:gradFill`) of a theme's format scheme.
    pub(crate) fn read(doc: &Document, fill: NodeId) -> Option<Self> {
        if !doc.is(fill, A, "gradFill") {
            return None;
        }
        let mut warnings = Warnings::new();
        let (angle, scaled, rot_with_shape) = read_linear_head(doc, fill, true, &mut warnings)?;
        let list = doc.child(fill, A, "gsLst")?;
        let mut stops = Vec::new();
        for stop in doc
            .child_elements(list)
            .filter(|&node| doc.is(node, A, "gs"))
        {
            if stops.len() == MOST_STOPS {
                return None;
            }
            let place = attribute_of(doc, stop, "pos", percentage, &mut warnings)?;
            if !(0..=DRAWING_WHOLE).contains(&place) {
                return None;
            }
            let color = if let Some(modifiers) =
                PlaceholderModifiers::read_child(doc, stop, &mut warnings)
            {
                if !modifiers.opaque() {
                    return None;
                }
                ThemeStopColor::Placeholder(modifiers)
            } else {
                let (color, unread) =
                    DrawColor::read_marked(doc, stop, ColorNames::DrawingMl, &mut warnings)?;
                if unread || !color.opaque() {
                    return None;
                }
                ThemeStopColor::Fixed(color)
            };
            stops.push((place, color));
        }
        if stops.len() < FEWEST_STOPS {
            return None;
        }
        stops.sort_by_key(|&(place, _)| place);
        Some(Self {
            stops,
            angle,
            scaled,
            rot_with_shape,
        })
    }

    /// Resolves this theme gradient for a shape whose `a:fillRef` holds `reference_color`.
    pub(crate) fn resolve(&self, reference_color: Option<&DrawColor>) -> Option<LinearGradient> {
        let mut stops = Vec::with_capacity(self.stops.len());
        for (place, stop) in &self.stops {
            let color = match stop {
                ThemeStopColor::Fixed(color) => color.clone(),
                ThemeStopColor::Placeholder(modifiers) => {
                    let color = reference_color?.clone().in_place_of(*modifiers);
                    if !color.opaque() {
                        return None;
                    }
                    color
                }
            };
            stops.push((*place, color));
        }
        Some(LinearGradient {
            stops,
            angle: self.angle,
            scaled: self.scaled,
            rot_with_shape: self.rot_with_shape,
        })
    }
}

/// Whether the gradient fill `fill` fills the box once, as Word paints it: without a flip
/// (`flip` missing or `none`) and with a tile of the whole box (`a:tileRect` missing, or with
/// no inset on any side).
fn whole_tile(doc: &Document, fill: NodeId) -> bool {
    let flips = doc
        .attribute(fill, None, "flip")
        .is_some_and(|flip| flip != "none");
    let tiled = doc.child(fill, A, "tileRect").is_some_and(|tile| {
        ["l", "t", "r", "b"].iter().any(|side| {
            doc.attribute(tile, None, side)
                .is_some_and(|inset| percentage(inset) != Some(0))
        })
    });
    !flips && !tiled
}
