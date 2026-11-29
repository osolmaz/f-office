//! The player of metafile records: the state of the device context, and what each record does
//! with it and draws. The decoder of each format, EMF and WMF, reads each record into a command
//! for [`Player::play`].

use std::collections::HashMap;
use std::rc::Rc;

use f_office_paint::stroke as paint_stroke;
use f_office_paint::{Clip, FillRule, Image, ImageItem, Item, PathCommand, PathItem, Rgb, Turn};
use f_office_units::Length;
use f_office_units::scale::DRAWING_WHOLE;

use crate::character_set::Loss;
use crate::codes;
use crate::command::{
    Bitmap, BoxFill, Brush, Command, Decoded, Draw, Font, GraphicsMode, MixMode, Object, Pen,
    Raster, Restore, Shape, TextAlignment, TextClip, TextLine, TextUnits, WorldChange,
};
use crate::geometry::{Part, Point, Rectangle, Size};
use crate::map::{Affine, Header, Mapping, device_place, units, units_f64};
use crate::stroke;
use crate::{Drawing, FontHeight, Frame, RecordType, Text, Warned, Warning, Warnings, dib};

mod clip;
mod objects;
mod raster;

#[cfg(test)]
pub(crate) use objects::PLACE_STEPS;

/// The most objects that a file may keep, which bounds the memory of a broken file.
pub(crate) const MAX_OBJECTS: usize = 65_536;

/// The most states that `SaveDC` keeps, which bounds the memory of a broken file. A save past
/// it is counted without its state, so that each restore still goes back to its own save; a
/// restore to such a save keeps the current state.
pub(crate) const MAX_SAVED_STATES: usize = 1_024;

/// The color of the default pen and of text.
pub(crate) const BLACK: Rgb = Rgb { r: 0, g: 0, b: 0 };
/// The color of the default brush.
pub(crate) const WHITE: Rgb = Rgb {
    r: 255,
    g: 255,
    b: 255,
};

/// The state of the device context that `SaveDC` keeps.
#[derive(Clone, Debug, PartialEq)]
struct Dc {
    mapping: Mapping,
    pen: Pen,
    brush: Brush,
    font: Option<Font>,
    text_color: Rgb,
    /// The color that fills the rectangle of an opaque text record.
    background: Rgb,
    text_align: TextAlignment,
    fill_rule: FillRule,
    /// Whether the pens and the brushes draw.
    mix: MixMode,
    /// The current position in logical units.
    position: Point,
    /// The clip, or `None` for the default clip, which cuts nothing.
    clip: Option<Rc<clip::Clip>>,
}

impl Default for Dc {
    fn default() -> Self {
        Self {
            mapping: Mapping::default(),
            pen: Pen {
                color: Some(BLACK),
                width: None,
            },
            brush: Brush { color: Some(WHITE) },
            font: None,
            text_color: BLACK,
            background: WHITE,
            text_align: TextAlignment::default(),
            fill_rule: FillRule::EvenOdd,
            mix: MixMode::Draws,
            position: Point::ORIGIN,
            clip: None,
        }
    }
}

/// A figure of a path in display list units.
#[derive(Clone, Debug, Default, PartialEq)]
struct Figure {
    points: Vec<Point>,
    closed: bool,
}

/// A player of a metafile's records: the device context and its saved states, the object
/// table, the open path, and what the records drew, with the warnings.
pub(crate) struct Player {
    header: Header,
    frame: Frame,
    dc: Dc,
    saved: Vec<Dc>,
    /// The saves past [`MAX_SAVED_STATES`], above those of `saved`, which kept no state.
    saves_without_state: usize,
    objects: HashMap<u32, Object>,
    /// The free places of the object table of a WMF file.
    places: objects::FreePlaces,
    /// The figures of the path between `BeginPath` and its use, if one is open.
    path: Option<Vec<Figure>>,
    /// The drawings before the current run.
    out: Vec<Drawing>,
    /// The drawings since the clip last changed, which show inside `run_clip`.
    run: Vec<Drawing>,
    run_clip: Option<Rc<clip::Clip>>,
    /// The raster operations in one box since the last other command, which draw together.
    raster: Option<raster::Run>,
    warnings: Warnings,
}

impl Player {
    /// A player of a file with `header` into `frame`, which starts with `mapping`.
    pub(crate) fn new(header: Header, frame: Frame, mapping: Mapping) -> Self {
        Self {
            header,
            frame,
            dc: Dc {
                mapping,
                ..Dc::default()
            },
            saved: Vec::new(),
            saves_without_state: 0,
            objects: HashMap::new(),
            places: objects::FreePlaces::default(),
            path: None,
            out: Vec::new(),
            run: Vec::new(),
            run_clip: None,
            raster: None,
            warnings: Warnings::new(),
        }
    }

    /// The warnings, for a decoder to add those of a record before the record plays.
    pub(crate) fn warnings(&mut self) -> &mut Warnings {
        &mut self.warnings
    }

    /// Plays a decoded record: a skipped record, a record that does not read (`None`) and one
    /// whose command the player cannot do in its state warn that they are left out.
    pub(crate) fn play(&mut self, record: RecordType, decoded: Option<Decoded<'_>>) {
        let played = match decoded {
            Some(Decoded::Command(command)) => self.apply(record, command).is_some(),
            Some(Decoded::Skipped) | None => false,
            Some(Decoded::Ignored) => true,
        };
        if !played {
            self.skipped(record);
        }
    }

    /// Does what the command of a record of the type `record` asks; `None` when the player
    /// cannot do it in its state, such as a select of an object that does not exist, a use of
    /// the path without an open path or a line of text without a font.
    fn apply(&mut self, record: RecordType, command: Command<'_>) -> Option<()> {
        if !raster_command(&command) {
            self.end_raster();
        }
        match command {
            Command::WindowExtent(extent) => self.dc.mapping.window_extent = extent,
            Command::WindowOrigin(origin) => self.dc.mapping.window_origin = origin,
            Command::MoveWindowOrigin(by) => {
                let origin = &mut self.dc.mapping.window_origin;
                *origin = origin.moved(by);
            }
            Command::ScaleWindowExtent(scale) => {
                let extent = &mut self.dc.mapping.window_extent;
                *extent = scale.of(*extent);
            }
            Command::ViewportExtent(extent) => self.dc.mapping.viewport_extent = extent,
            Command::ViewportOrigin(origin) => self.dc.mapping.viewport_origin = origin,
            Command::MoveViewportOrigin(by) => {
                let origin = &mut self.dc.mapping.viewport_origin;
                *origin = origin.moved(by);
            }
            Command::ScaleViewportExtent(scale) => {
                let extent = &mut self.dc.mapping.viewport_extent;
                *extent = scale.of(*extent);
            }
            Command::MapMode(mode) => self.dc.mapping.mode = mode,
            Command::World(world) => self.dc.mapping.world = world,
            Command::ModifyWorld(change, how) => self.modify_world(change, how),
            Command::FillRule(rule) => self.dc.fill_rule = rule,
            Command::TextAlign(alignment) => self.dc.text_align = alignment,
            Command::TextColor(color) => self.dc.text_color = color,
            Command::BackgroundColor(color) => self.dc.background = color,
            Command::MoveTo(position) => self.dc.position = position,
            Command::Save => self.save(record),
            Command::Restore(restore) => self.restore(record, Some(restore)),
            Command::ModeNotKept => self.warnings.push(Warning::StateNotHonoured { record }),
            Command::MixMode(mix) => self.dc.mix = mix,
            Command::Object(change) => self.apply_object(record, change)?,
            Command::Shape(shape) => self.shape(record, shape)?,
            Command::BeginPath => self.path = Some(Vec::new()),
            Command::CloseFigure => self.close_figure(),
            Command::AbortPath => self.path = None,
            Command::DrawPath { fill, stroke } => self.draw_path(fill, stroke)?,
            Command::Clip(change) => self.apply_clip(change)?,
            Command::FillBox { corners, fill } => self.fill_box(corners, fill)?,
            Command::Bitmap {
                corners,
                bitmap,
                source,
                draw: Draw::Raster(raster),
            } => self.raster_step(record, (corners, raster), Some((bitmap, source)))?,
            Command::Bitmap {
                corners,
                bitmap,
                source,
                draw,
            } => self.image(corners, (bitmap, draw == Draw::Alpha), source, record)?,
            Command::RasterBox { corners, raster } => {
                self.raster_step(record, (corners, raster), None)?;
            }
            Command::Text(line) => self.text(line, record)?,
        }
        Some(())
    }

    /// Warns that a record is left out.
    fn skipped(&mut self, record: RecordType) {
        self.warnings.push(Warning::RecordSkipped { record });
    }

    /// Warns of a record of the type `record` that the player draws in another way than it
    /// asks, when `as_asked` is false.
    fn as_asked(&mut self, record: RecordType, as_asked: bool) {
        if !as_asked {
            self.warnings.push(Warning::RecordNotHonoured { record });
        }
    }

    /// What the file draws, with the warnings, and a warning that records are cut when the
    /// records did not reach the end record.
    pub(crate) fn finish(mut self, ended: bool) -> Warned<Vec<Drawing>> {
        self.end_raster();
        self.end_run();
        if !ended {
            self.warnings.push(Warning::RecordsCut);
        }
        Warned::new(self.out, self.warnings)
    }

    /// The transform from logical coordinates to display list units.
    fn transform(&self) -> Affine {
        self.dc.mapping.page_transform(&self.header, self.frame)
    }

    /// The length of one device pixel in display list units.
    fn pixel(&self) -> f64 {
        let Rectangle { left, right, .. } = self.header.frame;
        if right > left {
            units_f64(self.frame.width) / (right - left)
        } else {
            0.0
        }
    }

    /// `ModifyWorldTransform`: changes the world transform with `change` as `how` says.
    fn modify_world(&mut self, change: Affine, how: WorldChange) {
        let world = &mut self.dc.mapping.world;
        *world = match how {
            WorldChange::Identity => Affine::IDENTITY,
            WorldChange::LeftMultiply => change.then(*world),
            WorldChange::RightMultiply => world.then(change),
            WorldChange::Set => change,
        };
    }

    /// `SaveDC`: keeps the state, or past [`MAX_SAVED_STATES`] only counts the save, with a
    /// warning.
    fn save(&mut self, record: RecordType) {
        if self.saved.len() < MAX_SAVED_STATES {
            self.saved.push(self.dc.clone());
        } else {
            self.saves_without_state += 1;
            self.as_asked(record, false);
        }
    }

    /// `RestoreDC`: goes back to the save that `restore` names and drops the saves after it. A
    /// count that the format does not allow, or a save of a number that was not made, leaves
    /// the record out with a warning. A save that kept no state leaves the current state as it
    /// is.
    fn restore(&mut self, record: RecordType, restore: Option<Restore>) {
        let saves = self.saved.len() + self.saves_without_state;
        let keep = match restore {
            Some(Restore::Back(back)) => {
                // A restore further back than the saves goes back to the first save, where
                // GDI keeps the state; without a save both keep it.
                self.as_asked(record, back <= saves || saves == 0);
                saves.saturating_sub(back)
            }
            Some(Restore::To(number)) if number <= saves => number - 1,
            Some(Restore::To(_)) | None => return self.skipped(record),
        };
        self.saves_without_state = keep.saturating_sub(self.saved.len());
        if let Some(dc) = self.saved.get(keep).cloned() {
            self.dc = dc;
        }
        self.saved.truncate(keep);
    }

    /// Draws a line or a shape of a record of the type `record`; `None` for a place beyond the
    /// range of a length, which leaves out the shape that holds it (of polygons, that polygon
    /// and the ones after it), and after the polygons that read of a record that is cut.
    fn shape(&mut self, record: RecordType, shape: Shape) -> Option<()> {
        match shape {
            Shape::LineTo(points) => self.line_to(&points),
            Shape::BezierTo(points) => self.bezier_to(&points),
            Shape::Figures { figures, closed } => self.figures(&figures, closed),
            Shape::Polygons { polygons, cut } => self.polygons(&polygons, cut),
            Shape::Rectangle { corners, rounded } => {
                self.figures(&[corners.corners().to_vec()], true)?;
                // The corners of a rounded rectangle are drawn square.
                self.as_asked(record, !rounded);
                Some(())
            }
            Shape::Ellipse(corners) => self.ellipse(corners),
        }
    }

    /// Lines from the current position through `points`, into the open path or with the pen.
    fn line_to(&mut self, points: &[Point]) -> Option<()> {
        let transform = self.transform();
        let through = std::iter::once(self.dc.position)
            .chain(points.iter().copied())
            .map(|p| transform.apply(p))
            .collect();
        if let Some(&last) = points.last() {
            self.dc.position = last;
        }
        self.draw_open(through)
    }

    /// Bézier curves from the current position, three points for each curve. Each curve is
    /// cut on the page. A control beyond the range of a length leaves out all the curves, with
    /// `None`, and the current position still moves to the last end.
    fn bezier_to(&mut self, points: &[Point]) -> Option<()> {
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

    /// An open line in display list units: a part of the open path, or a stroke.
    fn draw_open(&mut self, points: Vec<Point>) -> Option<()> {
        if let Some(path) = self.path.as_mut() {
            match path.last_mut() {
                Some(figure) if !figure.closed => {
                    figure.points.extend(points.into_iter().skip(1));
                }
                _ => path.push(Figure {
                    points,
                    closed: false,
                }),
            }
            return Some(());
        }
        let figure = Figure {
            points,
            closed: false,
        };
        self.paint(&[figure], false, true)
    }

    /// Polygons in logical units, filled with the brush in one fill under the fill rule and
    /// stroked with the pen in one stroke, so that an inner polygon can leave a hole in an outer
    /// one; `None` after them when the record is `cut`, and for a place beyond the range of a
    /// length, which leaves the record out.
    fn polygons(&mut self, polygons: &[Vec<Point>], cut: bool) -> Option<()> {
        self.figures(polygons, true)?;
        (!cut).then_some(())
    }

    /// An ellipse in its box in logical units, `EMR_ELLIPSE` or `META_ELLIPSE`: a closed figure
    /// of four curves, each cut on the page.
    fn ellipse(&mut self, rect: Rectangle) -> Option<()> {
        let transform = self.transform();
        let quarters = ellipse_quarters(rect).map(|quarter| quarter.map(|p| transform.apply(p)));
        let mut points = vec![quarters[0][0]];
        for quarter in quarters {
            points.extend(stroke::cubic(quarter)?);
        }
        let closed = true;
        self.figures_on_page(vec![Figure { points, closed }], closed)
    }

    /// Figures in logical units, each closed for a polygon: a part of the open path, or filled
    /// with the brush in one fill when closed and stroked with the pen in one stroke.
    fn figures(&mut self, logical: &[Vec<Point>], closed: bool) -> Option<()> {
        let transform = self.transform();
        let figures = logical
            .iter()
            .map(|points| Figure {
                points: points.iter().map(|p| transform.apply(*p)).collect(),
                closed,
            })
            .collect();
        self.figures_on_page(figures, closed)
    }

    /// Figures in display list units, as [`Player::figures`] draws them.
    fn figures_on_page(&mut self, figures: Vec<Figure>, closed: bool) -> Option<()> {
        if let Some(path) = self.path.as_mut() {
            path.extend(figures);
            return Some(());
        }
        self.paint(&figures, closed, true)
    }

    /// `CloseFigure`: closes the last figure of the open path.
    fn close_figure(&mut self) {
        if let Some(figure) = self.path.as_mut().and_then(|p| p.last_mut()) {
            figure.closed = true;
        }
    }

    /// A use of the open path: a fill with the brush, a stroke with the pen, or both; `None`
    /// without an open path.
    fn draw_path(&mut self, fill: bool, stroke: bool) -> Option<()> {
        let figures = self.path.take()?;
        self.paint(&figures, fill, stroke)
    }

    /// Figures in display list units, filled with the brush when `fill` asks and stroked with
    /// the pen when `stroke` asks; `None`, with nothing drawn, for a place or a pen width
    /// beyond the range of a length.
    fn paint(&mut self, figures: &[Figure], fill: bool, stroke: bool) -> Option<()> {
        let filled = if fill {
            self.fill(figures)?
        } else {
            Vec::new()
        };
        let stroked = if stroke {
            self.stroke(figures)?
        } else {
            Vec::new()
        };
        for item in filled.into_iter().chain(stroked) {
            self.push(Drawing::Item(Item::Path(item)));
        }
        Some(())
    }

    /// The fill of figures with the brush: one item, or none when the brush has no color or the
    /// figures no outline, and under the mix mode that draws nothing; `None` for a place beyond
    /// the range of a length.
    fn fill(&self, figures: &[Figure]) -> Option<Vec<PathItem>> {
        let Some(color) = self
            .dc
            .brush
            .color
            .filter(|_| self.dc.mix == MixMode::Draws)
        else {
            return Some(Vec::new());
        };
        let commands = clip::closed_commands(figures)?;
        Some(path_item(commands, color, self.dc.fill_rule))
    }

    /// The stroke of figures with the pen: one item, or none when the pen has no color or the
    /// figures no outline, and under the mix mode that draws nothing; `None` for a place or a pen
    /// width beyond the range of a length.
    fn stroke(&self, figures: &[Figure]) -> Option<Vec<PathItem>> {
        let Some(color) = self.dc.pen.color.filter(|_| self.dc.mix == MixMode::Draws) else {
            return Some(Vec::new());
        };
        let pixel = self.pixel();
        let width = self.dc.pen.width.map_or(pixel, |width| {
            let transform = self.transform();
            width * f64::midpoint(transform.scale_x(), transform.scale_y())
        });
        let half = width.max(pixel) / 2.0;
        let mut commands = Vec::new();
        for figure in figures {
            let mut points = figure.points.clone();
            if figure.closed {
                points.extend(figure.points.first().copied());
            }
            commands.extend(stroke::line(&points, half)?);
        }
        Some(path_item(commands, color, FillRule::NonZero))
    }

    /// A copy without a bitmap: a fill of a box in logical units with the brush or one color;
    /// `None` for the brush when it has no color.
    fn fill_box(&mut self, corners: Rectangle, fill: BoxFill) -> Option<()> {
        let color = match fill {
            BoxFill::Brush => self.dc.brush.color?,
            BoxFill::Color(color) => color,
        };
        let figures = clip::rectangle_figures(&[corners], self.transform());
        let commands = clip::closed_commands(&figures)?;
        self.push(Drawing::Item(Item::Path(PathItem {
            commands,
            color,
            fill_rule: FillRule::NonZero,
        })));
        Some(())
    }

    /// A bitmap of the header `info`, the bits `bits` and the color usage `usage` in the box of
    /// logical units, over what lies under it at the alpha of its pixels when `alpha` holds,
    /// with the part `source` of it (its row counted from the bottom row for a bottom-up bitmap)
    /// when it shows only a part; `None`, a skipped record, when the header does not read, when
    /// the height or the part's rows do not fit in 32 bits, when the color table holds indices
    /// into the logical palette, which the player does not keep, and for an alpha bitmap that
    /// [`dib::blended`] does not read.
    fn image(
        &mut self,
        corners: Rectangle,
        (Bitmap { info, bits, usage }, alpha): (Bitmap<'_>, bool),
        source: Option<Part>,
        record: RecordType,
    ) -> Option<()> {
        let header = dib::Header::read(info)?;
        if usage != codes::DIB_RGB_COLORS && header.colors > 0 {
            return None;
        }
        let rows = header.height;
        let full = Part {
            x: 0,
            y: 0,
            width: header.width,
            height: rows.checked_abs()?,
        };
        let shown = match source {
            Some(part) => Some(top_down(part, rows)?),
            None => None,
        };
        let image = Image::new(if alpha {
            dib::blended(info, bits)?
        } else {
            dib::bmp(info, bits)?
        });
        self.place_image(corners, (image, full, shown), record)
    }

    /// Draws `image` of the size `full`, of which the part `shown` shows, in the box of logical
    /// units `corners`, upright; a turned or slanted transform and a box that a transform or the
    /// record mirrors warn. `None` for a place or a size beyond the range of a length.
    fn place_image(
        &mut self,
        corners: Rectangle,
        (image, full, shown): (Image, Part, Option<Part>),
        record: RecordType,
    ) -> Option<()> {
        let transform = self.transform();
        let Point { x: ax, y: ay } = transform.apply(Point::new(corners.left, corners.top));
        let Point { x: bx, y: by } = transform.apply(Point::new(corners.right, corners.bottom));
        let corner = Point {
            x: ax.min(bx),
            y: ay.min(by),
        };
        let size = Size {
            width: (bx - ax).abs(),
            height: (by - ay).abs(),
        };
        let item = image_item(image, full, shown, corner, size)?;
        let [_, m12, m21, ..] = transform.0;
        self.as_asked(record, m12 == 0.0 && m21 == 0.0 && ax <= bx && ay <= by);
        self.push(Drawing::Item(Item::Image(item)));
        Some(())
    }

    /// Adds a raster operation in a box of logical units, with its source bitmap and the part
    /// of it, to the run of raster operations, which first draws when the box differs from its
    /// own. `None` when the source does not read or the brush has no color, which leaves the
    /// whole run out.
    fn raster_step(
        &mut self,
        record: RecordType,
        (corners, raster): (Rectangle, Raster),
        source: Option<(Bitmap<'_>, Option<Part>)>,
    ) -> Option<()> {
        if self
            .raster
            .as_ref()
            .is_some_and(|run| run.corners != corners)
        {
            self.end_raster();
        }
        let operand = match (raster, source) {
            (Raster::SourceAnd | Raster::SourceOr | Raster::SourceXor, Some(source)) => {
                source_pixels(source).map(raster::Operand::Pixels)
            }
            (Raster::BrushAnd | Raster::BrushXor, _) => {
                self.dc.brush.color.map(raster::Operand::Brush)
            }
            (Raster::Invert, _) => Some(raster::Operand::Nothing),
            _ => None,
        };
        let run = self.raster.get_or_insert_with(|| raster::Run::new(corners));
        let Some(operand) = operand else {
            run.broken = true;
            return None;
        };
        run.push(raster, operand, record);
        Some(())
    }

    /// Draws the run of raster operations, if one is open, as one image, or nothing when every
    /// pixel keeps what lies under it. A run with a record that did not read, and one whose
    /// image does not fit, warn that each of its records is left out.
    fn end_raster(&mut self) {
        let Some(run) = self.raster.take() else {
            return;
        };
        let composed = run.composed();
        if !run.broken && composed.clear() {
            return;
        }
        let drawn = !run.broken && self.raster_image(&run, &composed).is_some();
        if !drawn {
            for record in run.records {
                self.skipped(record);
            }
        }
    }

    /// Draws the image of a run in its box; `None` when it does not fit.
    fn raster_image(&mut self, run: &raster::Run, composed: &raster::Composed) -> Option<()> {
        let width = i32::try_from(composed.width).ok()?;
        let height = i32::try_from(composed.height).ok()?;
        let image = Image::new(dib::with_alpha(width, -height, &composed.pixels)?);
        let full = Part {
            x: 0,
            y: 0,
            width,
            height,
        };
        let record = *run.records.first()?;
        self.place_image(run.corners, (image, full, None), record)
    }

    /// A line of text of a record of the type `record`, after the fill of its background
    /// rectangle with the background color, which shows as its clip says; `None` for 8-bit text
    /// without a selected font, and when [`Player::placed_text`] leaves it out. A line without
    /// characters draws only its background.
    fn text(&mut self, line: TextLine<'_>, record: RecordType) -> Option<()> {
        let TextLine {
            text,
            reference,
            advances,
            clip,
            background,
            mode,
        } = line;
        if let Some(rectangle) = background {
            let color = self.dc.background;
            self.fill_box(rectangle, BoxFill::Color(color))?;
        }
        if text.is_empty() {
            return Some(());
        }
        let text = match text {
            TextUnits::Wide(text) => text,
            TextUnits::Narrow(bytes) => self.decoded(bytes, record)?,
        };
        let text = Drawing::Text(self.placed_text(text, reference, (advances, mode), record)?);
        match clip {
            TextClip::Whole => self.push(text),
            TextClip::Inside(rectangle) => self.push_in_rectangle(text, rectangle, record)?,
            TextClip::NotDrawn => {
                let option = codes::ETO_CLIPPED;
                self.warnings
                    .push(Warning::OptionNotHonoured { record, option });
                self.push(text);
            }
        }
        Some(())
    }

    /// 8-bit text in the code page of the selected font's character set (MS-WMF 2.3.3.5), with
    /// a warning when a byte does not read as that page asks; `None` without a selected font.
    fn decoded(&mut self, bytes: &[u8], record: RecordType) -> Option<String> {
        let charset = self.dc.font.as_ref()?.charset;
        let decoded = charset.decode(bytes);
        if let Some(loss) = decoded.loss {
            let code_page = charset.code_page();
            self.warnings.push(match loss {
                Loss::PageNotDecoded => Warning::CodePageNotDecoded { record, code_page },
                Loss::ByteNotDefined => Warning::ByteNotDefined { record, code_page },
            });
        }
        Some(decoded.text)
    }

    /// A line of text of a record of the type `record` at the reference point in logical
    /// units, or at the current position with `TA_UPDATECP`, with the selected font, turned by
    /// its escapement. A font without a height is left out. In `GM_COMPATIBLE` a turned or
    /// slanted transform, which draws the line level, and `TA_UPDATECP` without advances, which
    /// leaves the current position where it is, warn.
    fn placed_text(
        &mut self,
        text: String,
        reference: Point,
        (advances, mode): (Option<Vec<f64>>, GraphicsMode),
        record: RecordType,
    ) -> Option<Text> {
        let font = self.dc.font.clone()?;
        if font.height == 0 {
            return None;
        }
        let reference = if self.dc.text_align.updates_position {
            self.as_asked(record, advances.is_some());
            let start = self.dc.position;
            let total: f64 = advances.iter().flatten().sum();
            self.dc.position.x += total;
            start
        } else {
            reference
        };
        let transform = self.transform();
        let Point { x, y } = transform.apply(reference);
        let ((em, scale), turn) = self.line_scales(baseline_direction(font.escapement), mode)?;
        let height = units(f64::from(font.height.unsigned_abs()) * em)?;
        let (x, y) = (units(x)?, units(y)?);
        let advances = match advances {
            Some(list) => Some(
                list.iter()
                    .map(|a| units(a * scale))
                    .collect::<Option<_>>()?,
            ),
            None => None,
        };
        let [_, m12, m21, ..] = transform.0;
        self.as_asked(
            record,
            mode == GraphicsMode::Advanced || (m12 == 0.0 && m21 == 0.0),
        );
        Some(Text {
            text,
            face: font.face,
            height: if font.height < 0 {
                FontHeight::Em(height)
            } else {
                FontHeight::Cell(height)
            },
            logical_height: font.height.unsigned_abs(),
            weight: font.weight,
            italic: font.italic,
            underline: font.underline,
            charset: font.charset_value,
            pitch_and_family: font.pitch_and_family,
            color: self.dc.text_color,
            x,
            y,
            align: self.dc.text_align.align,
            advances,
            turn,
        })
    }

    /// The scale of the em and of the advances of a line in the graphics mode `mode`, whose
    /// baseline runs in the unit direction `direction` in logical units, and its turn.
    fn line_scales(
        &self,
        direction: (f64, f64),
        mode: GraphicsMode,
    ) -> Option<((f64, f64), Option<Turn>)> {
        Some(match mode {
            // GDI lays the line out upright in device pixels, and the picture's frame then
            // stretches it onto the page, glyphs too.
            GraphicsMode::Compatible => {
                let device = self.dc.mapping.device_transform(&self.header);
                let place = device_place(&self.header, self.frame);
                let (line_scale, turn) = line_stretch(direction, place)?;
                let along = device.scale_along(direction);
                ((device.scale_y() * line_scale, along * line_scale), turn)
            }
            // The world transform turns the line and sizes its glyphs by its step down a
            // glyph, and stretches the advances by its step along the line; the mapping and
            // the frame then carry the line, glyphs too.
            GraphicsMode::Advanced => {
                let world = self.dc.mapping.world;
                let after = Mapping {
                    world: Affine::IDENTITY,
                    ..self.dc.mapping
                }
                .page_transform(&self.header, self.frame);
                let (step_x, step_y) = world.vector(direction);
                let length = step_x.hypot(step_y);
                let size = world.scale_along((-direction.1, direction.0));
                if !length.is_normal() || !size.is_normal() {
                    return None;
                }
                let (cos, sin) = (step_x / length, step_y / length);
                let glyphs =
                    Affine([cos * size, sin * size, -sin * size, cos * size, 0.0, 0.0]).then(after);
                let (line_scale, turn) = line_stretch((1.0, 0.0), glyphs)?;
                ((line_scale, line_scale * length / size), turn)
            }
        })
    }
}

/// The direction of a unit step along a baseline that lies `escapement` tenths of a degree
/// counterclockwise from the x-axis, with y down.
fn baseline_direction(escapement: i32) -> (f64, f64) {
    let radians = (f64::from(escapement) / 10.0).to_radians();
    (radians.cos(), -radians.sin())
}

/// How `place`, without its move, carries a line of text whose baseline runs in the unit
/// direction `along` onto the page: the scale at which the line is laid out level, and the
/// turn, in millionths, that takes the level line onto the page; `None` as the turn for a level line that `place` stretches alike both ways. The
/// scale is the stretch of the em's height across the baseline, so that the turn keeps that
/// height, as a glyph's size is read back from a PDF.
fn line_stretch(along: (f64, f64), place: Affine) -> Option<(f64, Option<Turn>)> {
    let length = place.scale_along(along);
    let scale = place.determinant().abs() / length;
    if !scale.is_normal() {
        return None;
    }
    let (along_x, along_y) = place.vector(along);
    let (down_x, down_y) = place.vector((-along.1, along.0));
    let millionths = |value: f64| i32::try_from(units(value * f64::from(Turn::SCALE))?).ok();
    let turn = Turn {
        xx: millionths(along_x / scale)?,
        yx: millionths(along_y / scale)?,
        xy: millionths(down_x / scale)?,
        yy: millionths(down_y / scale)?,
    };
    let level = Turn {
        xx: Turn::SCALE,
        yx: 0,
        xy: 0,
        yy: Turn::SCALE,
    };
    Some((scale, (turn != level).then_some(turn)))
}

/// A path item of `commands`, or none without commands.
fn path_item(commands: Vec<PathCommand>, color: Rgb, fill_rule: FillRule) -> Vec<PathItem> {
    if commands.is_empty() {
        return Vec::new();
    }
    vec![PathItem {
        commands,
        color,
        fill_rule,
    }]
}

/// Whether a command is a raster operation, which joins the run of raster operations.
const fn raster_command(command: &Command<'_>) -> bool {
    matches!(
        command,
        Command::RasterBox { .. }
            | Command::Bitmap {
                draw: Draw::Raster(_),
                ..
            }
    )
}

/// The part `part` of a bitmap of `rows` rows, whose row counts from the bottom row for a
/// bottom-up bitmap (a positive height), with its row counted from the top; `None` when the rows
/// do not fit in 32 bits.
fn top_down(part: Part, rows: i32) -> Option<Part> {
    let top_row = if rows > 0 {
        rows.checked_sub(part.y)?.checked_sub(part.height)?
    } else {
        part.y
    };
    Some(Part { y: top_row, ..part })
}

/// The colors of a source bitmap of a raster operation, of the part that shows when the record
/// gives one; `None` when the bitmap does not read, holds indices into the logical palette or
/// the part does not lie inside it.
fn source_pixels(
    (Bitmap { info, bits, usage }, source): (Bitmap<'_>, Option<Part>),
) -> Option<dib::Pixels> {
    let header = dib::Header::read(info)?;
    if usage != codes::DIB_RGB_COLORS && header.colors > 0 {
        return None;
    }
    let pixels = dib::pixels(info, bits)?;
    match source {
        Some(part) => pixels.part(top_down(part, header.height)?),
        None => Some(pixels),
    }
}

/// The item of a bitmap of the size `full` whose part `shown` shows in the box at `corner` of
/// `size` on the page, in display list units, or the whole bitmap without a part; `None` for a
/// place or a size beyond the range of a length.
fn image_item(
    image: Image,
    full: Part,
    shown: Option<Part>,
    corner: Point,
    size: Size,
) -> Option<ImageItem> {
    let Point { x: left, y: top } = corner;
    let Size { width, height } = size;
    let shown_box = page_box(left, top, width, height)?;
    let (place, clip) = match shown.filter(|part| *part != full) {
        Some(part) if part.width > 0 && part.height > 0 => {
            let (fx, fy) = (
                width / f64::from(part.width),
                height / f64::from(part.height),
            );
            let whole = page_box(
                left - f64::from(part.x) * fx,
                top - f64::from(part.y) * fy,
                f64::from(full.width) * fx,
                f64::from(full.height) * fy,
            )?;
            (whole, Some(shown_box))
        }
        _ => (shown_box, None),
    };
    Some(ImageItem {
        x: place.x,
        y: place.y,
        width: place.width,
        height: place.height,
        clip,
        turn: None,
        image,
    })
}

/// A box on the page in display list units, as the place and the size of a bitmap; `None` for a
/// place or a size beyond the range of a length.
fn page_box(left: f64, top: f64, width: f64, height: f64) -> Option<Clip> {
    let length = |value: f64| units(value).map(Length::from_units);
    Some(Clip {
        x: length(left)?,
        y: length(top)?,
        width: length(width)?,
        height: length(height)?,
    })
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
    // The control points of a quarter circle lie this far along its tangents.
    #[expect(
        clippy::cast_precision_loss,
        reason = "both numbers are far below 2^52"
    )]
    let kappa = paint_stroke::KAPPA as f64 / DRAWING_WHOLE as f64;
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
