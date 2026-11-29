//! The outer shadow of a shape. A shadow with a blur, or less than opaque, is one picture of
//! pixels before the shape: the shape's filled paths moved by the shadow's offset, blurred, in
//! the shadow's color. An opaque shadow without a blur is the shape's paths moved, in its
//! color.

#[cfg(doc)]
use f_office_drawingml::effect::OuterShadow;
use f_office_drawingml::effect::{ShadowColor, ShadowOffset};
use f_office_effects::{
    FillRule as ShadowRule, MaskFormat, MaskSource, Outline, Picture, PictureMask, PixelLength,
    Place, Scene, Segment, Shadow, Share, SoftEdge, SoftEdgeBorder,
};
use f_office_paint::{
    FillRule, Image, ImageColor, ImageFormat, ImageItem, InkConversion, Item, Opacity, PathCommand,
    PathItem, Point, Rect, Rgb, Turn,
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
        Length::ZERO,
        blur,
        ShadowColor { rgb, opacity },
    )?])
}

/// The effect picture of a glow (`a:glow`) of radius `radius` in `color` around a shape whose
/// items are `items`, which goes before the shape's items: the shape's filled paths dilated by
/// half the radius and blurred by half the radius at zero offset.
pub(super) fn glow_items(radius: Length, color: ShadowColor, items: &[Item]) -> Option<Vec<Item>> {
    if radius <= Length::ZERO || color.opacity.share() <= 0 {
        return None;
    }
    let outlines: Vec<Filled> = items.iter().filter_map(filled).collect();
    if outlines.is_empty() {
        return None;
    }
    let half = radius.div_round(2);
    let zero_offset = ShadowOffset {
        across: Length::ZERO,
        down: Length::ZERO,
    };
    let frame = picture_box(bounds(&outlines)?, zero_offset, radius)?;
    let refs: Vec<(&[PathCommand], FillRule, Length)> = outlines
        .iter()
        .map(|(commands, rule)| (commands.as_slice(), *rule, Length::ZERO))
        .collect();
    Some(vec![picture_item(
        &refs,
        None,
        frame,
        zero_offset,
        half,
        half,
        color,
    )?])
}

/// The effect picture of an outer shadow cast by a shape that also carries a glow of radius
/// `glow_radius`: dilated by half the glow radius and blurred by the quadrature sum of half the
/// glow radius and the shadow's blur radius.
pub(super) fn items_with_glow(
    blur: Length,
    offset: ShadowOffset,
    color: ShadowColor,
    glow_radius: Length,
    items: &[Item],
) -> Option<Vec<Item>> {
    if glow_radius <= Length::ZERO {
        return self::items(blur, offset, color, items);
    }
    let outlines: Vec<Filled> = items.iter().filter_map(filled).collect();
    if outlines.is_empty() {
        return None;
    }
    let half = glow_radius.div_round(2);
    let total_blur = combined_blur(half, blur);
    let grow = glow_radius.checked_add(blur.max(Length::ZERO))?;
    let frame = picture_box(bounds(&outlines)?, offset, grow)?;
    let refs: Vec<(&[PathCommand], FillRule, Length)> = outlines
        .iter()
        .map(|(commands, rule)| (commands.as_slice(), *rule, Length::ZERO))
        .collect();
    Some(vec![picture_item(
        &refs, None, frame, offset, half, total_blur, color,
    )?])
}

/// Integer Euclidean norm `round(sqrt(first^2 + second^2))` for non-negative blur radii.
pub(super) fn combined_blur(first: Length, second: Length) -> Length {
    let a = i128::from(first.units().max(0));
    let b = i128::from(second.units().max(0));
    let sum = a * a + b * b;
    let root = sum.isqrt();
    let rounded = if sum > root * root + root {
        root + 1
    } else {
        root
    };
    Length::from_units(i64::try_from(rounded).unwrap_or(i64::MAX))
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
    masked_picture_effect(
        covered,
        line,
        mask,
        offset,
        (Length::ZERO, blur, blur),
        color,
    )
}

/// The effect picture of a glow (`a:glow`) of `radius` in `color` cast by a raster picture's
/// alpha mask (`mask`) together with its optional border `line`.
pub(super) fn masked_picture_glow(
    covered: Edges<Length>,
    line: Option<&Item>,
    mask: MaskPlacement,
    radius: Length,
    color: ShadowColor,
) -> Option<Item> {
    if radius <= Length::ZERO || color.opacity.share() <= 0 {
        return None;
    }
    let half = radius.div_round(2);
    masked_picture_effect(
        covered,
        line,
        mask,
        ShadowOffset {
            across: Length::ZERO,
            down: Length::ZERO,
        },
        (half, half, radius),
        color,
    )
}

/// The effect picture of an outer shadow cast by a raster picture that also carries a glow of
/// `glow_radius`.
pub(super) fn masked_picture_with_glow(
    covered: Edges<Length>,
    line: Option<&Item>,
    mask: MaskPlacement,
    offset: ShadowOffset,
    blur: Length,
    glow_radius: Length,
    color: ShadowColor,
) -> Option<Item> {
    if glow_radius <= Length::ZERO {
        return masked_picture(covered, line, mask, offset, blur, color);
    }
    let half = glow_radius.div_round(2);
    let total_blur = combined_blur(half, blur);
    let grow = glow_radius.checked_add(blur.max(Length::ZERO))?;
    masked_picture_effect(covered, line, mask, offset, (half, total_blur, grow), color)
}

fn masked_picture_effect(
    covered: Edges<Length>,
    line: Option<&Item>,
    mask: MaskPlacement,
    offset: ShadowOffset,
    (dilate, blur, grow): (Length, Length, Length),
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
    let frame = picture_box(union, offset, grow)?;
    let refs: Vec<(&[PathCommand], FillRule, Length)> = line_outline
        .iter()
        .map(|(commands, rule)| (commands.as_slice(), *rule, Length::ZERO))
        .collect();
    picture_item(&refs, Some(mask), frame, offset, dilate, blur, color)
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
    stroked_effect_picture(
        commands,
        fill_rule,
        stroke_width,
        offset,
        (Length::ZERO, blur, blur),
        color,
    )
}

/// The effect picture of a dilated and blurred effect (text glow or shadow of glowing text)
/// cast by `commands` (filled by `fill_rule` and stroked by `stroke_width`), moved by `offset`,
/// dilated by `dilate`, blurred by `blur`, grown by `grow` around the stroked bounds, in `color`.
pub(super) fn stroked_effect_picture(
    commands: &[PathCommand],
    fill_rule: FillRule,
    stroke_width: Length,
    offset: ShadowOffset,
    (dilate, blur, grow): (Length, Length, Length),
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
    let frame = picture_box(grown, offset, grow)?;
    picture_item(
        &[(commands, fill_rule, stroke_width.max(Length::ZERO))],
        None,
        frame,
        offset,
        dilate,
        blur,
        color,
    )
}

/// Inputs to [`soft_edge_picture`]: source raster bytes, picture frame, crop, optional outside
/// border `(color, width)`, color effects, opacity, turn, and soft-edge radius.
pub(super) struct SoftEdgePlacement<'a> {
    pub(super) format: MaskFormat,
    pub(super) data: &'a [u8],
    pub(super) shown: Edges<Length>,
    pub(super) crop: Edges<i64>,
    pub(super) border: Option<(Rgb, Length)>,
    pub(super) clip: Option<(Vec<PathCommand>, FillRule)>,
    pub(super) opacity: Opacity,
    pub(super) color: ImageColor,
    pub(super) turn: Option<Turn>,
    pub(super) radius: Length,
}

/// Converts `(w_len, h_len)` into `200 ppi` pixel dimensions when within [`f_office_paint::MAX_DECODED_BYTES`].
fn soft_edge_pixels(w_len: Length, h_len: Length) -> Option<(u32, u32)> {
    if w_len <= Length::ZERO || h_len <= Length::ZERO {
        return None;
    }
    let ppi = i128::from(SHADOW_PIXELS_PER_INCH);
    let inch = i128::from(Length::UNITS_PER_INCH);
    let ceil_px = |side: Length| {
        let count = ((i128::from(side.units()) * ppi + inch - 1) / inch).max(1);
        u32::try_from(count).ok()
    };
    let (w_px, h_px) = (ceil_px(w_len)?, ceil_px(h_len)?);
    let bytes_per_pixel = u64::from(u32::BITS / u8::BITS);
    let bytes = u64::from(w_px)
        .checked_mul(u64::from(h_px))?
        .checked_mul(bytes_per_pixel)?;
    (bytes <= f_office_paint::MAX_DECODED_BYTES).then_some((w_px, h_px))
}

/// Pixel dimensions `(w_px, h_px)` and centered page box for a soft-edged picture expanded by `bw`
/// on each side at [`SHADOW_PIXELS_PER_INCH`].
fn soft_edge_frame(shown: Edges<Length>, bw: Length) -> Option<((u32, u32), Edges<Length>)> {
    let expanded = Edges {
        left: shown.left.checked_sub(bw)?,
        top: shown.top.checked_sub(bw)?,
        right: shown.right.checked_add(bw)?,
        bottom: shown.bottom.checked_add(bw)?,
    };
    let (w_len, h_len) = (expanded.width(), expanded.height());
    let (w_px, h_px) = soft_edge_pixels(w_len, h_len)?;
    let ppi = i128::from(SHADOW_PIXELS_PER_INCH);
    let inch = i128::from(Length::UNITS_PER_INCH);
    let px_to_len = |px: u32| {
        let units = div_round_i128(i128::from(px) * inch, ppi);
        i64::try_from(units).ok().map(Length::from_units)
    };
    let (draw_w, draw_h) = (px_to_len(w_px)?, px_to_len(h_px)?);
    let draw_left = expanded.left.checked_sub((draw_w - w_len).div_round(2))?;
    let draw_top = expanded.top.checked_sub((draw_h - h_len).div_round(2))?;
    let placed = Edges::placed(draw_left, draw_top, draw_w, draw_h)?;
    Some(((w_px, h_px), placed))
}

/// Validates and converts `crop` to signed 32-bit shares when a positive visible slice remains.
fn soft_edge_crop(crop: Edges<i64>) -> Option<[i32; 4]> {
    if DRAWING_WHOLE - crop.left - crop.right <= 0 || DRAWING_WHOLE - crop.top - crop.bottom <= 0 {
        return None;
    }
    Some([
        i32::try_from(crop.left).ok()?,
        i32::try_from(crop.top).ok()?,
        i32::try_from(crop.right).ok()?,
        i32::try_from(crop.bottom).ok()?,
    ])
}

/// Computes `(erode, blur)` pixel lengths for a soft edge of `radius` at [`SHADOW_PIXELS_PER_INCH`].
fn soft_edge_radii(radius: Length) -> Option<(PixelLength, PixelLength)> {
    let ppi = i128::from(SHADOW_PIXELS_PER_INCH);
    let inch = i128::from(Length::UNITS_PER_INCH);
    let parts = blur_parts(radius);
    let erode_whole = (i128::from(radius.units()) * ppi / (inch * parts)) * parts;
    let erode = PixelLength::ratio(i64::try_from(erode_whole).ok()?, 1)?;
    let (spread, over) = SHADOW_BLUR_SPREAD;
    let blur = PixelLength::ratio(
        radius
            .units()
            .checked_mul(SHADOW_PIXELS_PER_INCH)?
            .checked_mul(spread)?,
        Length::UNITS_PER_INCH.checked_mul(over)?,
    )?;
    Some((erode, blur))
}

/// One effect picture ([`Scene::SoftEdge`]) for a raster picture with `a:softEdge`, sampled at
/// [`SHADOW_PIXELS_PER_INCH`] over the picture's shown box expanded by any solid outside border.
pub(super) fn soft_edge_picture(spec: SoftEdgePlacement<'_>) -> Option<Item> {
    if spec.radius <= Length::ZERO {
        return None;
    }
    let crop = soft_edge_crop(spec.crop)?;
    let bw = spec
        .border
        .map_or(Length::ZERO, |(_, w)| w.max(Length::ZERO));
    let ((w_px, h_px), placed) = soft_edge_frame(spec.shown, bw)?;
    let (erode, blur) = soft_edge_radii(spec.radius)?;
    let border = match spec.border {
        Some((rgb, _)) => Some(SoftEdgeBorder {
            width: PixelLength::ratio(
                bw.units().checked_mul(SHADOW_PIXELS_PER_INCH)?,
                Length::UNITS_PER_INCH,
            )?,
            color: [rgb.r, rgb.g, rgb.b],
        }),
        None => None,
    };
    let clip = match spec.clip {
        Some((commands, rule)) => Some(soft_edge_clip(&commands, rule, placed, (w_px, h_px))?),
        None => None,
    };
    let picture = Picture {
        width: w_px,
        height: h_px,
        scene: Scene::SoftEdge(SoftEdge {
            format: spec.format,
            data: spec.data.to_vec(),
            crop,
            border,
            clip,
            erode,
            blur,
        }),
    };
    Some(Item::Image(ImageItem {
        x: placed.left,
        y: placed.top,
        width: placed.width(),
        height: placed.height(),
        clip: None,
        turn: spec.turn,
        image: Image {
            format: ImageFormat::EffectPicture,
            data: picture.encode().into(),
            opacity: spec.opacity,
            color: spec.color,
            inks: InkConversion::EmbeddedProfile,
        },
    }))
}

/// Converts a page-space clip path into an effect-picture [`Outline`] over `placed` of `size` px.
fn soft_edge_clip(
    commands: &[PathCommand],
    rule: FillRule,
    placed: Edges<Length>,
    (w_px, h_px): (u32, u32),
) -> Option<Outline> {
    let place = |point: Point| {
        let at = |value: Length, first: Length, side: Length, count: u32| {
            PixelLength::ratio(
                (value.units() - first.units()).checked_mul(i64::from(count))?,
                side.units(),
            )
        };
        Some(Place {
            x: at(point.x, placed.left, placed.width(), w_px)?,
            y: at(point.y, placed.top, placed.height(), h_px)?,
        })
    };
    Some(Outline {
        segments: segments(commands, &place)?,
        rule: match rule {
            FillRule::NonZero => ShadowRule::NonZero,
            FillRule::EvenOdd => ShadowRule::EvenOdd,
        },
        stroke: PixelLength::ZERO,
    })
}

/// One effect picture ([`Scene::Shadow`]) of `outlines` (each with its fill rule and stroke
/// width) and an optional raster picture `mask`, placed inside `frame`, moved by `offset`,
/// blurred by `blur`, in `color`.
fn picture_item(
    outlines: &[(&[PathCommand], FillRule, Length)],
    mask: Option<MaskPlacement>,
    frame: Edges<Length>,
    offset: ShadowOffset,
    dilate: Length,
    blur: Length,
    ShadowColor { rgb, opacity }: ShadowColor,
) -> Option<Item> {
    let parts = blur_parts(blur.max(dilate));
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
    let outlines = build_outlines(outlines, inch_units, &place)?;
    let (spread, over) = SHADOW_BLUR_SPREAD;
    let sigma = PixelLength::ratio(
        blur.units()
            .checked_mul(SHADOW_PIXELS_PER_INCH)?
            .checked_mul(spread)?,
        inch_units.checked_mul(over)?,
    )?;
    let dilate_px = to_pixel_length(dilate, inch_units)?;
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
            dilate: dilate_px,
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

/// Converts a positive page length to effect-picture pixels at `SHADOW_PIXELS_PER_INCH / parts`.
fn to_pixel_length(length: Length, inch_units: i64) -> Option<PixelLength> {
    if length <= Length::ZERO {
        return Some(PixelLength::ZERO);
    }
    PixelLength::ratio(
        length.units().checked_mul(SHADOW_PIXELS_PER_INCH)?,
        inch_units,
    )
}

/// Converts page-space outlines and stroke widths to effect-picture [`Outline`] values.
fn build_outlines(
    outlines: &[(&[PathCommand], FillRule, Length)],
    inch_units: i64,
    place: &impl Fn(Point) -> Option<Place>,
) -> Option<Vec<Outline>> {
    outlines
        .iter()
        .map(|&(commands, rule, stroke_width)| {
            let stroke = to_pixel_length(stroke_width, inch_units)?;
            Some(Outline {
                segments: segments(commands, place)?,
                rule: match rule {
                    FillRule::NonZero => ShadowRule::NonZero,
                    FillRule::EvenOdd => ShadowRule::EvenOdd,
                },
                stroke,
            })
        })
        .collect()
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
