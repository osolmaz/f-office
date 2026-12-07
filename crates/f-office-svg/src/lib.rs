//! Vector SVG lowering into [`f_office_paint::Item`] display-list primitives and [`SvgText`] runs.
//!
//! Uses pure-Rust `usvg` with external resource resolution disabled (only bounded inline PNG/JPEG
//! `data:` URIs are accepted) and explicit limits on input size, node count, and tree depth.
//! Coordinates are evaluated in SVG user space and rounded once when emitted into display-list
//! integer units ([`Length`]).

mod lower;
mod text;

use std::fmt;
use std::sync::Arc;

use f_office_paint::{GroupClip, ImageColor, Item, Opacity, Rgb, Turn};
use f_office_units::Length;
use usvg::{ImageHrefResolver, ImageKind, Options, Tree};

/// Maximum raw byte length of an SVG or SVGZ input accepted by [`inspect`] and [`play`].
pub const MAX_SVG_BYTES: usize = 8 * 1024 * 1024;

/// Maximum number of SVG tree nodes visited during one [`play`] call.
pub const MAX_SVG_NODES: usize = 50_000;

/// Maximum nesting depth of groups, clips, and XML elements traversed during parsing and lowering.
pub const MAX_SVG_DEPTH: u32 = 64;

/// Maximum byte length of one inline `data:image/...;base64,...` image embedded inside an SVG.
pub const MAX_EMBEDDED_IMAGE_BYTES: usize = 8 * 1024 * 1024;

/// Target rectangle on the page into which an SVG viewport is mapped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// Left edge of the uncropped SVG viewport on the page.
    pub x: Length,
    /// Top edge of the uncropped SVG viewport on the page.
    pub y: Length,
    /// Width of the uncropped SVG viewport on the page.
    pub width: Length,
    /// Height of the uncropped SVG viewport on the page.
    pub height: Length,
}

/// Optional picture-level modifiers applied while lowering an SVG into a [`Frame`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PlayOptions {
    /// Alpha multiplier applied to all painted fills, strokes, and text.
    pub opacity: Opacity,
    /// Color effect (such as grayscale or brightness/contrast) applied to painted colors.
    pub color: ImageColor,
    /// Optional 2x2 rotation/flip matrix applied around `pivot` (or the frame center when `None`).
    pub turn: Option<Turn>,
    /// Pivot point for `turn` in page coordinates; defaults to the center of `Frame`.
    pub pivot: Option<(Length, Length)>,
    /// Whether internal SVG transparency (`opacity`, `fill-opacity`, `stroke-opacity`,
    /// `stop-opacity` below `1.0`) may be blended against white. Callers with a paired raster
    /// fallback can set this to `false` so SVGs needing real alpha compositing fall back cleanly.
    pub allow_opaque_blend: bool,
    /// Whether `<linearGradient>` paints are lowered to axial [`f_office_paint::Item::Gradient`]
    /// items. Callers with a paired raster fallback can set this to `false` to match rasterized
    /// gradient exports.
    pub allow_gradients: bool,
}

impl Default for PlayOptions {
    fn default() -> Self {
        Self {
            opacity: Opacity::FULL,
            color: ImageColor::Original,
            turn: None,
            pivot: None,
            allow_opaque_blend: true,
            allow_gradients: true,
        }
    }
}

impl PlayOptions {
    /// Creates default playback options (opaque, original colors, upright).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the picture opacity multiplier.
    #[must_use]
    pub fn with_opacity(mut self, opacity: Opacity) -> Self {
        self.opacity = opacity;
        self
    }

    /// Sets the picture color effect.
    #[must_use]
    pub fn with_color(mut self, color: ImageColor) -> Self {
        self.color = color;
        self
    }

    /// Sets a rotation/flip transform around `pivot` in page coordinates.
    #[must_use]
    pub fn with_turn(mut self, turn: Turn, pivot: (Length, Length)) -> Self {
        self.turn = Some(turn);
        self.pivot = Some(pivot);
        self
    }

    /// Sets whether internal SVG transparency may be approximated by blending against white.
    #[must_use]
    pub fn with_allow_opaque_blend(mut self, allow: bool) -> Self {
        self.allow_opaque_blend = allow;
        self
    }

    /// Sets whether `<linearGradient>` paints are lowered to axial gradients or rejected.
    #[must_use]
    pub fn with_allow_gradients(mut self, allow: bool) -> Self {
        self.allow_gradients = allow;
        self
    }
}

/// Horizontal text anchor for an [`SvgText`] run (`text-anchor` attribute).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum TextAnchor {
    /// Baseline origin sits at the start (left edge for LTR) of the text.
    #[default]
    Start,
    /// Baseline origin sits at the horizontal center of the text.
    Middle,
    /// Baseline origin sits at the end (right edge for LTR) of the text.
    End,
}

/// A text run extracted from an SVG `<text>` element for the format crate to shape with its fonts.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SvgText {
    /// UTF-8 text content.
    pub text: String,
    /// Requested font family name (first family in `font-family`).
    pub family: String,
    /// Font size in display-list units.
    pub size: Length,
    /// Whether the run requests bold weight (`>= 600` or `bold`).
    pub bold: bool,
    /// Whether the run requests italic or oblique style.
    pub italic: bool,
    /// Fill color after opacity and color effects.
    pub color: Rgb,
    /// Baseline anchor x coordinate in display-list units.
    pub x: Length,
    /// Baseline anchor y coordinate in display-list units.
    pub y: Length,
    /// Horizontal alignment relative to `(x, y)`.
    pub anchor: TextAnchor,
    /// Optional rotation/flip applied to the glyph run.
    pub turn: Option<Turn>,
}

/// One lowered drawing produced from an SVG tree.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Drawing {
    /// A display-list item (`Path`, `Gradient`, or `Image`).
    Item(Item),
    /// A text run to be shaped by the format crate.
    Text(SvgText),
    /// Child drawings clipped to `clip`.
    Clipped(Clipped),
}

/// Lowered drawings visible only inside `clip`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Clipped {
    /// Clip path in page display-list coordinates.
    pub clip: GroupClip,
    /// Clipped child drawings in painting order.
    pub drawings: Vec<Drawing>,
}

/// Natural viewport dimensions of an SVG document in CSS pixels (96 DPI).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SvgInfo {
    /// Viewport width in CSS pixels (`> 0`).
    pub width_px: f32,
    /// Viewport height in CSS pixels (`> 0`).
    pub height_px: f32,
}

impl SvgInfo {
    /// Rounded pixel dimensions `(width, height)` clamped to at least `1` pixel per side.
    #[must_use]
    pub fn pixels_rounded(self) -> (u32, u32) {
        let round = |value: f32| -> u32 {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "clamped to 1.0..=u32::MAX"
            )]
            let px = value.round().clamp(1.0, 16_777_215.0) as u32;
            px
        };
        (round(self.width_px), round(self.height_px))
    }
}

/// Failure returned by [`inspect`] or [`play`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SvgError {
    /// Input exceeds [`MAX_SVG_BYTES`].
    TooLarge,
    /// Input is not valid SVG/SVGZ XML or has zero viewport dimensions.
    Parse,
    /// SVG uses a feature not supported by the vector lowerer (such as filters, masks, or
    /// patterns) so callers with a paired raster fallback should use that fallback.
    Unsupported(&'static str),
    /// SVG exceeds [`MAX_SVG_NODES`] or [`MAX_SVG_DEPTH`].
    Limit,
}

impl fmt::Display for SvgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => write!(f, "SVG exceeds {MAX_SVG_BYTES} byte limit"),
            Self::Parse => f.write_str("invalid SVG document"),
            Self::Unsupported(feature) => write!(f, "unsupported SVG feature: {feature}"),
            Self::Limit => f.write_str("SVG exceeds node or nesting depth limits"),
        }
    }
}

impl std::error::Error for SvgError {}

/// Parses an SVG (or gzipped SVGZ) document and returns its natural viewport dimensions in CSS
/// pixels (96 DPI).
///
/// # Errors
///
/// Returns [`SvgError::TooLarge`] when `bytes` exceeds [`MAX_SVG_BYTES`] or [`SvgError::Parse`]
/// when the input cannot be parsed as SVG.
pub fn inspect(bytes: &[u8]) -> Result<SvgInfo, SvgError> {
    let tree = parse_tree(bytes)?;
    let size = tree.size();
    let (width_px, height_px) = (size.width(), size.height());
    if !width_px.is_finite() || !height_px.is_finite() || width_px <= 0.0 || height_px <= 0.0 {
        return Err(SvgError::Parse);
    }
    Ok(SvgInfo {
        width_px,
        height_px,
    })
}

/// Lowers an SVG (or SVGZ) document into display-list [`Drawing`] items mapped into `frame`.
///
/// External network and filesystem references are disabled; only bounded inline PNG/JPEG data
/// URIs are accepted. Filters, masks, radial gradients, and patterns return
/// [`SvgError::Unsupported`] so callers with a paired PNG fallback can fall back cleanly.
///
/// # Errors
///
/// Returns [`SvgError`] on oversized, malformed, resource-limit-exceeding, or unsupported SVGs.
pub fn play(bytes: &[u8], frame: Frame, options: &PlayOptions) -> Result<Vec<Drawing>, SvgError> {
    if frame.width <= Length::ZERO || frame.height <= Length::ZERO {
        return Ok(Vec::new());
    }
    let tree = parse_tree(bytes)?;
    let mut drawings = lower::lower_tree(&tree, frame, options)?;
    let text_drawings = text::extract_texts(bytes, &tree, frame, options)?;
    drawings.extend(text_drawings);
    Ok(drawings)
}

/// Builds strict `usvg::Options` that disable all filesystem and network loads.
fn strict_options() -> Options<'static> {
    Options {
        max_depth: MAX_SVG_DEPTH,
        resources_dir: None,
        image_href_resolver: ImageHrefResolver {
            resolve_data: Box::new(|mime, data, _| {
                if data.len() > MAX_EMBEDDED_IMAGE_BYTES {
                    return None;
                }
                match mime {
                    "image/png" => Some(ImageKind::PNG(data)),
                    "image/jpg" | "image/jpeg" => Some(ImageKind::JPEG(data)),
                    _ => None,
                }
            }),
            resolve_string: Box::new(|_, _| None),
        },
        ..Options::default()
    }
}

fn parse_tree(bytes: &[u8]) -> Result<Tree, SvgError> {
    if bytes.len() > MAX_SVG_BYTES {
        return Err(SvgError::TooLarge);
    }
    if bytes.is_empty() {
        return Err(SvgError::Parse);
    }
    let options = strict_options();
    Tree::from_data(bytes, &options).map_err(|err| match err {
        usvg::Error::ElementsLimitReached => SvgError::Limit,
        _ => SvgError::Parse,
    })
}

/// Converts an [`Opacity`] (`0..=100_000`) to `0.0..=1.0`.
pub(crate) fn opacity_f32(opacity: Opacity) -> f32 {
    #[expect(clippy::cast_precision_loss, reason = "share is in 0..=100_000")]
    let num = opacity.share() as f32;
    #[expect(clippy::cast_precision_loss, reason = "FULL.share() is 100_000")]
    let den = Opacity::FULL.share() as f32;
    (num / den).clamp(0.0, 1.0)
}

/// Applies `opacity` (0.0..=1.0) blended over white and `color` effect to an sRGB color.
pub(crate) fn resolve_rgb(color: usvg::Color, opacity: f32, effect: &ImageColor) -> Rgb {
    let alpha = (opacity.clamp(0.0, 1.0) * 255.0).round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to 0.0..=255.0"
    )]
    let a = alpha.clamp(0.0, 255.0) as u8;
    let mut rgba = [color.red, color.green, color.blue, a];
    effect.apply(&mut rgba);
    let mix = |ch: u8, al: u8| -> u8 {
        if al == u8::MAX {
            return ch;
        }
        let full = u16::from(u8::MAX);
        let blended = (u16::from(ch) * u16::from(al) + full * (full - u16::from(al)) + 127) / full;
        u8::try_from(blended.min(full)).unwrap_or(u8::MAX)
    };
    Rgb {
        r: mix(rgba[0], rgba[3]),
        g: mix(rgba[1], rgba[3]),
        b: mix(rgba[2], rgba[3]),
    }
}

/// Converts a `f64` coordinate in display-list half-EMUs to [`Length`], saturating on overflow.
pub(crate) fn units_to_length(value: f64) -> Option<Length> {
    if !value.is_finite() {
        return None;
    }
    let rounded = value.round();
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        reason = "clamped within safe i64 bounds"
    )]
    let clamped = rounded.clamp(-(1_i64 << 50) as f64, (1_i64 << 50) as f64) as i64;
    Some(Length::from_units(clamped))
}

/// Shared PNG/JPEG data arc helper.
pub(crate) fn shared_bytes(data: &Arc<Vec<u8>>) -> Vec<u8> {
    data.as_ref().clone()
}

#[cfg(test)]
mod tests {
    use f_office_paint::{ImageColor, Item, Opacity, Rgb};
    use f_office_units::Length;

    use super::{Drawing, Frame, MAX_SVG_BYTES, PlayOptions, SvgError, TextAnchor, inspect, play};

    fn one_inch_frame() -> Frame {
        let inch = Length::from_units(914_400 * 2);
        Frame {
            x: Length::ZERO,
            y: Length::ZERO,
            width: inch,
            height: inch,
        }
    }

    #[test]
    fn inspects_and_plays_basic_vector_shapes() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" width="100" height="50">
            <rect x="0" y="0" width="100" height="100" fill="#1A73E8" stroke="#188038" stroke-width="4"/>
            <circle cx="50" cy="50" r="20" fill="#D93025"/>
        </svg>"##;
        let info = inspect(svg).unwrap();
        assert!((info.width_px - 100.0).abs() < 0.01);
        assert!((info.height_px - 50.0).abs() < 0.01);
        let drawings = play(svg, one_inch_frame(), &PlayOptions::new()).unwrap();
        assert_eq!(drawings.len(), 3);
        assert!(matches!(drawings[0], Drawing::Item(Item::Path(_))));
    }

    #[test]
    fn rejects_filters_and_external_hrefs_safely() {
        let filtered = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
            <defs><filter id="b"><feGaussianBlur stdDeviation="3"/></filter></defs>
            <circle cx="50" cy="50" r="30" fill="#1A73E8" filter="url(#b)"/>
        </svg>"##;
        assert_eq!(
            play(filtered, one_inch_frame(), &PlayOptions::new()),
            Err(SvgError::Unsupported("filter"))
        );

        let external = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
            <image href="https://example.invalid/secret.png" width="50" height="50"/>
        </svg>"#;
        let drawings = play(external, one_inch_frame(), &PlayOptions::new()).unwrap();
        assert_eq!(drawings, Vec::new());

        let too_big = vec![b' '; MAX_SVG_BYTES + 1];
        assert_eq!(inspect(&too_big), Err(SvgError::TooLarge));
    }

    #[test]
    fn lowers_linear_gradient_clip_and_text_with_grayscale_and_opacity() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 100" width="200" height="100">
            <defs>
                <linearGradient id="g" x1="0%" y1="0%" x2="100%" y2="0%">
                    <stop offset="0%" stop-color="#1A73E8"/>
                    <stop offset="100%" stop-color="#F9AB00"/>
                </linearGradient>
                <clipPath id="c"><circle cx="100" cy="50" r="40"/></clipPath>
            </defs>
            <rect x="0" y="0" width="200" height="100" fill="url(#g)" clip-path="url(#c)"/>
            <text x="20" y="60" font-family="Calibri" font-size="24" font-weight="bold" text-anchor="middle" fill="#1A73E8">Hi</text>
        </svg>"##;
        let opts = PlayOptions::new()
            .with_opacity(Opacity::clamped(50_000))
            .with_color(ImageColor::Gray709);
        let drawings = play(svg, one_inch_frame(), &opts).unwrap();
        let has_clip = drawings.iter().any(|d| matches!(d, Drawing::Clipped(_)));
        let text = drawings
            .iter()
            .find_map(|d| match d {
                Drawing::Text(t) => Some(t),
                _ => None,
            })
            .unwrap();
        assert_eq!(
            (
                has_clip,
                text.text.as_str(),
                text.family.as_str(),
                text.bold,
                text.anchor,
                text.color.r == text.color.g && text.color.g == text.color.b,
                text.color != Rgb::BLACK,
            ),
            (true, "Hi", "Calibri", true, TextAnchor::Middle, true, true)
        );
    }

    #[test]
    fn dashes_strokes_into_multiple_subpaths() {
        let dashed = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 20">
            <path d="M0,10 H100" fill="none" stroke="#D93025" stroke-width="4" stroke-dasharray="10,10"/>
        </svg>"##;
        let drawings = play(dashed, one_inch_frame(), &PlayOptions::new()).unwrap();
        let move_count = match &drawings[0] {
            Drawing::Item(Item::Path(path)) => path
                .commands
                .iter()
                .filter(|c| matches!(c, f_office_paint::PathCommand::MoveTo(_)))
                .count(),
            _ => 0,
        };
        assert!(
            move_count >= 4,
            "expected multiple dashed subpaths, got {move_count}"
        );
    }

    #[test]
    fn rejects_unsupported_malformed_and_deeply_nested_svgs() {
        let radial = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
            <defs><radialGradient id="r"><stop offset="0%" stop-color="#fff"/><stop offset="100%" stop-color="#000"/></radialGradient></defs>
            <circle cx="50" cy="50" r="40" fill="url(#r)"/>
        </svg>"##;
        let masked = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
            <defs><mask id="m"><rect width="100" height="100" fill="#fff"/></mask></defs>
            <rect width="100" height="100" fill="#1A73E8" mask="url(#m)"/>
        </svg>"##;
        assert_eq!(
            (
                play(radial, one_inch_frame(), &PlayOptions::new()),
                play(masked, one_inch_frame(), &PlayOptions::new()),
                inspect(b"<svg xmlns=\"http://www.w3.org/2000/svg\"><circle cx=\"50\""),
                inspect(b""),
            ),
            (
                Err(SvgError::Unsupported("radial gradient")),
                Err(SvgError::Unsupported("mask")),
                Err(SvgError::Parse),
                Err(SvgError::Parse),
            )
        );

        let deep = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">{0}<rect width="10" height="10" fill="#000"/>{1}</svg>"##,
            "<g>".repeat(80),
            "</g>".repeat(80)
        );
        assert!(matches!(
            play(deep.as_bytes(), one_inch_frame(), &PlayOptions::new()),
            Err(SvgError::Limit | SvgError::Parse)
        ));
    }

    #[test]
    fn lowers_embedded_png_data_uri() {
        // 1x1 opaque red PNG.
        let png_b64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADUlEQVR4nGP4z8AAAAMBAQDJ/pLvAAAAAElFTkSuQmCC";
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10" width="10" height="10">
                <image href="data:image/png;base64,{png_b64}" width="10" height="10"/>
            </svg>"#
        );
        let drawings = play(svg.as_bytes(), one_inch_frame(), &PlayOptions::new()).unwrap();
        assert_eq!(drawings.len(), 1);
        assert!(matches!(drawings[0], Drawing::Item(Item::Image(_))));
    }

    #[test]
    fn maps_diagonal_object_bounding_box_gradient_under_non_uniform_scale() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 50" width="200" height="50">
            <defs>
                <linearGradient id="g" x1="0%" y1="0%" x2="100%" y2="100%">
                    <stop offset="0%" stop-color="#000000"/>
                    <stop offset="100%" stop-color="#ffffff"/>
                </linearGradient>
            </defs>
            <rect x="0" y="0" width="200" height="50" fill="url(#g)"/>
        </svg>"##;
        let frame = Frame {
            x: Length::ZERO,
            y: Length::ZERO,
            width: Length::from_units(200 * 10_000),
            height: Length::from_units(50 * 10_000),
        };
        let drawings = play(svg, frame, &PlayOptions::new()).unwrap();
        let Drawing::Item(Item::Gradient(grad)) = &drawings[0] else {
            panic!("expected gradient item");
        };
        // Under diag(200, 50), exact inverse-transpose axis satisfies end.y == 4 * end.x.
        assert_eq!(grad.start.x, Length::ZERO);
        assert_eq!(grad.start.y, Length::ZERO);
        assert!(grad.end.x.units() > 0);
        assert!(
            (grad.end.y.units() - 4 * grad.end.x.units()).abs() < 100,
            "expected end.y ~= 4 * end.x, got ({}, {})",
            grad.end.x.units(),
            grad.end.y.units()
        );

        // Internal alpha rejects when allow_opaque_blend is false.
        let translucent = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
            <rect width="100" height="100" fill="#1A73E8" fill-opacity="0.5"/>
        </svg>"##;
        assert_eq!(
            play(
                translucent,
                one_inch_frame(),
                &PlayOptions::new().with_allow_opaque_blend(false),
            ),
            Err(SvgError::Unsupported("alpha compositing"))
        );
    }
}
