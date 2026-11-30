//! Rasterization of `EMR_GRADIENTFILL` linear rectangles and Gouraud triangles into BMP images.

use f_office_paint::{Image, Rgb};

use super::Player;
use crate::command::{GradientMesh, GradientVertex};
use crate::geometry::{Part, Rectangle};
use crate::{RecordType, dib};

/// Number of linear interpolation steps for axis-aligned gradient rectangles.
const LINEAR_STEPS: i32 = 256;
/// Maximum side length in pixels for a Gouraud-shaded triangle raster.
const MAX_TRIANGLE_SIDE: i32 = 256;

impl Player {
    /// Plays `EMR_GRADIENTFILL` by rendering each gradient rectangle or triangle into a BMP image.
    pub(super) fn gradient_fill(
        &mut self,
        vertices: &[GradientVertex],
        mesh: &GradientMesh,
        record: RecordType,
    ) -> Option<()> {
        match mesh {
            GradientMesh::RectH(rects) => self.gradient_rects(vertices, rects, true, record),
            GradientMesh::RectV(rects) => self.gradient_rects(vertices, rects, false, record),
            GradientMesh::Triangle(tris) => self.gradient_triangles(vertices, tris, record),
        }
    }

    fn gradient_rects(
        &mut self,
        vertices: &[GradientVertex],
        rects: &[(usize, usize)],
        horizontal: bool,
        record: RecordType,
    ) -> Option<()> {
        for &(a, b) in rects {
            let (v0, v1) = (*vertices.get(a)?, *vertices.get(b)?);
            self.gradient_rect(v0, v1, horizontal, record)?;
        }
        Some(())
    }

    fn gradient_triangles(
        &mut self,
        vertices: &[GradientVertex],
        tris: &[(usize, usize, usize)],
        record: RecordType,
    ) -> Option<()> {
        for &(a, b, c) in tris {
            let tri = [*vertices.get(a)?, *vertices.get(b)?, *vertices.get(c)?];
            self.gradient_triangle(tri, record)?;
        }
        Some(())
    }

    /// Renders one horizontal (`horizontal = true`) or vertical linear gradient rectangle.
    fn gradient_rect(
        &mut self,
        v0: GradientVertex,
        v1: GradientVertex,
        horizontal: bool,
        record: RecordType,
    ) -> Option<()> {
        let corners = Rectangle {
            left: v0.point.x.min(v1.point.x),
            top: v0.point.y.min(v1.point.y),
            right: v0.point.x.max(v1.point.x),
            bottom: v0.point.y.max(v1.point.y),
        };
        if corners.right <= corners.left || corners.bottom <= corners.top {
            return Some(());
        }
        let reversed = if horizontal {
            v0.point.x > v1.point.x
        } else {
            v0.point.y > v1.point.y
        };
        let (start, end) = if reversed {
            (v1.color, v0.color)
        } else {
            (v0.color, v1.color)
        };
        let pixels = linear_bgra(start, end, LINEAR_STEPS);
        let (width, height) = if horizontal {
            (LINEAR_STEPS, 1)
        } else {
            (1, LINEAR_STEPS)
        };
        let image = Image::new(dib::with_alpha(width, -height, &pixels)?);
        let full = Part {
            x: 0,
            y: 0,
            width,
            height,
        };
        self.place_image(corners, (image, full, None), record)
    }

    /// Renders one Gouraud-shaded triangle into a bounded transparent BMP image.
    fn gradient_triangle(&mut self, tri: [GradientVertex; 3], record: RecordType) -> Option<()> {
        let [v0, v1, v2] = tri;
        let corners = Rectangle {
            left: v0.point.x.min(v1.point.x).min(v2.point.x),
            top: v0.point.y.min(v1.point.y).min(v2.point.y),
            right: v0.point.x.max(v1.point.x).max(v2.point.x),
            bottom: v0.point.y.max(v1.point.y).max(v2.point.y),
        };
        let (span_x, span_y) = (corners.right - corners.left, corners.bottom - corners.top);
        if span_x <= 0.0 || span_y <= 0.0 {
            return Some(());
        }
        let (width, height) = triangle_size(span_x, span_y);
        let pixels = rasterize_triangle(tri, corners, width, height);
        let image = Image::new(dib::with_alpha(width, -height, &pixels)?);
        let full = Part {
            x: 0,
            y: 0,
            width,
            height,
        };
        self.place_image(corners, (image, full, None), record)
    }
}

/// Linearly interpolates `steps` opaque BGRA pixels from `start` to `end`.
fn linear_bgra(start: Rgb, end: Rgb, steps: i32) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(usize::try_from(steps).unwrap_or(0) * 4);
    let denom = f64::from((steps - 1).max(1));
    for i in 0..steps {
        let t = f64::from(i) / denom;
        let lerp = |a: u8, b: u8| -> u8 {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "clamped to [0.0, 255.0]"
            )]
            let v = (f64::from(a) + (f64::from(b) - f64::from(a)) * t)
                .round()
                .clamp(0.0, 255.0) as u8;
            v
        };
        pixels.extend_from_slice(&[
            lerp(start.b, end.b),
            lerp(start.g, end.g),
            lerp(start.r, end.r),
            255,
        ]);
    }
    pixels
}

/// Clamped raster dimensions for a triangle of logical extents `(span_x, span_y)`.
fn triangle_size(span_x: f64, span_y: f64) -> (i32, i32) {
    let clamp = |v: f64| -> i32 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "clamped to [1.0, MAX_TRIANGLE_SIDE]"
        )]
        let n = v.ceil().clamp(1.0, f64::from(MAX_TRIANGLE_SIDE)) as i32;
        n
    };
    (clamp(span_x), clamp(span_y))
}

/// Rasterizes barycentric Gouraud RGB into a `width x height` top-down BGRA buffer.
fn rasterize_triangle(
    [v0, v1, v2]: [GradientVertex; 3],
    corners: Rectangle,
    width: i32,
    height: i32,
) -> Vec<u8> {
    let (span_x, span_y) = (corners.right - corners.left, corners.bottom - corners.top);
    let det = (v1.point.y - v2.point.y) * (v0.point.x - v2.point.x)
        + (v2.point.x - v1.point.x) * (v0.point.y - v2.point.y);
    let mut pixels = vec![0u8; usize::try_from(width * height).unwrap_or(0) * 4];
    if det.abs() < 1e-12 {
        return pixels;
    }
    let (wf, hf) = (f64::from(width), f64::from(height));
    for py in 0..height {
        let y = corners.top + ((f64::from(py) + 0.5) / hf) * span_y;
        for px in 0..width {
            let x = corners.left + ((f64::from(px) + 0.5) / wf) * span_x;
            let w0 = ((v1.point.y - v2.point.y) * (x - v2.point.x)
                + (v2.point.x - v1.point.x) * (y - v2.point.y))
                / det;
            let w1 = ((v2.point.y - v0.point.y) * (x - v2.point.x)
                + (v0.point.x - v2.point.x) * (y - v2.point.y))
                / det;
            let w2 = 1.0 - w0 - w1;
            if w0 >= -1e-6 && w1 >= -1e-6 && w2 >= -1e-6 {
                let mix = |a: u8, b: u8, c: u8| -> u8 {
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "clamped to [0.0, 255.0]"
                    )]
                    let v = (f64::from(a) * w0 + f64::from(b) * w1 + f64::from(c) * w2)
                        .round()
                        .clamp(0.0, 255.0) as u8;
                    v
                };
                if let Some(slot) = usize::try_from(py * width + px)
                    .ok()
                    .and_then(|idx| pixels.get_mut(idx * 4..idx * 4 + 4))
                {
                    slot.copy_from_slice(&[
                        mix(v0.color.b, v1.color.b, v2.color.b),
                        mix(v0.color.g, v1.color.g, v2.color.g),
                        mix(v0.color.r, v1.color.r, v2.color.r),
                        255,
                    ]);
                }
            }
        }
    }
    pixels
}
