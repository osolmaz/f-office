//! Geometry construction, opaque fills, and pen strokes for the EMF+ player.

use f_office_paint::stroke as paint_stroke;
use f_office_paint::{FillRule, Item, PathCommand, PathItem};
use f_office_units::scale::DRAWING_WHOLE;

use crate::geometry::Point;
use crate::map::{Affine, units_f64};
use crate::{Drawing, Frame, stroke};

use super::objects::{EpDashStyle, EpPath, EpPen};
use super::read::{Argb, EpRect};

/// EMF+ point-type codes (MS-EMFPLUS 2.1.1.24 `PathPointType`).
const PT_START: u8 = 0;
const PT_LINE: u8 = 1;
const PT_BEZIER: u8 = 3;
const PT_CLOSE: u8 = 0x80;

/// EMF+ unit codes (MS-EMFPLUS 2.1.1.33 `UnitType`).
pub(super) const UNIT_WORLD: u32 = 0;
pub(super) const UNIT_DISPLAY: u32 = 1;
pub(super) const UNIT_PIXEL: u32 = 2;
pub(super) const UNIT_POINT: u32 = 3;
pub(super) const UNIT_INCH: u32 = 4;
pub(super) const UNIT_DOCUMENT: u32 = 5;
pub(super) const UNIT_MILLIMETER: u32 = 6;

/// One figure (subpath) in page display-list coordinates.
#[derive(Clone, Debug)]
pub(super) struct EpFigure {
    pub(super) points: Vec<Point>,
    pub(super) closed: bool,
}

/// Converts an `EpRect` into a closed 4-corner figure mapped by `transform`.
pub(super) fn rect_figure(rect: EpRect, transform: Affine) -> EpFigure {
    EpFigure {
        points: rect.corners().map(|p| transform.apply(p)).to_vec(),
        closed: true,
    }
}

/// Converts an `EpRect` into a closed ellipse figure using 4 cubic Bézier quarter curves.
pub(super) fn ellipse_figure(rect: EpRect, transform: Affine) -> Option<EpFigure> {
    #[expect(
        clippy::cast_precision_loss,
        reason = "both constants are well below 2^52"
    )]
    let kappa = paint_stroke::KAPPA as f64 / DRAWING_WHOLE as f64;
    let cx = rect.x + rect.w / 2.0;
    let cy = rect.y + rect.h / 2.0;
    let rx = rect.w / 2.0;
    let ry = rect.h / 2.0;
    let (kx, ky) = (rx * kappa, ry * kappa);
    let at = |dx: f64, dy: f64| transform.apply(Point::new(cx + dx, cy + dy));
    let quarters = [
        [at(rx, 0.0), at(rx, ky), at(kx, ry), at(0.0, ry)],
        [at(0.0, ry), at(-kx, ry), at(-rx, ky), at(-rx, 0.0)],
        [at(-rx, 0.0), at(-rx, -ky), at(-kx, -ry), at(0.0, -ry)],
        [at(0.0, -ry), at(kx, -ry), at(rx, -ky), at(rx, 0.0)],
    ];
    let mut points = vec![quarters[0][0]];
    for quarter in quarters {
        points.extend(stroke::cubic(quarter)?);
    }
    Some(EpFigure {
        points,
        closed: true,
    })
}

struct PathBuilder {
    transform: Affine,
    figures: Vec<EpFigure>,
    cur: Vec<Point>,
    current: Point,
    start: Point,
}

impl PathBuilder {
    const fn new(transform: Affine) -> Self {
        Self {
            transform,
            figures: Vec::new(),
            cur: Vec::new(),
            current: Point::ORIGIN,
            start: Point::ORIGIN,
        }
    }

    fn flush(&mut self, closed: bool) {
        let points = std::mem::take(&mut self.cur);
        if points.len() >= 2 {
            self.figures.push(EpFigure { points, closed });
        }
        if closed {
            self.current = self.start;
        }
    }

    fn step(&mut self, path: &EpPath, idx: usize) -> Option<usize> {
        let pt = *path.points.get(idx)?;
        let ty = *path.types.get(idx)?;
        match ty & 0x07 {
            PT_START => {
                self.flush(false);
                self.current = pt;
                self.start = pt;
                self.cur.push(self.transform.apply(pt));
                Some(idx + 1)
            }
            PT_LINE => {
                self.step_line(pt, ty & PT_CLOSE != 0);
                Some(idx + 1)
            }
            PT_BEZIER => self.step_bezier(path, idx, pt),
            _ => None,
        }
    }

    fn step_line(&mut self, pt: Point, closes: bool) {
        if self.cur.is_empty() {
            self.cur.push(self.transform.apply(self.current));
        }
        self.current = pt;
        self.cur.push(self.transform.apply(pt));
        if closes {
            self.flush(true);
        }
    }

    fn step_bezier(&mut self, path: &EpPath, idx: usize, c1: Point) -> Option<usize> {
        let (c2, end) = (*path.points.get(idx + 1)?, *path.points.get(idx + 2)?);
        let end_ty = *path.types.get(idx + 2)?;
        if self.cur.is_empty() {
            self.cur.push(self.transform.apply(self.current));
        }
        let controls = [self.current, c1, c2, end].map(|p| self.transform.apply(p));
        self.cur.extend(stroke::cubic(controls)?);
        self.current = end;
        if end_ty & PT_CLOSE != 0 {
            self.flush(true);
        }
        Some(idx + 3)
    }
}

/// Converts an [`EpPath`] into page-space [`EpFigure`]s, flattening cubic Bézier segments in page
/// space.
pub(super) fn path_to_figures(path: &EpPath, transform: Affine) -> Option<Vec<EpFigure>> {
    if path.points.len() != path.types.len() {
        return None;
    }
    let mut builder = PathBuilder::new(transform);
    let mut idx = 0_usize;
    while idx < path.points.len() {
        idx = builder.step(path, idx)?;
    }
    builder.flush(false);
    Some(builder.figures)
}

/// Converts page-space figures into closed `PathCommand`s suitable for a fill or clip.
pub(super) fn closed_commands(figures: &[EpFigure]) -> Option<Vec<PathCommand>> {
    let mut commands = Vec::new();
    for figure in figures {
        let mut points = figure.points.iter();
        if let Some(first) = points.next() {
            commands.push(PathCommand::MoveTo(stroke::point(*first)?));
            for p in points {
                commands.push(PathCommand::LineTo(stroke::point(*p)?));
            }
            commands.push(PathCommand::Close);
        }
    }
    Some(commands)
}

/// Builds display-list drawings for filling `figures` with `argb` under `fill_rule`.
///
/// Opaque colors emit a crisp vector [`Item::Path`]; fully transparent colors emit nothing;
/// semi-transparent colors (`0 < a < 255`) fail closed (`None`) so dual EMF+ files fall back to
/// GDI until vector alpha is represented directly in `f-office-paint`.
pub(super) fn fill_figures(
    figures: &[EpFigure],
    argb: Argb,
    fill_rule: FillRule,
) -> Option<Vec<Drawing>> {
    if argb.is_clear() {
        return Some(Vec::new());
    }
    if !argb.is_opaque() {
        return None;
    }
    let commands = closed_commands(figures)?;
    fill_commands(commands, argb, fill_rule)
}

/// Emits a filled vector path for opaque `argb`, nothing for clear, and `None` for partial alpha.
fn fill_commands(
    commands: Vec<PathCommand>,
    argb: Argb,
    fill_rule: FillRule,
) -> Option<Vec<Drawing>> {
    if commands.is_empty() || argb.is_clear() {
        return Some(Vec::new());
    }
    if !argb.is_opaque() {
        return None;
    }
    Some(vec![Drawing::Item(Item::Path(PathItem {
        commands,
        color: argb.rgb(),
        fill_rule,
    }))])
}

/// Scale factor from an EMF+ unit to reference-device pixels `(sx, sy)` at `dpi`.
pub(super) fn unit_to_device(unit: u32, dpi: (f64, f64)) -> Option<(f64, f64)> {
    match unit {
        UNIT_WORLD | UNIT_DISPLAY | UNIT_PIXEL => Some((1.0, 1.0)),
        UNIT_POINT => Some((dpi.0 / 72.0, dpi.1 / 72.0)),
        UNIT_INCH => Some(dpi),
        UNIT_DOCUMENT => Some((dpi.0 / 300.0, dpi.1 / 300.0)),
        UNIT_MILLIMETER => Some((dpi.0 / 25.4, dpi.1 / 25.4)),
        _ => None,
    }
}

/// Strokes `figures` with `pen` into display-list drawings.
pub(super) fn stroke_figures(
    figures: &[EpFigure],
    pen: &EpPen,
    world_to_page: Affine,
    device_to_page: Affine,
    dpi: (f64, f64),
    hairline: f64,
) -> Option<Vec<Drawing>> {
    if pen.color.is_clear() {
        return Some(Vec::new());
    }
    let stroke_width = pen_width_units(pen, world_to_page, device_to_page, dpi, hairline)?;
    let half = stroke_width / 2.0;
    let pattern = dash_pattern(&pen.dash, stroke_width);
    let mut commands = Vec::new();
    for figure in figures {
        let mut pts = figure.points.clone();
        if figure.closed {
            pts.extend(figure.points.first().copied());
        }
        if let Some(pat) = pattern.as_deref() {
            commands.extend(stroke::dashed_line(&pts, half, pat, pen.cap)?);
        } else {
            commands.extend(stroke::line(
                &pts,
                half,
                (pen.cap, pen.join),
                figure.closed,
            )?);
        }
    }
    fill_commands(commands, pen.color, FillRule::NonZero)
}

fn pen_width_units(
    pen: &EpPen,
    world_to_page: Affine,
    device_to_page: Affine,
    dpi: (f64, f64),
    hairline: f64,
) -> Option<f64> {
    if pen.width == 0.0 {
        return Some(hairline);
    }
    let width = if pen.unit == UNIT_WORLD {
        let scale = f64::midpoint(world_to_page.scale_x(), world_to_page.scale_y());
        pen.width * scale
    } else {
        let (ux, uy) = unit_to_device(pen.unit, dpi)?;
        let dev_scale = f64::midpoint(ux * device_to_page.scale_x(), uy * device_to_page.scale_y());
        pen.width * dev_scale
    };
    Some(width.max(hairline))
}

fn dash_pattern(style: &EpDashStyle, width: f64) -> Option<Vec<f64>> {
    match style {
        EpDashStyle::Solid => None,
        EpDashStyle::Dash => Some(vec![3.0 * width, width]),
        EpDashStyle::Dot => Some(vec![width, width]),
        EpDashStyle::DashDot => Some(vec![3.0 * width, width, width, width]),
        EpDashStyle::DashDotDot => Some(vec![3.0 * width, width, width, width, width, width]),
        EpDashStyle::Custom(entries) => Some(entries.iter().map(|&v| v * width).collect()),
    }
}

/// Computes the hairline width in display list units for `frame` and `natural_size`.
pub(super) fn hairline_units(frame: Frame, natural_size: Option<(f64, f64)>) -> f64 {
    const NATURAL_HAIRLINE_UNITS: f64 = 3_556.0;
    let scale = match natural_size {
        Some((nat_w, nat_h)) if nat_w > 0.0 && nat_h > 0.0 => f64::midpoint(
            units_f64(frame.width) / nat_w,
            units_f64(frame.height) / nat_h,
        ),
        _ => 1.0,
    };
    NATURAL_HAIRLINE_UNITS * scale
}
