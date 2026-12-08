//! The triangles of a 3-D pie in its picture, and the points of its top face and outer rim there.

mod camera;
mod mesh;

use crate::samples;
use crate::{Angle, PicturePoint, Pie, Share, WHOLE, trig};

pub(crate) use mesh::tone;

/// Draws `pie` into RGBA pixels of `size`, or `None` when the pie fits it from no distance.
pub(crate) fn draw(size: (u32, u32), pie: &Pie) -> Option<Vec<u8>> {
    let camera = camera::Camera::fitted(size, pie)?;
    let (triangles, gradients) = mesh::triangles(pie, &camera);
    Some(samples::draw_with_gradients(size, &triangles, &gradients))
}

/// Where the point of a slice's top face at `reach` of its radius from its own apex (which is
/// pulled out by `explosion` percent of its radius), in the direction `angle`, lands in a
/// picture of `size`. `None` when the pie fits the picture from no distance or the point lands
/// outside it.
pub(crate) fn top_point(
    size: (u32, u32),
    pie: &Pie,
    angle: Angle,
    reach: Share,
    explosion: u32,
) -> Option<PicturePoint> {
    let camera = camera::Camera::fitted(size, pie)?;
    let radius = (f64::from(reach.0) / f64::from(WHOLE) + f64::from(explosion) / 100.0)
        * camera.slice_radius;
    project_point(size, &camera, angle, radius, camera.z_top)
}

/// Where the outer silhouette rim of a slice pulled out by `explosion` percent of its radius in
/// the direction `angle` lands in a picture of `size`: the bottom rim on the front half
/// (`sin(angle) > 0`, where the side wall faces the viewer) and the top rim on the back half.
pub(crate) fn rim_point(
    size: (u32, u32),
    pie: &Pie,
    angle: Angle,
    explosion: u32,
) -> Option<PicturePoint> {
    let camera = camera::Camera::fitted(size, pie)?;
    let (sin, _) = trig::sin_cos(angle.0);
    let radius = (1.0 + f64::from(explosion) / 100.0) * camera.slice_radius;
    let z = if sin >= 0.0 {
        camera.z_bottom
    } else {
        camera.z_top
    };
    project_point(size, &camera, angle, radius, z)
}

/// Projects `(radius * cos(angle), -radius * sin(angle), z)` through `camera` into picture
/// shares, or `None` if it lands outside `size`.
fn project_point(
    size: (u32, u32),
    camera: &camera::Camera,
    angle: Angle,
    radius: f64,
    z: f64,
) -> Option<PicturePoint> {
    let (sin, cos) = trig::sin_cos(angle.0);
    let point = camera.project((radius * cos, -radius * sin, z));
    Some(PicturePoint {
        across: share_of(point.x, size.0)?,
        down: share_of(point.y, size.1)?,
    })
}

/// `at` as a share of `whole`, rounded to the nearest, or `None` outside 0 to the whole.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the share is checked to lie between 0 and the whole before the cast"
)]
fn share_of(at: f64, whole: u32) -> Option<Share> {
    let units = (at / f64::from(whole) * f64::from(WHOLE)).round();
    (0.0..=f64::from(WHOLE))
        .contains(&units)
        .then_some(Share(units as u32))
}
