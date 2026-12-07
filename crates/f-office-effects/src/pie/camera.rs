//! The camera of a pie: a perspective or orthographic view at the pie's tilt, aimed at the
//! center of its bottom face (perspective) or vertical middle (orthographic), which lands at the
//! picture's middle, from the nearest distance (or largest scale) at which the whole pie fits
//! inside the picture less its margin on each side.

use crate::samples::Projected;
use crate::{DEGREE, Pie, WHOLE, trig};

/// The points on each rim of the pie at which the fit measures the pie's extent.
const RIM_POINTS: i64 = 720;

/// The steps of the search for the distance.
const SEARCH_STEPS: u32 = 80;

/// The farthest distance that the search tries, in radii.
const FARTHEST: f64 = 1.0e6;

/// How the camera maps pie-space points onto the picture plane.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Projection {
    /// Perspective projection with focal length in pixels and camera distance in radii.
    Perspective { focal: f64, distance: f64 },
    /// Orthographic projection (`angle_of_view == 0`) with uniform pixel scale per radius,
    /// centered vertically at `z_center` with positive `depth_bias` for z-buffer ordering.
    Orthographic {
        scale: f64,
        z_center: f64,
        depth_bias: f64,
    },
}

/// The camera of a pie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Camera {
    /// The sine and the cosine of the tilt.
    tilt: (f64, f64),
    /// Perspective or orthographic projection parameters.
    projection: Projection,
    /// The picture's middle.
    middle: (f64, f64),
    /// The radius of each slice, in outer envelope radii (`1 / (1 + max_explosion / 100)`).
    pub(crate) slice_radius: f64,
    /// The pie's bottom face height in radii (`(base_thickness - slice_thickness) / 2`).
    pub(crate) z_bottom: f64,
    /// The pie's top face height in radii (`(base_thickness + slice_thickness) / 2`).
    pub(crate) z_top: f64,
}

impl Camera {
    /// The camera of `pie` in a picture of `size` at the nearest distance (or largest
    /// orthographic scale when `angle_of_view == 0`) from which the pie fits, or `None` for an
    /// angle of view outside `0..180°` or a pie that fits from no distance.
    pub(crate) fn fitted(size: (u32, u32), pie: &Pie) -> Option<Self> {
        if !(0..180 * DEGREE).contains(&pie.angle_of_view.0) {
            return None;
        }
        let (width, height) = (f64::from(size.0), f64::from(size.1));
        let max_explosion = pie.slices.iter().map(|s| s.explosion).max().unwrap_or(0);
        let slice_radius = 1.0 / (1.0 + f64::from(max_explosion) / 100.0);
        let base_thickness = f64::from(pie.thickness.0) / f64::from(WHOLE);
        let slice_thickness = base_thickness * slice_radius;
        let z_bottom = (base_thickness - slice_thickness) / 2.0;
        let z_top = f64::midpoint(base_thickness, slice_thickness);
        let room_share = 1.0 - 2.0 * f64::from(pie.margin.0) / f64::from(WHOLE);
        let room = (width * room_share, height * room_share);
        let tilt = trig::sin_cos(pie.tilt.0);
        let middle = (width / 2.0, height / 2.0);
        if pie.angle_of_view.0 == 0 {
            return Self::fitted_orthographic(tilt, middle, room, (slice_radius, z_bottom, z_top));
        }
        let (half_sin, half_cos) = trig::sin_cos(pie.angle_of_view.0 / 2);
        let focal = height / 2.0 * half_cos / half_sin;
        let mut camera = Self {
            tilt,
            projection: Projection::Perspective {
                focal,
                distance: FARTHEST,
            },
            middle,
            slice_radius,
            z_bottom,
            z_top,
        };
        let nearest = camera.nearest_outside();
        let mut fits = camera.fits(room).then_some(FARTHEST)?;
        let mut fails = nearest;
        for _ in 0..SEARCH_STEPS {
            let between = f64::midpoint(fits, fails);
            camera.projection = Projection::Perspective {
                focal,
                distance: between,
            };
            if camera.fits(room) {
                fits = between;
            } else {
                fails = between;
            }
        }
        camera.projection = Projection::Perspective {
            focal,
            distance: fits,
        };
        Some(camera)
    }

    /// Orthographic camera (`angle_of_view == 0`) scaled to fit the pie's outer envelope in `room`,
    /// centered vertically on the midpoint of `z_bottom..z_top`.
    fn fitted_orthographic(
        tilt: (f64, f64),
        middle: (f64, f64),
        (room_w, room_h): (f64, f64),
        (slice_radius, z_bottom, z_top): (f64, f64, f64),
    ) -> Option<Self> {
        if room_w <= 0.0 || room_h <= 0.0 {
            return None;
        }
        let (sin, cos) = tilt;
        let extent_y = 2.0 * sin.abs() + (z_top - z_bottom) * cos.abs();
        if extent_y <= 0.0 {
            return None;
        }
        let scale = (room_w / 2.0).min(room_h / extent_y);
        let z_center = f64::midpoint(z_bottom, z_top);
        let depth_bias = cos.abs() + (z_top - z_center) * sin.abs() + 1.0;
        Some(Self {
            tilt,
            projection: Projection::Orthographic {
                scale,
                z_center,
                depth_bias,
            },
            middle,
            slice_radius,
            z_bottom,
            z_top,
        })
    }

    /// The point `(x, y, z)` of the pie in the picture: `x` to the right, `y` away from the
    /// viewer and `z` up, in radii from the center of the bottom face.
    pub(crate) fn project(&self, (x, y, z): (f64, f64, f64)) -> Projected {
        let (sin, cos) = self.tilt;
        match self.projection {
            Projection::Perspective { focal, distance } => {
                let up = z * cos + y * sin;
                let depth = distance + y * cos - z * sin;
                Projected {
                    x: self.middle.0 + focal * x / depth,
                    y: self.middle.1 - focal * up / depth,
                    depth,
                }
            }
            Projection::Orthographic {
                scale,
                z_center,
                depth_bias,
            } => {
                let dz = z - z_center;
                let up = dz * cos + y * sin;
                let depth = depth_bias + y * cos - dz * sin;
                Projected {
                    x: self.middle.0 + scale * x,
                    y: self.middle.1 - scale * up,
                    depth,
                }
            }
        }
    }

    /// The direction `(x, y, z)` of the pie's space in the camera's: to the right, up the
    /// picture and away from the viewer.
    pub(crate) fn turned(&self, (x, y, z): (f64, f64, f64)) -> (f64, f64, f64) {
        let (sin, cos) = self.tilt;
        (x, z * cos + y * sin, y * cos - z * sin)
    }

    /// Screen-space half-width in pixels and 3-D depth bias (in pie radii) for an edge outline of
    /// nominal width `width_px` pixels at projected `depth`.
    pub(crate) fn outline_half_and_bias(&self, width_px: f64, depth: f64) -> (f64, f64) {
        let base_half = width_px / 2.0;
        match self.projection {
            Projection::Perspective { focal, distance } => {
                let half = if depth > 0.0 {
                    base_half * distance / depth
                } else {
                    base_half
                };
                let bias = if focal > 0.0 {
                    base_half * distance / focal
                } else {
                    0.0
                };
                (half, bias)
            }
            Projection::Orthographic { scale, .. } => {
                let bias = if scale > 0.0 { base_half / scale } else { 0.0 };
                (base_half, bias)
            }
        }
    }

    /// The nearest distance at which every point of the pie lies in front of the camera.
    fn nearest_outside(&self) -> f64 {
        let (sin, cos) = self.tilt;
        cos.abs() + self.z_top * sin.abs() + 1.0
    }

    /// Whether the pie's extent in the picture is at most `room`, its width and height.
    fn fits(&self, (width, height): (f64, f64)) -> bool {
        let (mut left, mut right) = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut top, mut bottom) = (f64::INFINITY, f64::NEG_INFINITY);
        for step in 0..RIM_POINTS {
            let (sin, cos) = trig::sin_cos(step * 360 * DEGREE / RIM_POINTS);
            for z in [self.z_bottom, self.z_top] {
                let point = self.project((cos, sin, z));
                left = left.min(point.x);
                right = right.max(point.x);
                top = top.min(point.y);
                bottom = bottom.max(point.y);
            }
        }
        right - left <= width && bottom - top <= height
    }
}
