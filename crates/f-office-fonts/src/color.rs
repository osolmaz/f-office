//! OpenType color glyph decoding (`COLR`/`CPAL`, `CBDT`/`CBLC`, and `sbix`).
//!
//! Decodes color glyphs into typed, bounded representations without floating-point arithmetic:
//!
//! - `COLR` v0 + `CPAL`: stacked outline glyph layers in back-to-front paint order.
//! - `COLR` v1 + `CPAL`: flattened vector layers with 16.16 fixed-point affine transforms and
//!   solid, linear, or radial gradient brushes.
//! - `CBDT`/`CBLC` and `sbix`: PNG bitmap strikes with bounded payload size and placement metrics.

use skrifa::bitmap::{BitmapData, BitmapStrikes, Origin};
use skrifa::color::{
    Brush, ColorGlyphCollection, ColorGlyphFormat, ColorPainter, CompositeMode, Transform,
};
use skrifa::instance::{LocationRef, Size};
use skrifa::raw::TableProvider;
use skrifa::raw::tables::cpal::ColorRecord;
use skrifa::{FontRef, GlyphId};

use crate::{FontDb, FontId};

/// Maximum number of `COLR` v0 layers returned for one glyph.
pub const MAX_COLOR_LAYERS: usize = 256;

/// Maximum number of `COLR` v1 painted vector layers returned for one glyph.
pub const MAX_COLOR_PATHS: usize = 256;

/// Maximum number of color stops kept on one `COLR` v1 gradient.
pub const MAX_COLOR_STOPS: usize = 64;

/// Maximum byte length of an embedded `CBDT`/`CBLC` or `sbix` PNG bitmap strike.
pub const MAX_COLOR_BITMAP_BYTES: usize = 4 * 1024 * 1024;

/// Maximum nesting depth of transforms/clips/layers traversed in a `COLR` v1 paint graph.
pub const MAX_COLOR_DEPTH: usize = 32;

/// Sentinel CPAL palette index denoting the run's foreground text color.
const FOREGROUND_PALETTE_INDEX: u16 = 0xFFFF;

/// Fixed-point unit `1.0` in 16.16 format (`65_536`).
pub const FIXED_ONE: i32 = 1 << 16;

/// Straight-alpha RGBA color from a font's `CPAL` palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ColorRgba {
    /// Red channel (`0..=255`).
    pub r: u8,
    /// Green channel (`0..=255`).
    pub g: u8,
    /// Blue channel (`0..=255`).
    pub b: u8,
    /// Alpha channel (`0..=255`, `255` = opaque).
    pub a: u8,
}

impl ColorRgba {
    /// Creates an RGBA color.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

/// Color source for a `COLR` layer or gradient stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ColorSource {
    /// Fixed RGBA color from the font's `CPAL` palette.
    Fixed(ColorRgba),
    /// Run foreground color modulated by `alpha` (`0..=255`).
    Foreground {
        /// Opacity multiplier (`0..=255`).
        alpha: u8,
    },
}

/// One stacked glyph layer of a `COLR` v0 color glyph, in back-to-front paint order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ColorLayer {
    /// Glyph ID of the outline layer in the same font.
    pub glyph: u32,
    /// Fill color of the layer.
    pub color: ColorSource,
}

impl ColorLayer {
    /// Creates a `COLR` v0 glyph layer.
    #[must_use]
    pub const fn new(glyph: u32, color: ColorSource) -> Self {
        Self { glyph, color }
    }
}

/// 2-D affine transform in 16.16 fixed-point font units (`x' = xx*x + xy*y + dx`,
/// `y' = yx*x + yy*y + dy`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ColorTransform {
    /// Horizontal scale (`16.16` fixed-point).
    pub xx: i32,
    /// Vertical shear (`16.16` fixed-point).
    pub yx: i32,
    /// Horizontal shear (`16.16` fixed-point).
    pub xy: i32,
    /// Vertical scale (`16.16` fixed-point).
    pub yy: i32,
    /// Horizontal translation in font units (`16.16` fixed-point).
    pub dx: i32,
    /// Vertical translation in font units (`16.16` fixed-point).
    pub dy: i32,
}

impl ColorTransform {
    /// The identity transform.
    pub const IDENTITY: Self = Self {
        xx: FIXED_ONE,
        yx: 0,
        xy: 0,
        yy: FIXED_ONE,
        dx: 0,
        dy: 0,
    };

    /// Concatenates `self * next` in 16.16 fixed-point arithmetic.
    #[must_use]
    pub const fn then(self, next: Self) -> Self {
        Self {
            xx: clamp_i32(fixed_mul(self.xx, next.xx) + fixed_mul(self.xy, next.yx)),
            yx: clamp_i32(fixed_mul(self.yx, next.xx) + fixed_mul(self.yy, next.yx)),
            xy: clamp_i32(fixed_mul(self.xx, next.xy) + fixed_mul(self.xy, next.yy)),
            yy: clamp_i32(fixed_mul(self.yx, next.xy) + fixed_mul(self.yy, next.yy)),
            dx: clamp_i32(
                fixed_mul(self.xx, next.dx) + fixed_mul(self.xy, next.dy) + self.dx as i64,
            ),
            dy: clamp_i32(
                fixed_mul(self.yx, next.dx) + fixed_mul(self.yy, next.dy) + self.dy as i64,
            ),
        }
    }

    /// Transforms a point `(x, y)` in whole font units through `self`.
    #[must_use]
    pub const fn apply_point(self, x: i32, y: i32) -> (i32, i32) {
        let tx = ((self.xx as i64 * x as i64 + self.xy as i64 * y as i64 + self.dx as i64)
            + (1 << 15))
            >> 16;
        let ty = ((self.yx as i64 * x as i64 + self.yy as i64 * y as i64 + self.dy as i64)
            + (1 << 15))
            >> 16;
        (clamp_i32(tx), clamp_i32(ty))
    }
}

const fn fixed_mul(a: i32, b: i32) -> i64 {
    (a as i64 * b as i64) >> 16
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "clamped to i32::MIN..=i32::MAX"
)]
const fn clamp_i32(v: i64) -> i32 {
    if v > i32::MAX as i64 {
        i32::MAX
    } else if v < i32::MIN as i64 {
        i32::MIN
    } else {
        v as i32
    }
}

/// One stop of a `COLR` v1 gradient.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ColorGradientStop {
    /// Position along the gradient in parts per million (`0..=1_000_000`).
    pub offset_ppm: u32,
    /// Stop color.
    pub color: ColorSource,
}

impl ColorGradientStop {
    /// Creates a gradient stop at `offset_ppm` (`0..=1_000_000`).
    #[must_use]
    pub const fn new(offset_ppm: u32, color: ColorSource) -> Self {
        Self { offset_ppm, color }
    }
}

/// Brush paint for one `COLR` v1 vector layer.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ColorPaint {
    /// Solid fill.
    Solid(ColorSource),
    /// Linear gradient between `start` and `end` in font design units.
    LinearGradient {
        /// Start point in font design units.
        start: (i32, i32),
        /// End point in font design units.
        end: (i32, i32),
        /// Gradient stops in ascending order.
        stops: Vec<ColorGradientStop>,
    },
    /// Radial gradient between two circles in font design units.
    RadialGradient {
        /// Start circle center in font design units.
        start_center: (i32, i32),
        /// Start circle radius in font design units.
        start_radius: i32,
        /// End circle center in font design units.
        end_center: (i32, i32),
        /// End circle radius in font design units.
        end_radius: i32,
        /// Gradient stops in ascending order.
        stops: Vec<ColorGradientStop>,
    },
}

/// One painted vector layer of a `COLR` v1 color glyph.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ColorVectorLayer {
    /// Glyph ID whose outline forms the painted shape.
    pub glyph: u32,
    /// Accumulated affine transform from font design units.
    pub transform: ColorTransform,
    /// Fill brush in transformed glyph coordinates.
    pub paint: ColorPaint,
}

impl ColorVectorLayer {
    /// Creates a `COLR` v1 vector layer.
    #[must_use]
    pub const fn new(glyph: u32, transform: ColorTransform, paint: ColorPaint) -> Self {
        Self {
            glyph,
            transform,
            paint,
        }
    }
}

/// Embedded raster PNG strike from `CBDT`/`CBLC` or `sbix`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ColorBitmap {
    /// Encoded PNG image bytes (at most [`MAX_COLOR_BITMAP_BYTES`]).
    pub png: Vec<u8>,
    /// Strike pixels per em (`ppem`), at least 1.
    pub ppem: u16,
    /// Horizontal bearing in strike pixels from the glyph origin.
    pub origin_x: i16,
    /// Vertical bearing in strike pixels from the baseline (`origin_top_left` selects direction).
    pub origin_y: i16,
    /// Bitmap width in strike pixels (0 when determined from the PNG header).
    pub width: u16,
    /// Bitmap height in strike pixels (0 when determined from the PNG header).
    pub height: u16,
    /// Whether `(origin_x, origin_y)` names the top-left corner (`CBDT`/`CBLC`) rather than the
    /// bottom-left corner (`sbix`).
    pub origin_top_left: bool,
}

impl ColorBitmap {
    /// Creates a `CBDT`/`CBLC` or `sbix` PNG bitmap strike descriptor.
    #[must_use]
    pub const fn new(
        png: Vec<u8>,
        ppem: u16,
        origin: (i16, i16),
        size: (u16, u16),
        origin_top_left: bool,
    ) -> Self {
        Self {
            png,
            ppem,
            origin_x: origin.0,
            origin_y: origin.1,
            width: size.0,
            height: size.1,
            origin_top_left,
        }
    }

    /// Returns the bitmap dimensions `(width, height)` in strike pixels, falling back to the
    /// PNG `IHDR` header when the strike metrics report zero.
    #[must_use]
    pub fn dimensions(&self) -> Option<(u32, u32)> {
        if self.width > 0 && self.height > 0 {
            return Some((u32::from(self.width), u32::from(self.height)));
        }
        // PNG IHDR width/height live at bytes 16..24 (8-byte signature + 4 len + 4 "IHDR").
        let w_bytes: [u8; 4] = self.png.get(16..20).and_then(|s| s.try_into().ok())?;
        let h_bytes: [u8; 4] = self.png.get(20..24).and_then(|s| s.try_into().ok())?;
        Some((u32::from_be_bytes(w_bytes), u32::from_be_bytes(h_bytes)))
    }
}

/// Decoded OpenType color glyph representation.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ColorGlyph {
    /// `COLR` v0 stacked outline glyphs (back-to-front).
    Layers(Vec<ColorLayer>),
    /// `COLR` v1 flattened vector layers in font design units.
    Vectors(Vec<ColorVectorLayer>),
    /// Embedded PNG bitmap strike (`CBDT`/`CBLC` or `sbix`).
    Bitmap(ColorBitmap),
}

impl FontDb {
    /// Whether `id` carries an OpenType color table (`COLR`, `CBDT`, or `sbix`).
    #[must_use]
    pub fn has_color_glyphs(&self, id: FontId) -> bool {
        self.face(id).is_some_and(|face| face.has_color)
    }

    /// Returns the OpenType color glyph representation of `glyph` in face `id` at `ppem` pixels
    /// per em, or `None` when the face or glyph is monochrome or exceeds safety bounds.
    ///
    /// Lookup prefers `COLR` v0 stacked layers, then `COLR` v1 vectors, then `CBDT`/`CBLC` or
    /// `sbix` PNG bitmap strikes.
    #[must_use]
    pub fn color_glyph(&self, id: FontId, glyph: u32, ppem: u16) -> Option<ColorGlyph> {
        let face = self.face(id)?;
        if !face.has_color {
            return None;
        }
        let data = face.data()?;
        let font_ref = FontRef::from_index(data.as_ref(), face.index).ok()?;
        let gid = GlyphId::new(glyph);
        if let Some(layers) = decode_colr_v0(&font_ref, gid) {
            return Some(ColorGlyph::Layers(layers));
        }
        if let Some(vectors) = decode_colr_v1(&font_ref, gid) {
            return Some(ColorGlyph::Vectors(vectors));
        }
        decode_bitmap(&font_ref, gid, ppem).map(ColorGlyph::Bitmap)
    }
}

/// Decodes a `COLR` v0 glyph into stacked outline layers using palette 0 of `CPAL`.
fn decode_colr_v0(font: &FontRef<'_>, gid: GlyphId) -> Option<Vec<ColorLayer>> {
    let table = font.colr().ok()?;
    let cpal = font.cpal().ok()?;
    let palette = cpal.color_records_array()?.ok()?;
    let range = table.v0_base_glyph(gid)?;
    if range.is_empty() || range.len() > MAX_COLOR_LAYERS {
        return None;
    }
    let mut layers = Vec::with_capacity(range.len());
    for index in range {
        let (layer_gid, palette_index) = table.v0_layer(index)?;
        let color = resolve_palette_color(palette, palette_index, 255)?;
        layers.push(ColorLayer {
            glyph: u32::from(layer_gid.to_u16()),
            color,
        });
    }
    Some(layers)
}

/// Resolves a `CPAL` palette index modulated by `alpha` (`0..=255`).
fn resolve_palette_color(
    palette: &[ColorRecord],
    palette_index: u16,
    alpha: u8,
) -> Option<ColorSource> {
    if palette_index == FOREGROUND_PALETTE_INDEX {
        return Some(ColorSource::Foreground { alpha });
    }
    let rec = palette.get(usize::from(palette_index))?;
    let combined = u8::try_from((u16::from(rec.alpha) * u16::from(alpha) + 127) / 255).ok()?;
    Some(ColorSource::Fixed(ColorRgba::new(
        rec.red, rec.green, rec.blue, combined,
    )))
}

/// Decodes a `COLR` v1 glyph into flattened vector layers using palette 0 of `CPAL`.
fn decode_colr_v1(font: &FontRef<'_>, gid: GlyphId) -> Option<Vec<ColorVectorLayer>> {
    let cpal = font.cpal().ok()?;
    let palette = cpal.color_records_array()?.ok()?;
    let collection = ColorGlyphCollection::new(font);
    let color_glyph = collection.get_with_format(gid, ColorGlyphFormat::ColrV1)?;
    let mut painter = VectorPainter::new(palette);
    color_glyph
        .paint(LocationRef::default(), &mut painter)
        .ok()?;
    (!painter.layers.is_empty() && !painter.overflowed).then_some(painter.layers)
}

struct VectorPainter<'a> {
    palette: &'a [ColorRecord],
    transforms: Vec<ColorTransform>,
    clips: Vec<Option<u32>>,
    depth: usize,
    overflowed: bool,
    layers: Vec<ColorVectorLayer>,
}

impl<'a> VectorPainter<'a> {
    fn new(palette: &'a [ColorRecord]) -> Self {
        Self {
            palette,
            transforms: vec![ColorTransform::IDENTITY],
            clips: Vec::new(),
            depth: 0,
            overflowed: false,
            layers: Vec::new(),
        }
    }

    fn current_transform(&self) -> ColorTransform {
        self.transforms
            .last()
            .copied()
            .unwrap_or(ColorTransform::IDENTITY)
    }

    fn current_clip_glyph(&self) -> Option<u32> {
        self.clips.iter().rev().find_map(|&g| g)
    }

    fn convert_stops(&self, stops: &[skrifa::color::ColorStop]) -> Vec<ColorGradientStop> {
        stops
            .iter()
            .take(MAX_COLOR_STOPS)
            .filter_map(|stop| {
                let alpha = f32_unit_to_u8(stop.alpha);
                let color = resolve_palette_color(self.palette, stop.palette_index, alpha)?;
                Some(ColorGradientStop {
                    offset_ppm: f32_unit_to_ppm(stop.offset),
                    color,
                })
            })
            .collect()
    }

    fn convert_brush(&self, brush: &Brush<'_>) -> Option<ColorPaint> {
        match *brush {
            Brush::Solid {
                palette_index,
                alpha,
            } => resolve_palette_color(self.palette, palette_index, f32_unit_to_u8(alpha))
                .map(ColorPaint::Solid),
            Brush::LinearGradient {
                p0,
                p1,
                color_stops,
                ..
            } => {
                let stops = self.convert_stops(color_stops);
                if stops.is_empty() {
                    return None;
                }
                if stops.len() == 1 {
                    return stops.first().map(|s| ColorPaint::Solid(s.color));
                }
                Some(ColorPaint::LinearGradient {
                    start: (f32_to_i32(p0.x), f32_to_i32(p0.y)),
                    end: (f32_to_i32(p1.x), f32_to_i32(p1.y)),
                    stops,
                })
            }
            Brush::RadialGradient {
                c0,
                r0,
                c1,
                r1,
                color_stops,
                ..
            } => {
                let stops = self.convert_stops(color_stops);
                if stops.is_empty() {
                    return None;
                }
                if stops.len() == 1 {
                    return stops.first().map(|s| ColorPaint::Solid(s.color));
                }
                Some(ColorPaint::RadialGradient {
                    start_center: (f32_to_i32(c0.x), f32_to_i32(c0.y)),
                    start_radius: f32_to_i32(r0).max(0),
                    end_center: (f32_to_i32(c1.x), f32_to_i32(c1.y)),
                    end_radius: f32_to_i32(r1).max(0),
                    stops,
                })
            }
            Brush::SweepGradient { color_stops, .. } => self
                .convert_stops(color_stops)
                .first()
                .map(|s| ColorPaint::Solid(s.color)),
        }
    }
}

impl ColorPainter for VectorPainter<'_> {
    fn push_transform(&mut self, transform: Transform) {
        self.depth = self.depth.saturating_add(1);
        if self.depth > MAX_COLOR_DEPTH {
            self.overflowed = true;
            return;
        }
        let next = ColorTransform {
            xx: f32_to_fixed16(transform.xx),
            yx: f32_to_fixed16(transform.yx),
            xy: f32_to_fixed16(transform.xy),
            yy: f32_to_fixed16(transform.yy),
            dx: f32_to_fixed16(transform.dx),
            dy: f32_to_fixed16(transform.dy),
        };
        self.transforms.push(self.current_transform().then(next));
    }

    fn pop_transform(&mut self) {
        self.depth = self.depth.saturating_sub(1);
        if self.transforms.len() > 1 {
            self.transforms.pop();
        }
    }

    fn push_clip_glyph(&mut self, glyph_id: GlyphId) {
        self.depth = self.depth.saturating_add(1);
        if self.depth > MAX_COLOR_DEPTH {
            self.overflowed = true;
            return;
        }
        self.clips.push(Some(glyph_id.to_u32()));
    }

    fn push_clip_box(&mut self, _clip_box: skrifa::raw::types::BoundingBox<f32>) {
        self.depth = self.depth.saturating_add(1);
        if self.depth > MAX_COLOR_DEPTH {
            self.overflowed = true;
            return;
        }
        self.clips.push(None);
    }

    fn pop_clip(&mut self) {
        self.depth = self.depth.saturating_sub(1);
        self.clips.pop();
    }

    fn fill(&mut self, brush: Brush<'_>) {
        if self.overflowed || self.layers.len() >= MAX_COLOR_PATHS {
            self.overflowed = true;
            return;
        }
        let Some(glyph) = self.current_clip_glyph() else {
            return;
        };
        let Some(paint) = self.convert_brush(&brush) else {
            return;
        };
        self.layers.push(ColorVectorLayer {
            glyph,
            transform: self.current_transform(),
            paint,
        });
    }

    fn push_layer(&mut self, _composite_mode: CompositeMode) {
        self.depth = self.depth.saturating_add(1);
        if self.depth > MAX_COLOR_DEPTH {
            self.overflowed = true;
        }
    }

    fn pop_layer(&mut self) {
        self.depth = self.depth.saturating_sub(1);
    }
}

/// Decodes a `CBDT`/`CBLC` or `sbix` PNG bitmap strike for `gid` near `ppem`.
fn decode_bitmap(font: &FontRef<'_>, gid: GlyphId, ppem: u16) -> Option<ColorBitmap> {
    let strikes = BitmapStrikes::new(font);
    if strikes.is_empty() {
        return None;
    }
    let glyph = strikes.glyph_for_size(Size::new(f32::from(ppem.max(1))), gid)?;
    let BitmapData::Png(png) = glyph.data else {
        return None;
    };
    if png.is_empty() || png.len() > MAX_COLOR_BITMAP_BYTES {
        return None;
    }
    let strike_ppem = u16::try_from(f32_to_i32(glyph.ppem_x).max(1)).unwrap_or(1);
    let origin_x = i16::try_from(f32_to_i32(glyph.inner_bearing_x)).unwrap_or(0);
    let origin_y = i16::try_from(f32_to_i32(glyph.inner_bearing_y)).unwrap_or(0);
    let width = u16::try_from(glyph.width).unwrap_or(0);
    let height = u16::try_from(glyph.height).unwrap_or(0);
    Some(ColorBitmap {
        png: png.to_vec(),
        ppem: strike_ppem,
        origin_x,
        origin_y,
        width,
        height,
        origin_top_left: glyph.placement_origin == Origin::TopLeft,
    })
}

/// Converts a finite `f32` to signed 16.16 fixed-point without floating-point arithmetic.
fn f32_to_fixed16(value: f32) -> i32 {
    let bits = value.to_bits();
    let neg = (bits >> 31) != 0;
    let exp = i32::try_from((bits >> 23) & 0xFF).unwrap_or(0);
    let frac = u64::from(bits & 0x007F_FFFF);
    if exp == 0 || exp == 0xFF {
        return 0;
    }
    let mantissa = (1_u64 << 23) | frac;
    // mantissa * 2^(exp - 127 - 23) * 2^16 = mantissa * 2^(exp - 134).
    let shift = exp - 134;
    let mag = if shift >= 0 {
        let s = u32::try_from(shift.min(38)).unwrap_or(0);
        mantissa.checked_shl(s).unwrap_or(u64::MAX)
    } else {
        let s = u32::try_from((-shift).min(63)).unwrap_or(63);
        mantissa.checked_shr(s).unwrap_or(0)
    };
    let clamped = i32::try_from(mag.min(i32::MAX as u64)).unwrap_or(i32::MAX);
    if neg { -clamped } else { clamped }
}

/// Converts a finite `f32` to the nearest `i32` without floating-point arithmetic.
fn f32_to_i32(value: f32) -> i32 {
    let fixed = i64::from(f32_to_fixed16(value));
    let rounded = if fixed >= 0 {
        (fixed + (1 << 15)) >> 16
    } else {
        -(((-fixed) + (1 << 15)) >> 16)
    };
    i32::try_from(rounded.clamp(i64::from(i32::MIN), i64::from(i32::MAX))).unwrap_or(0)
}

/// Converts a `[0.0, 1.0]` `f32` alpha to `0..=255` without floating-point arithmetic.
fn f32_unit_to_u8(value: f32) -> u8 {
    let fixed = i64::from(f32_to_fixed16(value)).clamp(0, i64::from(FIXED_ONE));
    let scaled = (fixed * 255 + (1 << 15)) >> 16;
    u8::try_from(scaled.clamp(0, 255)).unwrap_or(255)
}

/// Converts a `[0.0, 1.0]` `f32` stop offset to `0..=1_000_000` without floating-point arithmetic.
fn f32_unit_to_ppm(value: f32) -> u32 {
    let fixed = i64::from(f32_to_fixed16(value)).clamp(0, i64::from(FIXED_ONE));
    let scaled = (fixed * 1_000_000 + (1 << 15)) >> 16;
    u32::try_from(scaled.clamp(0, 1_000_000)).unwrap_or(1_000_000)
}

#[cfg(test)]
mod tests {
    use super::{
        ColorTransform, FIXED_ONE, f32_to_fixed16, f32_to_i32, f32_unit_to_ppm, f32_unit_to_u8,
    };

    #[test]
    fn converts_f32_fixed_point_and_units_exactly() {
        let fixed_cases = [
            (0.0, 0),
            (1.0, FIXED_ONE),
            (-2.5, -(FIXED_ONE * 2 + FIXED_ONE / 2)),
        ];
        for (input, want) in fixed_cases {
            assert_eq!(f32_to_fixed16(input), want);
        }
        assert_eq!((f32_to_i32(12.6), f32_to_i32(-3.6)), (13, -4));
        assert_eq!(
            (
                f32_unit_to_u8(0.0),
                f32_unit_to_u8(0.5),
                f32_unit_to_u8(1.0)
            ),
            (0, 128, 255)
        );
        assert_eq!(
            (f32_unit_to_ppm(0.25), f32_unit_to_ppm(1.0)),
            (250_000, 1_000_000)
        );
    }

    #[test]
    fn concatenates_and_applies_color_transforms() {
        let translate = ColorTransform {
            dx: 100 * FIXED_ONE,
            dy: -50 * FIXED_ONE,
            ..ColorTransform::IDENTITY
        };
        let scale = ColorTransform {
            xx: 2 * FIXED_ONE,
            yy: 2 * FIXED_ONE,
            ..ColorTransform::IDENTITY
        };
        let combined = translate.then(scale);
        assert_eq!(combined.apply_point(10, 20), (120, -10));
    }

    #[test]
    fn decodes_colr_v0_and_cpal_tables_and_enforces_layer_limit() {
        use super::{ColorLayer, ColorRgba, ColorSource, MAX_COLOR_LAYERS, decode_colr_v0};
        use skrifa::{FontRef, GlyphId};

        fn build_sfnt(tables: &[([u8; 4], Vec<u8>)]) -> Vec<u8> {
            let num = u16::try_from(tables.len()).unwrap();
            let mut sorted: Vec<([u8; 4], Vec<u8>)> = tables.to_vec();
            sorted.sort_by_key(|(tag, _)| *tag);
            let header_len = 12 + usize::from(num) * 16;
            let mut out = Vec::with_capacity(header_len + 256);
            out.extend_from_slice(&0x0001_0000_u32.to_be_bytes());
            out.extend_from_slice(&num.to_be_bytes());
            out.extend_from_slice(&[0_u8; 6]);
            let mut offset = header_len;
            for (tag, data) in &sorted {
                out.extend_from_slice(tag);
                out.extend_from_slice(&0_u32.to_be_bytes());
                out.extend_from_slice(&u32::try_from(offset).unwrap().to_be_bytes());
                out.extend_from_slice(&u32::try_from(data.len()).unwrap().to_be_bytes());
                offset += (data.len() + 3) & !3;
            }
            for (_, data) in &sorted {
                out.extend_from_slice(data);
                while out.len() % 4 != 0 {
                    out.push(0);
                }
            }
            out
        }

        // Minimal CPAL v0: 2 entries in BGRA order: red (0, 0, 255, 255) and semi-green (0, 200, 0, 128).
        let mut cpal = Vec::new();
        cpal.extend_from_slice(&0_u16.to_be_bytes()); // version
        cpal.extend_from_slice(&2_u16.to_be_bytes()); // numPaletteEntries
        cpal.extend_from_slice(&1_u16.to_be_bytes()); // numPalettes
        cpal.extend_from_slice(&2_u16.to_be_bytes()); // numColorRecords
        cpal.extend_from_slice(&14_u32.to_be_bytes()); // colorRecordsArrayOffset
        cpal.extend_from_slice(&0_u16.to_be_bytes()); // colorRecordIndices[0]
        cpal.extend_from_slice(&[0, 0, 255, 255]); // BGRA red
        cpal.extend_from_slice(&[0, 200, 0, 128]); // BGRA semi-green

        // Minimal COLR v0: base glyph 5 -> 3 layers (gid 10 palette 0, gid 11 palette 1, gid 12 foreground).
        let mut colr = Vec::new();
        colr.extend_from_slice(&0_u16.to_be_bytes()); // version
        colr.extend_from_slice(&1_u16.to_be_bytes()); // numBaseGlyphRecords
        colr.extend_from_slice(&14_u32.to_be_bytes()); // baseGlyphRecordsOffset
        colr.extend_from_slice(&20_u32.to_be_bytes()); // layerRecordsOffset
        colr.extend_from_slice(&3_u16.to_be_bytes()); // numLayerRecords
        // BaseGlyphRecord: gid 5, firstLayerIndex 0, numLayers 3
        colr.extend_from_slice(&5_u16.to_be_bytes());
        colr.extend_from_slice(&0_u16.to_be_bytes());
        colr.extend_from_slice(&3_u16.to_be_bytes());
        // LayerRecords
        colr.extend_from_slice(&10_u16.to_be_bytes());
        colr.extend_from_slice(&0_u16.to_be_bytes());
        colr.extend_from_slice(&11_u16.to_be_bytes());
        colr.extend_from_slice(&1_u16.to_be_bytes());
        colr.extend_from_slice(&12_u16.to_be_bytes());
        colr.extend_from_slice(&0xFFFF_u16.to_be_bytes());

        let bytes = build_sfnt(&[(*b"COLR", colr), (*b"CPAL", cpal.clone())]);
        let font = FontRef::new(&bytes).unwrap();
        let layers = decode_colr_v0(&font, GlyphId::new(5)).unwrap();
        assert_eq!(
            layers,
            vec![
                ColorLayer {
                    glyph: 10,
                    color: ColorSource::Fixed(ColorRgba::new(255, 0, 0, 255)),
                },
                ColorLayer {
                    glyph: 11,
                    color: ColorSource::Fixed(ColorRgba::new(0, 200, 0, 128)),
                },
                ColorLayer {
                    glyph: 12,
                    color: ColorSource::Foreground { alpha: 255 },
                },
            ]
        );
        assert!(decode_colr_v0(&font, GlyphId::new(99)).is_none());

        // Exceeding MAX_COLOR_LAYERS fails closed to None.
        let over = u16::try_from(MAX_COLOR_LAYERS + 1).unwrap();
        let mut big_colr = Vec::new();
        big_colr.extend_from_slice(&0_u16.to_be_bytes());
        big_colr.extend_from_slice(&1_u16.to_be_bytes());
        big_colr.extend_from_slice(&14_u32.to_be_bytes());
        big_colr.extend_from_slice(&20_u32.to_be_bytes());
        big_colr.extend_from_slice(&over.to_be_bytes());
        big_colr.extend_from_slice(&5_u16.to_be_bytes());
        big_colr.extend_from_slice(&0_u16.to_be_bytes());
        big_colr.extend_from_slice(&over.to_be_bytes());
        for _ in 0..over {
            big_colr.extend_from_slice(&10_u16.to_be_bytes());
            big_colr.extend_from_slice(&0_u16.to_be_bytes());
        }
        let big_bytes = build_sfnt(&[(*b"COLR", big_colr), (*b"CPAL", cpal)]);
        let big_font = FontRef::new(&big_bytes).unwrap();
        assert!(decode_colr_v0(&big_font, GlyphId::new(5)).is_none());
    }
}
