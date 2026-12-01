//! The triangles of a 3-D column chart in its picture: the gridlines on its walls, then each
//! column's right side, top and front, each over what comes before it, in an oblique
//! projection.

use crate::samples::{Projected, Triangle};
use crate::{ColumnChart, PicturePoint, PixelLength, SUBPIXELS, Share, WHOLE, trig};

/// The figure of a chart in a picture: the scales from the chart's pixels to the picture's
/// across and down, where the floor's front left corner lands, and the steps of one unit of
/// depth.
struct Projection {
    scale: (f64, f64),
    origin: (f64, f64),
    depth_step: (f64, f64),
}

impl Projection {
    /// The figure of `chart` in a picture of `size`, or `None` when the chart has no front.
    /// The figure fills the picture's pixels across and down, each with its own scale: the
    /// box has the figure's shape, and its picture has its sides' pixels rounded up, so that
    /// the figure keeps its shape on the page, where the picture covers the box.
    fn of((width, height): (u32, u32), chart: &ColumnChart) -> Option<Self> {
        let needs = Needs::of(chart)?;
        let scale = (
            f64::from(width) / needs.width,
            f64::from(height) / needs.height,
        );
        let margin = pixels(chart.margin);
        Some(Self {
            scale,
            origin: (scale.0 * margin, f64::from(height) - scale.1 * margin),
            depth_step: (needs.sin_turn, needs.sin_tilt),
        })
    }

    /// Where the point `across`, `up` and `depth` of the chart lands in the picture, in pixels.
    fn project(&self, (across, up, depth): (f64, f64, f64)) -> (f64, f64) {
        (
            self.origin.0 + self.scale.0 * (across + depth * self.depth_step.0),
            self.origin.1 - self.scale.1 * (up + depth * self.depth_step.1),
        )
    }
}

/// The size of a chart's figure with its margins before the scale, with the sines of its view.
struct Needs {
    width: f64,
    height: f64,
    front: (f64, f64),
    sin_turn: f64,
    sin_tilt: f64,
}

impl Needs {
    /// The needs of `chart`, or `None` when its front has no width or height.
    fn of(chart: &ColumnChart) -> Option<Self> {
        let front = (pixels(chart.front_width), pixels(chart.front_height));
        if front.0 <= 0.0 || front.1 <= 0.0 {
            return None;
        }
        let (sin_turn, _) = trig::sin_cos(chart.turn.0);
        let (sin_tilt, _) = trig::sin_cos(chart.tilt.0);
        let depth = pixels(chart.floor_depth);
        let (margin, room) = (pixels(chart.margin), pixels(chart.room));
        Some(Self {
            width: front.0 + (depth + room) * sin_turn + 2.0 * margin,
            height: front.1 + (depth + room) * sin_tilt + 2.0 * margin,
            front,
            sin_turn,
            sin_tilt,
        })
    }
}

/// The share of the front's width and height that the box of `chart`'s figure takes.
pub(crate) fn box_shares(chart: &ColumnChart) -> Option<(Share, Share)> {
    let needs = Needs::of(chart)?;
    let scale = (needs.front.0 / needs.width).min(needs.front.1 / needs.height);
    Some((
        share_of(scale * needs.width / needs.front.0)?,
        share_of(scale * needs.height / needs.front.1)?,
    ))
}

/// Where the point `across` and `up` of `chart`'s front lands in a picture of `size`.
pub(crate) fn front_point(
    size: (u32, u32),
    chart: &ColumnChart,
    (across, up): (PixelLength, PixelLength),
) -> Option<PicturePoint> {
    let projection = Projection::of(size, chart)?;
    let (x, y) = projection.project((pixels(across), pixels(up), 0.0));
    Some(PicturePoint {
        across: share_of(x / f64::from(size.0))?,
        down: share_of(y / f64::from(size.1))?,
    })
}

/// The triangles of `chart` in a picture of `size`, the later over the earlier, or `None`
/// when the chart has no front.
pub(crate) fn triangles(size: (u32, u32), chart: &ColumnChart) -> Option<Vec<Triangle>> {
    let projection = Projection::of(size, chart)?;
    let mut faces = Faces::default();
    let (width, depth) = (pixels(chart.front_width), pixels(chart.floor_depth));
    for line in &chart.gridlines {
        let up = pixels(line.height);
        let half = projection.scale.1 * pixels(line.width) / 2.0;
        let back_left = projection.project((0.0, up, depth));
        let back_right = projection.project((width, up, depth));
        let front_left = projection.project((0.0, up, 0.0));
        faces.line((front_left, back_left), half, line.color);
        faces.line((back_left, back_right), half, line.color);
    }
    for column in &chart.columns {
        let (left, right) = (pixels(column.left), pixels(column.right));
        let (front, back) = (pixels(column.front), pixels(column.back));
        let height = pixels(column.height);
        let [front_color, top_color, side_color] = column.colors;
        let at = |across, up, depth| projection.project((across, up, depth));
        faces.quad(
            [
                at(right, 0.0, front),
                at(right, 0.0, back),
                at(right, height, back),
                at(right, height, front),
            ],
            side_color,
        );
        faces.quad(
            [
                at(left, height, front),
                at(right, height, front),
                at(right, height, back),
                at(left, height, back),
            ],
            top_color,
        );
        faces.quad(
            [
                at(left, 0.0, front),
                at(right, 0.0, front),
                at(right, height, front),
                at(left, height, front),
            ],
            front_color,
        );
    }
    Some(faces.triangles)
}

/// The triangles of the faces drawn so far, each face nearer than those before it.
#[derive(Default)]
struct Faces {
    triangles: Vec<Triangle>,
    count: u32,
}

impl Faces {
    /// Adds the four-cornered face `corners` in `color`, over the faces before it.
    fn quad(&mut self, corners: [(f64, f64); 4], color: [u8; 3]) {
        self.count += 1;
        let depth = 1.0 / f64::from(self.count);
        let [a, b, c, d] = corners.map(|(x, y)| Projected { x, y, depth });
        self.triangles.push(Triangle {
            corners: [a, b, c],
            color,
        });
        self.triangles.push(Triangle {
            corners: [a, c, d],
            color,
        });
    }

    /// Adds the line from `from` to `to`, `half` on each side and past each end, in `color`.
    fn line(&mut self, (from, to): ((f64, f64), (f64, f64)), half: f64, color: [u8; 3]) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let length = (dx * dx + dy * dy).sqrt();
        if length == 0.0 || half <= 0.0 {
            return;
        }
        let (ux, uy) = (dx / length * half, dy / length * half);
        let (nx, ny) = (-uy, ux);
        self.quad(
            [
                (from.0 - ux - nx, from.1 - uy - ny),
                (to.0 + ux - nx, to.1 + uy - ny),
                (to.0 + ux + nx, to.1 + uy + ny),
                (from.0 - ux + nx, from.1 - uy + ny),
            ],
            color,
        );
    }
}

/// `length` in pixels.
#[expect(
    clippy::cast_precision_loss,
    reason = "a picture's lengths are far below 2^52 1,024ths of a pixel"
)]
fn pixels(length: PixelLength) -> f64 {
    length.0 as f64 / SUBPIXELS as f64
}

/// `value` as a share of a whole, rounded to the nearest, or `None` outside 0 to the whole.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the share is checked to lie between 0 and the whole before the cast"
)]
fn share_of(value: f64) -> Option<Share> {
    let units = (value * f64::from(WHOLE)).round();
    (0.0..=f64::from(WHOLE))
        .contains(&units)
        .then_some(Share(units as u32))
}
