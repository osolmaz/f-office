//! The triangles of a pie in its picture: for each slice its top, its outer wall and its two
//! cut faces, each in the slice's color lit by one light fixed to the camera. The rim of a slice
//! is cut into steps of at most [`STEP`], each step of the wall with its own light.

use super::camera::Camera;
use crate::samples::Triangle;
use crate::{DEGREE, Pie, Slice, trig};

/// The widest step of a slice's rim.
const STEP: i64 = DEGREE;

/// A full turn.
const FULL_TURN: i64 = 360 * DEGREE;

/// The share of a face's color that it keeps without light.
const AMBIENT: f64 = 0.3895;

/// The light in the camera's space, to the right, up the picture and away from the viewer: a
/// face whose outward normal is `n` keeps [`AMBIENT`] and the dot product of `n` and this, when
/// above 0, of its color. It comes from the left, from above and from the viewer's side alike.
const LIGHT: (f64, f64, f64) = (-LIGHT_PART, LIGHT_PART, -LIGHT_PART);

/// Each part of [`LIGHT`].
const LIGHT_PART: f64 = 0.4355;

/// The triangles of `pie` seen by `camera`.
pub(crate) fn triangles(pie: &Pie, camera: &Camera) -> Vec<Triangle> {
    let mut out = Vec::new();
    for slice in &pie.slices {
        if slice.swing.0 > 0 {
            slice_triangles(slice, camera, &mut out);
        }
    }
    out
}

/// The triangles of `slice` seen by `camera`, added to `out`.
fn slice_triangles(slice: &Slice, camera: &Camera, out: &mut Vec<Triangle>) {
    let swing = slice.swing.0.min(FULL_TURN);
    let steps = (swing + STEP - 1) / STEP;
    let (bottom, top) = (camera.z_bottom, camera.z_top);
    let r = camera.slice_radius;
    let shift = f64::from(slice.explosion) / 100.0 * r;
    let (bsin, bcos) = trig::sin_cos(slice.start.0 + swing / 2);
    let (ox, oy) = (shift * bcos, -shift * bsin);
    let rim: Vec<(f64, f64)> = (0..=steps)
        .map(|step| {
            let (sin, cos) = trig::sin_cos(slice.start.0 + swing * step / steps);
            (cos, -sin)
        })
        .collect();
    let lit = |normal| tone(slice.color, brightness(camera.turned(normal)));
    let top_color = lit((0.0, 0.0, 1.0));
    let center = (
        camera.project((ox, oy, bottom)),
        camera.project((ox, oy, top)),
    );
    for pair in rim.windows(2) {
        let &[(x0, y0), (x1, y1)] = pair else {
            continue;
        };
        let (p0, p1) = ((ox + r * x0, oy + r * y0), (ox + r * x1, oy + r * y1));
        let low = [(p0.0, p0.1, bottom), (p1.0, p1.1, bottom)].map(|p| camera.project(p));
        let high = [(p0.0, p0.1, top), (p1.0, p1.1, top)].map(|p| camera.project(p));
        let (x, y) = (x0 + x1, y0 + y1);
        let length = x.hypot(y);
        let wall = lit((x / length, y / length, 0.0));
        out.push(Triangle {
            corners: [center.1, high[0], high[1]],
            color: top_color,
        });
        out.push(Triangle {
            corners: [low[0], high[0], high[1]],
            color: wall,
        });
        out.push(Triangle {
            corners: [low[0], high[1], low[1]],
            color: wall,
        });
    }
    if swing < FULL_TURN {
        // Word lights a 3-D pie's radial cut faces with the inward-pointing horizontal normal
        // (`(y, -x)` at `start`, `(-y, x)` at `end`).
        let start = rim.first().map(|&(x, y)| ((x, y), (y, -x)));
        let end = rim.last().map(|&(x, y)| ((x, y), (-y, x)));
        for ((x, y), (across, along)) in [start, end].into_iter().flatten() {
            let cut = lit((across, along, 0.0));
            let (px, py) = (ox + r * x, oy + r * y);
            let edge = [(px, py, bottom), (px, py, top)].map(|p| camera.project(p));
            out.push(Triangle {
                corners: [center.0, center.1, edge[1]],
                color: cut,
            });
            out.push(Triangle {
                corners: [center.0, edge[1], edge[0]],
                color: cut,
            });
        }
    }
}

/// The share of its color that a face keeps whose outward normal in the camera's space is
/// `normal`.
fn brightness((x, y, z): (f64, f64, f64)) -> f64 {
    let (lx, ly, lz) = LIGHT;
    AMBIENT + (x * lx + y * ly + z * lz).max(0.0)
}

/// `color` at `share` of each channel, rounded to the nearest, at most 255.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is clamped to a channel's range before the cast"
)]
fn tone(color: [u8; 3], share: f64) -> [u8; 3] {
    color.map(|channel| (f64::from(channel) * share).round().clamp(0.0, 255.0) as u8)
}
