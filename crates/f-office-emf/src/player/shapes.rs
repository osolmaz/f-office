//! Curves, rounded rectangles, arcs, and `PolyDraw` figures for [`Player`].

use std::f64::consts::{FRAC_PI_2, TAU};

use f_office_paint::stroke as paint_stroke;
use f_office_units::scale::DRAWING_WHOLE;

use super::{Figure, Player};
use crate::codes;
use crate::command::{ArcDirection, ArcKind};
use crate::geometry::{Point, Rectangle, Size};
use crate::map::Affine;
use crate::stroke;

/// Control-point fraction of a quarter ellipse (`KAPPA`).
fn quarter_kappa() -> f64 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "both numbers are far below 2^52"
    )]
    let kappa = paint_stroke::KAPPA as f64 / DRAWING_WHOLE as f64;
    kappa
}

impl Player {
    /// Bézier curves from the first point, three points for each curve, without changing the
    /// current position (`EMR_POLYBEZIER` / `EMR_POLYBEZIER16`).
    pub(super) fn bezier(&mut self, points: &[Point]) -> Option<()> {
        let (&first, rest) = points.split_first()?;
        if rest.len() < 3 {
            return None;
        }
        let transform = self.transform();
        let mut through = vec![transform.apply(first)];
        let mut start = first;
        for [c1, c2, end] in rest.as_chunks::<3>().0 {
            let controls = [start, *c1, *c2, *end].map(|p| transform.apply(p));
            through.extend(stroke::cubic(controls)?);
            start = *end;
        }
        self.figures_on_page(
            vec![Figure {
                points: through,
                closed: false,
            }],
            false,
        )
    }

    /// Bézier curves from the current position, three points for each curve. Each curve is
    /// cut on the page. A control beyond the range of a length leaves out all the curves, with
    /// `None`, and the current position still moves to the last end.
    pub(super) fn bezier_to(&mut self, points: &[Point]) -> Option<()> {
        let transform = self.transform();
        let mut through = vec![transform.apply(self.dc.position)];
        let mut start = self.dc.position;
        let mut far = false;
        for [first, second, end] in points.as_chunks::<3>().0 {
            let controls = [start, *first, *second, *end].map(|p| transform.apply(p));
            match stroke::cubic(controls) {
                Some(curve) => through.extend(curve),
                None => far = true,
            }
            start = *end;
        }
        self.dc.position = start;
        if far {
            return None;
        }
        self.draw_open(through)
    }

    /// Mixed moves, lines, Bézier curves, and closed figures (`EMR_POLYDRAW` / `EMR_POLYDRAW16`).
    pub(super) fn poly_draw(&mut self, points: &[Point], types: &[u8]) -> Option<()> {
        if points.len() != types.len() {
            return None;
        }
        let transform = self.transform();
        let (figures, end_pos) = build_poly_draw(points, types, self.dc.position, transform)?;
        self.dc.position = end_pos;
        if let Some(path) = self.path.as_mut() {
            path.extend(figures);
            return Some(());
        }
        if figures.is_empty() {
            return Some(());
        }
        if figures.iter().all(|f| f.closed) {
            return self.paint(&figures, true, true);
        }
        for figure in figures {
            let closed = figure.closed;
            self.paint(&[figure], closed, true)?;
        }
        Some(())
    }

    /// A rectangle in its box, with square corners when `ellipse` has zero width or height, or
    /// quarter-ellipse rounded corners otherwise.
    pub(super) fn round_rect(&mut self, corners: Rectangle, ellipse: Size) -> Option<()> {
        let (left, right) = (
            corners.left.min(corners.right),
            corners.left.max(corners.right),
        );
        let (top, bottom) = (
            corners.top.min(corners.bottom),
            corners.top.max(corners.bottom),
        );
        let rx = (ellipse.width.abs() / 2.0).min((right - left) / 2.0);
        let ry = (ellipse.height.abs() / 2.0).min((bottom - top) / 2.0);
        if !(rx > 0.0 && ry > 0.0 && rx.is_finite() && ry.is_finite()) {
            return self.figures(&[corners.corners().to_vec()], true);
        }
        let kappa = quarter_kappa();
        let (kx, ky) = (rx * kappa, ry * kappa);
        let transform = self.transform();
        let p = |x, y| transform.apply(Point::new(x, y));
        let corner_curves = [
            [
                p(left, top + ry),
                p(left, top + ry - ky),
                p(left + rx - kx, top),
                p(left + rx, top),
            ],
            [
                p(right - rx, top),
                p(right - rx + kx, top),
                p(right, top + ry - ky),
                p(right, top + ry),
            ],
            [
                p(right, bottom - ry),
                p(right, bottom - ry + ky),
                p(right - rx + kx, bottom),
                p(right - rx, bottom),
            ],
            [
                p(left + rx, bottom),
                p(left + rx - kx, bottom),
                p(left, bottom - ry + ky),
                p(left, bottom - ry),
            ],
        ];
        let mut points = vec![corner_curves[0][0]];
        for curve in corner_curves {
            if points.last().copied() != Some(curve[0]) {
                points.push(curve[0]);
            }
            points.extend(stroke::cubic(curve)?);
        }
        self.figures_on_page(
            vec![Figure {
                points,
                closed: true,
            }],
            true,
        )
    }

    /// An ellipse in its box in logical units, `EMR_ELLIPSE` or `META_ELLIPSE`: a closed figure
    /// of four curves, each cut on the page.
    pub(super) fn ellipse(&mut self, rect: Rectangle) -> Option<()> {
        let transform = self.transform();
        let quarters = ellipse_quarters(rect).map(|quarter| quarter.map(|p| transform.apply(p)));
        let mut points = vec![quarters[0][0]];
        for quarter in quarters {
            points.extend(stroke::cubic(quarter)?);
        }
        let closed = true;
        self.figures_on_page(vec![Figure { points, closed }], closed)
    }

    /// An elliptical arc, connected arc, chord, or pie slice in its bounding box.
    pub(super) fn arc(
        &mut self,
        corners: Rectangle,
        start: Point,
        end: Point,
        kind: ArcKind,
    ) -> Option<()> {
        let (left, right) = (
            corners.left.min(corners.right),
            corners.left.max(corners.right),
        );
        let (top, bottom) = (
            corners.top.min(corners.bottom),
            corners.top.max(corners.bottom),
        );
        let (rx, ry) = ((right - left) / 2.0, (bottom - top) / 2.0);
        if !(rx > 0.0 && ry > 0.0) {
            return Some(());
        }
        let center = Point::new(f64::midpoint(left, right), f64::midpoint(top, bottom));
        let t_start = ((start.y - center.y) / ry).atan2((start.x - center.x) / rx);
        let t_end = ((end.y - center.y) / ry).atan2((end.x - center.x) / rx);
        let raw_delta = t_end - t_start;
        let delta = match self.dc.arc_direction {
            ArcDirection::CounterClockwise => raw_delta.rem_euclid(TAU) - TAU,
            ArcDirection::Clockwise => {
                let d = raw_delta.rem_euclid(TAU);
                if d == 0.0 { TAU } else { d }
            }
        };
        let transform = self.transform();
        let (mut points, end_logical) =
            elliptical_arc_points(center, (rx, ry), t_start, delta, transform)?;
        match kind {
            ArcKind::Open => self.figures_on_page(
                vec![Figure {
                    points,
                    closed: false,
                }],
                false,
            ),
            ArcKind::To => {
                let mut connected = Vec::with_capacity(points.len() + 1);
                connected.push(transform.apply(self.dc.position));
                connected.extend(points);
                self.dc.position = end_logical;
                self.draw_open(connected)
            }
            ArcKind::Chord => self.figures_on_page(
                vec![Figure {
                    points,
                    closed: true,
                }],
                true,
            ),
            ArcKind::Pie => {
                points.push(transform.apply(center));
                self.figures_on_page(
                    vec![Figure {
                        points,
                        closed: true,
                    }],
                    true,
                )
            }
        }
    }

    /// A circular arc from the current position (`EMR_ANGLEARC`), with angles in degrees
    /// counterclockwise from +x (y down).
    pub(super) fn angle_arc(
        &mut self,
        center: Point,
        radius: f64,
        start_deg: f64,
        sweep_deg: f64,
    ) -> Option<()> {
        if !(radius.is_finite() && radius >= 0.0 && start_deg.is_finite() && sweep_deg.is_finite())
        {
            return None;
        }
        if radius == 0.0 {
            return self.line_to(&[center]);
        }
        let t_start = -start_deg.to_radians();
        let mut delta = -sweep_deg.to_radians();
        if delta.abs() > 8.0 * TAU {
            delta = delta.signum() * TAU;
        }
        let transform = self.transform();
        let (points, end_logical) =
            elliptical_arc_points(center, (radius, radius), t_start, delta, transform)?;
        let mut connected = Vec::with_capacity(points.len() + 1);
        connected.push(transform.apply(self.dc.position));
        connected.extend(points);
        self.dc.position = end_logical;
        self.draw_open(connected)
    }
}

/// Accumulator for `EMR_POLYDRAW` / `EMR_POLYDRAW16` figures.
struct PolyDrawState {
    transform: Affine,
    current: Point,
    figure_start: Point,
    cur: Vec<Point>,
    figures: Vec<Figure>,
}

impl PolyDrawState {
    fn ensure_started(&mut self) {
        if self.cur.is_empty() {
            self.cur.push(self.transform.apply(self.current));
        }
    }

    fn flush(&mut self, closed: bool) {
        let points = std::mem::take(&mut self.cur);
        if points.len() >= 2 {
            self.figures.push(Figure { points, closed });
        }
        if closed {
            self.current = self.figure_start;
        }
    }

    fn step_bezier(&mut self, pts: &[Point], tys: &[u8]) -> Option<usize> {
        let ([t0, t1, t2, ..], [c1, c2, end, ..]) = (tys, pts) else {
            return None;
        };
        if *t0 != codes::PT_BEZIERTO
            || *t1 != codes::PT_BEZIERTO
            || (*t2 & !codes::PT_CLOSEFIGURE) != codes::PT_BEZIERTO
        {
            return None;
        }
        self.ensure_started();
        let controls = [self.current, *c1, *c2, *end].map(|p| self.transform.apply(p));
        self.cur.extend(stroke::cubic(controls)?);
        self.current = *end;
        if *t2 & codes::PT_CLOSEFIGURE != 0 {
            self.flush(true);
        }
        Some(3)
    }
}

/// Decodes `PolyDraw` points and type flags into page-space figures and the final position.
fn build_poly_draw(
    mut points: &[Point],
    mut types: &[u8],
    start_pos: Point,
    transform: Affine,
) -> Option<(Vec<Figure>, Point)> {
    let mut state = PolyDrawState {
        transform,
        current: start_pos,
        figure_start: start_pos,
        cur: Vec::new(),
        figures: Vec::new(),
    };
    while let (Some(&pt), Some(&ty)) = (points.first(), types.first()) {
        let base = ty & !codes::PT_CLOSEFIGURE;
        let closes = ty & codes::PT_CLOSEFIGURE != 0;
        let advance = match base {
            codes::PT_MOVETO if !closes => {
                state.flush(false);
                state.current = pt;
                state.figure_start = pt;
                state.cur.push(transform.apply(pt));
                1
            }
            codes::PT_LINETO => {
                state.ensure_started();
                state.current = pt;
                state.cur.push(transform.apply(pt));
                if closes {
                    state.flush(true);
                }
                1
            }
            codes::PT_BEZIERTO => state.step_bezier(points, types)?,
            _ => return None,
        };
        points = points.get(advance..)?;
        types = types.get(advance..)?;
    }
    state.flush(false);
    Some((state.figures, state.current))
}

/// Flattens an elliptical arc in logical space from `t_start` through `delta` radians into
/// page-space points, returning those points and the arc's logical endpoint.
fn elliptical_arc_points(
    center: Point,
    (rx, ry): (f64, f64),
    t_start: f64,
    delta: f64,
    transform: Affine,
) -> Option<(Vec<Point>, Point)> {
    let on_ellipse = |t: f64| Point::new(center.x + rx * t.cos(), center.y + ry * t.sin());
    let tangent = |t: f64| (-rx * t.sin(), ry * t.cos());
    let start_logical = on_ellipse(t_start);
    let end_logical = on_ellipse(t_start + delta);
    if delta == 0.0 {
        return Some((vec![transform.apply(start_logical)], end_logical));
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to [1.0, 32.0]"
    )]
    let segments = (delta.abs() / FRAC_PI_2).ceil().clamp(1.0, 32.0) as usize;
    #[expect(clippy::cast_precision_loss, reason = "segments <= 32")]
    let step = delta / segments as f64;
    let alpha = (4.0 / 3.0) * (step / 4.0).tan();

    let mut points = vec![transform.apply(start_logical)];
    for i in 0..segments {
        #[expect(clippy::cast_precision_loss, reason = "i < 32")]
        let a = t_start + step * i as f64;
        let b = a + step;
        let p0 = on_ellipse(a);
        let p3 = on_ellipse(b);
        let (dx0, dy0) = tangent(a);
        let (dx3, dy3) = tangent(b);
        let p1 = Point::new(p0.x + alpha * dx0, p0.y + alpha * dy0);
        let p2 = Point::new(p3.x - alpha * dx3, p3.y - alpha * dy3);
        let controls = [p0, p1, p2, p3].map(|pt| transform.apply(pt));
        points.extend(stroke::cubic(controls)?);
    }
    Some((points, end_logical))
}

/// The four quarter curves of an ellipse in its box, from its right end down and around.
fn ellipse_quarters(
    Rectangle {
        left,
        top,
        right,
        bottom,
    }: Rectangle,
) -> [[Point; 4]; 4] {
    let kappa = quarter_kappa();
    let (cx, cy) = (f64::midpoint(left, right), f64::midpoint(top, bottom));
    let (rx, ry) = ((right - left) / 2.0, (bottom - top) / 2.0);
    let (kx, ky) = (rx * kappa, ry * kappa);
    // Each point by its offset from the center.
    let at = |dx: f64, dy: f64| Point::new(cx + dx, cy + dy);
    [
        [at(rx, 0.0), at(rx, ky), at(kx, ry), at(0.0, ry)],
        [at(0.0, ry), at(-kx, ry), at(-rx, ky), at(-rx, 0.0)],
        [at(-rx, 0.0), at(-rx, -ky), at(-kx, -ry), at(0.0, -ry)],
        [at(0.0, -ry), at(kx, -ry), at(rx, -ky), at(rx, 0.0)],
    ]
}

#[cfg(test)]
mod tests;
