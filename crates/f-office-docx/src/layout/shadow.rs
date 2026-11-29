//! The outer shadow of a shape. A shadow with a blur, or less than opaque, is one picture of
//! pixels before the shape: the shape's filled paths moved by the shadow's offset, blurred, in
//! the shadow's color. An opaque shadow without a blur is the shape's paths moved, in its
//! color.

#[cfg(doc)]
use f_office_drawingml::effect::OuterShadow;
use f_office_drawingml::effect::{ShadowColor, ShadowOffset};
use f_office_effects::{
    FillRule as ShadowRule, MaskSource, Outline, Picture, PictureMask, PixelLength, Place, Scene,
    Segment, Shadow, Share,
};
use f_office_paint::{
    FillRule, Image, ImageColor, ImageFormat, ImageItem, InkConversion, Item, Opacity, PathCommand,
    PathItem, Point, Rect,
};
use f_office_units::scale::DRAWING_WHOLE;
use f_office_units::{Edges, Length, div_round, div_round_i128};

use crate::params::{
    SHADOW_BLUR_PIXELS, SHADOW_BLUR_SPREAD, SHADOW_BOX_ROOM, SHADOW_BOX_STEP,
    SHADOW_PIXELS_PER_INCH,
};

/// One filled outline of a shape: its commands and its rule.
type Filled = (Vec<PathCommand>, FillRule);

/// The items of an outer shadow of the blur radius `blur` that lies `offset` right of and below
/// a shape whose items are `items` ([`OuterShadow`]), in the shadow's color and opacity
/// `color`, which go before the shape's items. The shape casts its filled
/// paths and rectangles. An opaque shadow without a blur is each of them moved by the
/// shadow's offset, in its color. Another shadow is one effect picture ([`Scene::Shadow`]):
/// its box is the outline's bounds moved by the offset, each edge rounded to the nearest
/// [`SHADOW_BOX_STEP`] and grown by the blur radius rounded up to whole steps and
/// [`SHADOW_BOX_ROOM`] more; its pixels are the box's at [`SHADOW_PIXELS_PER_INCH`] over the
/// least whole number that lets the blur radius span at most [`SHADOW_BLUR_PIXELS`], rounded;
/// and its blur has a standard deviation of [`SHADOW_BLUR_SPREAD`] of the radius. `None` when
/// the items cast nothing, or a place leaves the range of a length or of a picture.
pub(super) fn items(
    blur: Length,
    offset: ShadowOffset,
    ShadowColor { rgb, opacity }: ShadowColor,
    items: &[Item],
) -> Option<Vec<Item>> {
    let outlines: Vec<Filled> = items.iter().filter_map(filled).collect();
    if outlines.is_empty() {
        return None;
    }
    if blur <= Length::ZERO && opacity == Opacity::FULL {
        return Some(
            outlines
                .into_iter()
                .map(|(commands, fill_rule)| {
                    Item::Path(PathItem {
                        commands: commands.iter().map(|c| moved(*c, offset)).collect(),
                        color: rgb,
                        fill_rule,
                    })
                })
                .collect(),
        );
    }
    let frame = picture_box(bounds(&outlines)?, offset, blur)?;
    let refs: Vec<(&[PathCommand], FillRule, Length)> = outlines
        .iter()
        .map(|(commands, rule)| (commands.as_slice(), *rule, Length::ZERO))
        .collect();
    Some(vec![picture_item(
        &refs,
        None,
        frame,
        offset,
        blur,
        ShadowColor { rgb, opacity },
    )?])
}

/// The placement of a raster picture's alpha mask on the page before a shadow's offset.
pub(super) struct MaskPlacement {
    /// Whether the picture is opaque inside its bounds or carries an encoded raster file.
    pub(super) source: MaskSource,
    /// The picture's own opacity (`a:alphaModFix`).
    pub(super) opacity: Opacity,
    /// The top-left, top-right, and bottom-left corners of the whole uncropped image after the
    /// picture's turn.
    pub(super) corners: [Point; 3],
    /// The picture's crop (`a:srcRect`) in thousandths of a percent.
    pub(super) crop: Edges<i64>,
}

/// The effect picture of an outer shadow cast by a raster picture's alpha mask (`mask`), whose
/// visible box on the page is `covered`, together with its optional border `line`, moved by
/// `offset`, blurred by `blur`, in `color`. Always produces an effect picture (even for sharp
/// opaque shadows).
pub(super) fn masked_picture(
    covered: Edges<Length>,
    line: Option<&Item>,
    mask: MaskPlacement,
    offset: ShadowOffset,
    blur: Length,
    color: ShadowColor,
) -> Option<Item> {
    let line_outline = line.and_then(filled);
    let mut union = covered;
    if let Some(ref outline) = line_outline
        && let Some(line_bounds) = bounds(std::slice::from_ref(outline))
    {
        union = Edges {
            left: union.left.min(line_bounds.left),
            top: union.top.min(line_bounds.top),
            right: union.right.max(line_bounds.right),
            bottom: union.bottom.max(line_bounds.bottom),
        };
    }
    let frame = picture_box(union, offset, blur)?;
    let refs: Vec<(&[PathCommand], FillRule, Length)> = line_outline
        .iter()
        .map(|(commands, rule)| (commands.as_slice(), *rule, Length::ZERO))
        .collect();
    picture_item(&refs, Some(mask), frame, offset, blur, color)
}

/// The effect picture of a shadow cast by `commands` (filled by `fill_rule` and stroked along
/// the contours by `stroke_width`), moved by `offset`, blurred by `blur`, in `color`: its box is
/// the exact curve bounds of `commands` grown on each side by half `stroke_width`, rounded to
/// [`SHADOW_BOX_STEP`] and grown by `blur` rounded up to whole steps and [`SHADOW_BOX_ROOM`]
/// more, at [`SHADOW_PIXELS_PER_INCH`] over the least whole number that lets `blur` span at most
/// [`SHADOW_BLUR_PIXELS`]. `None` when `commands` has no points or a place leaves the range of a
/// length or picture.
pub(super) fn stroked_picture(
    commands: &[PathCommand],
    fill_rule: FillRule,
    stroke_width: Length,
    offset: ShadowOffset,
    blur: Length,
    color: ShadowColor,
) -> Option<Item> {
    let ink = exact_bounds(commands)?;
    let half = stroke_width.max(Length::ZERO).div_toward_zero(2);
    let grown = Edges {
        left: ink.left - half,
        top: ink.top - half,
        right: ink.right + half,
        bottom: ink.bottom + half,
    };
    let frame = picture_box(grown, offset, blur)?;
    picture_item(
        &[(commands, fill_rule, stroke_width.max(Length::ZERO))],
        None,
        frame,
        offset,
        blur,
        color,
    )
}

/// One effect picture ([`Scene::Shadow`]) of `outlines` (each with its fill rule and stroke
/// width) and an optional raster picture `mask`, placed inside `frame`, moved by `offset`,
/// blurred by `blur`, in `color`.
fn picture_item(
    outlines: &[(&[PathCommand], FillRule, Length)],
    mask: Option<MaskPlacement>,
    frame: Edges<Length>,
    offset: ShadowOffset,
    blur: Length,
    ShadowColor { rgb, opacity }: ShadowColor,
) -> Option<Item> {
    let parts = blur_parts(blur);
    let per_inch = i128::from(SHADOW_PIXELS_PER_INCH);
    let inch = i128::from(Length::UNITS_PER_INCH) * parts;
    let pixels = |side: Length| {
        let count = div_round_i128(i128::from(side.units()) * per_inch, inch).max(1);
        u32::try_from(count).ok()
    };
    let size = (pixels(frame.width())?, pixels(frame.height())?);
    let place = |point: Point| {
        let at = |value: Length, moved: Length, first: Length, side: Length, count: u32| {
            let from_first = value.units() + moved.units() - first.units();
            PixelLength::ratio(from_first.checked_mul(i64::from(count))?, side.units())
        };
        Some(Place {
            x: at(point.x, offset.across, frame.left, frame.width(), size.0)?,
            y: at(point.y, offset.down, frame.top, frame.height(), size.1)?,
        })
    };
    let inch_units = Length::UNITS_PER_INCH.checked_mul(i64::try_from(parts).ok()?)?;
    let outlines = outlines
        .iter()
        .map(|&(commands, rule, stroke_width)| {
            let stroke = if stroke_width > Length::ZERO {
                PixelLength::ratio(
                    stroke_width.units().checked_mul(SHADOW_PIXELS_PER_INCH)?,
                    inch_units,
                )?
            } else {
                PixelLength::ZERO
            };
            Some(Outline {
                segments: segments(commands, &place)?,
                rule: match rule {
                    FillRule::NonZero => ShadowRule::NonZero,
                    FillRule::EvenOdd => ShadowRule::EvenOdd,
                },
                stroke,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let (spread, over) = SHADOW_BLUR_SPREAD;
    let sigma = PixelLength::ratio(
        blur.units()
            .checked_mul(SHADOW_PIXELS_PER_INCH)?
            .checked_mul(spread)?,
        inch_units.checked_mul(over)?,
    )?;
    let mask = match mask {
        Some(mask) => Some(place_mask(mask, &place)?),
        None => None,
    };
    let picture = Picture {
        width: size.0,
        height: size.1,
        scene: Scene::Shadow(Shadow {
            outlines,
            mask,
            blur: sigma,
            color: [rgb.r, rgb.g, rgb.b],
            opacity: Share::ratio(opacity.share(), DRAWING_WHOLE)?,
        }),
    };
    Some(Item::Image(ImageItem {
        x: frame.left,
        y: frame.top,
        width: frame.width(),
        height: frame.height(),
        clip: None,
        turn: None,
        image: Image {
            format: ImageFormat::EffectPicture,
            data: picture.encode().into(),
            opacity: Opacity::FULL,
            color: ImageColor::Original,
            inks: InkConversion::EmbeddedProfile,
        },
    }))
}

/// Converts a page-space [`MaskPlacement`] into shadow-picture pixel coordinates via `place`.
fn place_mask(mask: MaskPlacement, place: &impl Fn(Point) -> Option<Place>) -> Option<PictureMask> {
    let [origin, across, down] = mask.corners;
    let crop_min = |share: i64| Share::ratio(share.clamp(0, DRAWING_WHOLE), DRAWING_WHOLE);
    let crop_max = |share: i64| {
        Share::ratio(
            (DRAWING_WHOLE - share).clamp(0, DRAWING_WHOLE),
            DRAWING_WHOLE,
        )
    };
    Some(PictureMask {
        source: mask.source,
        opacity: Share::ratio(mask.opacity.share(), DRAWING_WHOLE)?,
        origin: place(origin)?,
        across: place(across)?,
        down: place(down)?,
        clip: [
            crop_min(mask.crop.left)?,
            crop_min(mask.crop.top)?,
            crop_max(mask.crop.right)?,
            crop_max(mask.crop.bottom)?,
        ],
    })
}

/// The filled outline of a shape's item: a path's, a gradient's or a rectangle's; `None` for
/// another item.
fn filled(item: &Item) -> Option<Filled> {
    match item {
        Item::Path(path) => Some((path.commands.clone(), path.fill_rule)),
        Item::Gradient(gradient) => Some((gradient.commands.clone(), gradient.fill_rule)),
        Item::Rect(Rect {
            x,
            y,
            width,
            height,
            ..
        }) => {
            let corner = |dx: Length, dy: Length| Point {
                x: *x + dx,
                y: *y + dy,
            };
            let zero = Length::ZERO;
            Some((
                vec![
                    PathCommand::MoveTo(corner(zero, zero)),
                    PathCommand::LineTo(corner(*width, zero)),
                    PathCommand::LineTo(corner(*width, *height)),
                    PathCommand::LineTo(corner(zero, *height)),
                    PathCommand::Close,
                ],
                FillRule::NonZero,
            ))
        }
        Item::Glyphs(_) | Item::Image(_) | Item::Group(_) => None,
    }
}

/// `command` moved by `offset`.
fn moved(command: PathCommand, offset: ShadowOffset) -> PathCommand {
    let to = |point: Point| Point {
        x: point.x + offset.across,
        y: point.y + offset.down,
    };
    match command {
        PathCommand::MoveTo(point) => PathCommand::MoveTo(to(point)),
        PathCommand::LineTo(point) => PathCommand::LineTo(to(point)),
        PathCommand::QuadTo(control, point) => PathCommand::QuadTo(to(control), to(point)),
        PathCommand::CubicTo(first, second, point) => {
            PathCommand::CubicTo(to(first), to(second), to(point))
        }
        PathCommand::Close => PathCommand::Close,
    }
}

/// The points of a command, its control points with its end.
fn points(command: &PathCommand) -> Vec<Point> {
    match *command {
        PathCommand::MoveTo(point) | PathCommand::LineTo(point) => vec![point],
        PathCommand::QuadTo(control, point) => vec![control, point],
        PathCommand::CubicTo(first, second, point) => vec![first, second, point],
        PathCommand::Close => Vec::new(),
    }
}

/// The bounds of the points of `outlines`, their control points among them, or `None` when
/// they have none.
fn bounds(outlines: &[Filled]) -> Option<Edges<Length>> {
    let mut all = outlines
        .iter()
        .flat_map(|(commands, _)| commands.iter().flat_map(points));
    let first = all.next()?;
    Some(all.fold(
        Edges {
            left: first.x,
            top: first.y,
            right: first.x,
            bottom: first.y,
        },
        |edges, point| Edges {
            left: edges.left.min(point.x),
            top: edges.top.min(point.y),
            right: edges.right.max(point.x),
            bottom: edges.bottom.max(point.y),
        },
    ))
}

/// The bounds of `commands`, taking the turning points of quadratic curves rather than their
/// control points, or `None` when `commands` has no points.
fn exact_bounds(commands: &[PathCommand]) -> Option<Edges<Length>> {
    let mut box_ = None::<Edges<Length>>;
    let mut take = |x: Length, y: Length| {
        box_ = Some(match box_ {
            None => Edges {
                left: x,
                top: y,
                right: x,
                bottom: y,
            },
            Some(edges) => Edges {
                left: edges.left.min(x),
                top: edges.top.min(y),
                right: edges.right.max(x),
                bottom: edges.bottom.max(y),
            },
        });
    };
    let mut at = None;
    for command in commands {
        match *command {
            PathCommand::MoveTo(p) | PathCommand::LineTo(p) => {
                take(p.x, p.y);
                at = Some(p);
            }
            PathCommand::QuadTo(control, end) => {
                if let Some(start) = at {
                    if let Some(x) = super::text_path::curve_extreme([
                        start.x.units(),
                        control.x.units(),
                        end.x.units(),
                    ]) {
                        take(Length::from_units(x), end.y);
                    }
                    if let Some(y) = super::text_path::curve_extreme([
                        start.y.units(),
                        control.y.units(),
                        end.y.units(),
                    ]) {
                        take(end.x, Length::from_units(y));
                    }
                }
                take(end.x, end.y);
                at = Some(end);
            }
            PathCommand::CubicTo(first, second, end) => {
                for p in [first, second, end] {
                    take(p.x, p.y);
                }
                at = Some(end);
            }
            PathCommand::Close => {}
        }
    }
    box_
}

/// The box of a shadow's picture for an outline of `bounds`, moved by `offset`, blurred by the
/// radius `blur`, as [`items`] says. `None` when the box has no width or height.
fn picture_box(bounds: Edges<Length>, offset: ShadowOffset, blur: Length) -> Option<Edges<Length>> {
    let step = SHADOW_BOX_STEP.units();
    let grow = (blur.units().max(0) + step - 1) / step + SHADOW_BOX_ROOM;
    let edge = |value: Length, moved: Length, out: i64| {
        Length::from_units((div_round(value.units() + moved.units(), step) + out) * step)
    };
    let frame = Edges {
        left: edge(bounds.left, offset.across, -grow),
        top: edge(bounds.top, offset.down, -grow),
        right: edge(bounds.right, offset.across, grow),
        bottom: edge(bounds.bottom, offset.down, grow),
    };
    (frame.width() > Length::ZERO && frame.height() > Length::ZERO).then_some(frame)
}

/// The least whole number of parts of [`SHADOW_PIXELS_PER_INCH`] that lets the blur radius
/// `blur` span at most [`SHADOW_BLUR_PIXELS`] pixels, at least 1.
fn blur_parts(blur: Length) -> i128 {
    let span = i128::from(SHADOW_BLUR_PIXELS) * i128::from(Length::UNITS_PER_INCH);
    let reach = i128::from(blur.units().max(0)) * i128::from(SHADOW_PIXELS_PER_INCH);
    ((reach + span - 1) / span).max(1)
}

/// The pieces of the outline of `commands` at the places that `place` gives. `None` when a
/// place does not fit.
fn segments(
    commands: &[PathCommand],
    place: &impl Fn(Point) -> Option<Place>,
) -> Option<Vec<Segment>> {
    commands
        .iter()
        .map(|command| {
            Some(match *command {
                PathCommand::MoveTo(point) => Segment::MoveTo(place(point)?),
                PathCommand::LineTo(point) => Segment::LineTo(place(point)?),
                PathCommand::QuadTo(control, point) => {
                    Segment::QuadTo(place(control)?, place(point)?)
                }
                PathCommand::CubicTo(first, second, point) => {
                    Segment::CubicTo(place(first)?, place(second)?, place(point)?)
                }
                PathCommand::Close => Segment::Close,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
