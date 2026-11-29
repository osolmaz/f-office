//! The camera of a pie: a perspective view at the pie's tilt, aimed at the center of its bottom
//! face, which lands at the picture's middle, with the pie's angle of view down the picture,
//! from the nearest distance at which the whole pie fits inside the picture less its margin on
//! each side.

use crate::samples::Projected;
use crate::{DEGREE, Pie, WHOLE, trig};

/// The points on each rim of the pie at which the fit measures the pie's extent.
const RIM_POINTS: i64 = 720;

/// The steps of the search for the distance.
const SEARCH_STEPS: u32 = 80;

/// The farthest distance that the search tries, in radii.
const FARTHEST: f64 = 1.0e6;

/// The camera of a pie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Camera {
    /// The sine and the cosine of the tilt.
    tilt: (f64, f64),
    /// The focal length in pixels.
    focal: f64,
    /// The picture's middle.
    middle: (f64, f64),
    /// The distance from the point looked at, in radii.
    distance: f64,
    /// The radius of each slice, in outer envelope radii (`1 / (1 + max_explosion / 100)`).
    pub(crate) slice_radius: f64,
    /// The pie's bottom face height in radii (`(base_thickness - slice_thickness) / 2`).
    pub(crate) z_bottom: f64,
    /// The pie's top face height in radii (`(base_thickness + slice_thickness) / 2`).
    pub(crate) z_top: f64,
}

impl Camera {
    /// The camera of `pie` in a picture of `size` at the nearest distance from which the pie
    /// fits, or `None` for an angle of view that is not between none and half a turn, or a pie
    /// that fits from no distance.
    pub(crate) fn fitted(size: (u32, u32), pie: &Pie) -> Option<Self> {
        if !(1..180 * DEGREE).contains(&pie.angle_of_view.0) {
            return None;
        }
        let (width, height) = (f64::from(size.0), f64::from(size.1));
        let (half_sin, half_cos) = trig::sin_cos(pie.angle_of_view.0 / 2);
        let max_explosion = pie.slices.iter().map(|s| s.explosion).max().unwrap_or(0);
        let slice_radius = 1.0 / (1.0 + f64::from(max_explosion) / 100.0);
        let base_thickness = f64::from(pie.thickness.0) / f64::from(WHOLE);
        let slice_thickness = base_thickness * slice_radius;
        let z_bottom = (base_thickness - slice_thickness) / 2.0;
        let z_top = f64::midpoint(base_thickness, slice_thickness);
        let mut camera = Self {
            tilt: trig::sin_cos(pie.tilt.0),
            focal: height / 2.0 * half_cos / half_sin,
            middle: (width / 2.0, height / 2.0),
            distance: FARTHEST,
            slice_radius,
            z_bottom,
            z_top,
        };
        let room = 1.0 - 2.0 * f64::from(pie.margin.0) / f64::from(WHOLE);
        let room = (width * room, height * room);
        let nearest = camera.nearest_outside();
        let mut fits = camera.fits(room).then_some(FARTHEST)?;
        let mut fails = nearest;
        for _ in 0..SEARCH_STEPS {
            let between = f64::midpoint(fits, fails);
            camera.distance = between;
            if camera.fits(room) {
                fits = between;
            } else {
                fails = between;
            }
        }
        camera.distance = fits;
        Some(camera)
    }

    /// The point `(x, y, z)` of the pie in the picture: `x` to the right, `y` away from the
    /// viewer and `z` up, in radii from the center of the bottom face.
    pub(crate) fn project(&self, (x, y, z): (f64, f64, f64)) -> Projected {
        let (sin, cos) = self.tilt;
        let up = z * cos + y * sin;
        let depth = self.distance + y * cos - z * sin;
        Projected {
            x: self.middle.0 + self.focal * x / depth,
            y: self.middle.1 - self.focal * up / depth,
            depth,
        }
    }

    /// The direction `(x, y, z)` of the pie's space in the camera's: to the right, up the
    /// picture and away from the viewer.
    pub(crate) fn turned(&self, (x, y, z): (f64, f64, f64)) -> (f64, f64, f64) {
        let (sin, cos) = self.tilt;
        (x, z * cos + y * sin, y * cos - z * sin)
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
