//! The hinter: runs the font program and the control value program once for a size, then each
//! glyph's program on its scaled outline with its four phantom points, and reads the hinted
//! advance from the phantom points (OpenType specification, "Instructing TrueType glyphs").

use std::fmt;
use std::sync::Arc;

use crate::Error;
use crate::font::Font;
use crate::glyph::{self, Component, Composite, Glyph, Simple};
use crate::math::{mul14, saturate};
use crate::state::GraphicsState;
use crate::vm::{Program, Vm, XGrid, scaled};
use crate::zone::{PHANTOMS, Zone};

/// The deepest nesting of composite glyphs.
const NESTING: u32 = 8;

/// The most components that one glyph reaches through all its levels, and the most points of
/// its outline. `maxp` counts the components and the points of a composite glyph in 16 bits
/// (`maxComponentElements`, `maxCompositePoints`), so only a hostile font reaches more, and the
/// depth limit alone lets a composite of composites reach a number of components that grows
/// as a power of its width.
const MOST_COMPONENTS: usize = u16::MAX as usize;
const MOST_POINTS: usize = u16::MAX as usize;

/// The identity transform in 2.14: xx, yx, xy, yy.
const IDENTITY: [i32; 4] = [0x4000, 0, 0, 0x4000];

/// The four phantom points of a glyph.
type Phantoms = [(i32, i32); PHANTOMS];

/// What the control value program leaves for every glyph program. A glyph program may change
/// each part, even the function table with `FDEF`, so each glyph program starts from a copy.
#[derive(Clone, Debug)]
struct Prepared {
    gs: GraphicsState,
    cvt: Vec<i32>,
    storage: Vec<i32>,
    twilight: Zone,
    functions: Vec<Option<Arc<[u8]>>>,
}

/// The bytes of the font file or collection that a hinter keeps, shared with its caller.
#[derive(Clone)]
struct FontFile(Arc<dyn AsRef<[u8]> + Send + Sync>);

impl FontFile {
    fn bytes(&self) -> &[u8] {
        (*self.0).as_ref()
    }
}

impl fmt::Debug for FontFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FontFile({} bytes)", self.bytes().len())
    }
}

/// Hints the glyphs of one font at one size for bi-level rendering: rounding goes to whole
/// pixels in both directions, and `GETINFO` answers neither grayscale nor ClearType.
///
/// The hinter owns the bytes of its font file, so that a caller can keep it for each face and
/// size and hint many glyphs with it (a kept hinter). Each glyph program starts from the state
/// that the control value program left, so a glyph's advance does not depend on the glyphs that
/// the hinter hinted before it.
#[derive(Debug)]
pub struct Hinter {
    data: FontFile,
    index: u32,
    ppem: u16,
    vm: Vm,
    prepared: Prepared,
    /// The components that the glyph being hinted has reached so far.
    components: usize,
}

impl Hinter {
    /// A hinter for the face `index` of the font file or collection `data` at `ppem` pixels per
    /// em, such as an `Arc<[u8]>` or bytes compiled into the program, which it keeps without a
    /// copy. Runs the font program and the control value program.
    ///
    /// # Errors
    ///
    /// An [`Error`] when the face does not parse, or when the font program or the control value
    /// program fails.
    pub fn new(
        data: impl AsRef<[u8]> + Send + Sync + 'static,
        index: u32,
        ppem: u16,
    ) -> Result<Self, Error> {
        Self::prepare(FontFile(Arc::new(data)), index, ppem, XGrid::Whole)
    }

    /// A hinter in the device-width mode, whose glyph programs work along x on the fine grid
    /// (`XGrid::Fine`) of 16 parts of a pixel.
    ///
    /// # Errors
    ///
    /// An [`Error`] when the face does not parse, or when the font program or the control value
    /// program fails.
    pub fn device(
        data: impl AsRef<[u8]> + Send + Sync + 'static,
        index: u32,
        ppem: u16,
    ) -> Result<Self, Error> {
        Self::prepare(FontFile(Arc::new(data)), index, ppem, XGrid::Fine)
    }

    /// A hinter whose glyph programs round along x to the grid `x_grid`, after the font
    /// program and the control value program.
    fn prepare(data: FontFile, index: u32, ppem: u16, x_grid: XGrid) -> Result<Self, Error> {
        let font = Font::parse_index(data.bytes(), index)?;
        let mut vm = Vm::new(
            font.limits(),
            i32::from(ppem),
            i32::from(font.units_per_em()),
        );
        vm.x_grid = x_grid;
        vm.cvt = font
            .control_values()
            .map(|v| vm.scale(i32::from(v)))
            .collect();
        vm.run_program(Program::Font, font.font_program())?;
        vm.gs = GraphicsState::default();
        vm.run_program(Program::ControlValue, font.control_value_program())?;
        let prepared = Prepared {
            gs: vm.gs,
            cvt: vm.cvt.clone(),
            storage: vm.storage.clone(),
            twilight: vm.zones[0].clone(),
            functions: vm.functions.clone(),
        };
        Ok(Self {
            data,
            index,
            ppem,
            vm,
            prepared,
            components: 0,
        })
    }

    /// The x of the advance point of `glyph` after its program, from the origin point, in
    /// 1/64 pixel, whatever the font says about linear scaling.
    ///
    /// # Errors
    ///
    /// An [`Error`] when the glyph's data is broken or its program fails.
    pub fn advance_64(&mut self, glyph: u16) -> Result<i64, Error> {
        let data = self.data.clone();
        let font = Font::parse_index(data.bytes(), self.index)?;
        let zone = self.hint(&font, glyph, 0, IDENTITY)?;
        let origin = zone
            .len()
            .checked_sub(PHANTOMS)
            .ok_or(Error::Glyph(glyph))?;
        Ok(i64::from(zone.current(origin + 1)?.0) - i64::from(zone.current(origin)?.0))
    }

    /// The device width of `glyph` in whole pixels: the advance point of a hinter in the
    /// device-width mode, a half rounded up.
    ///
    /// # Errors
    ///
    /// An [`Error`] when the glyph's data is broken or its program fails.
    pub fn device_width(&mut self, glyph: u16) -> Result<i32, Error> {
        let advance = self.advance_64(glyph)?;
        i32::try_from(whole_pixels(advance)).map_err(|_| Error::Glyph(glyph))
    }

    /// The advance of `glyph` in whole pixels, a half rounded up. When the font says that the
    /// advance scales linearly at this size (`head` flags bit 4 clear, or the glyph's `LTSH`
    /// threshold reached), it is the advance in font units scaled exactly. Otherwise it is
    /// the hinted advance: the distance from the origin point to the advance point in 1/64
    /// pixel after the glyph's program. A glyph without a program, or whose program the
    /// control value program turned off, keeps its scaled phantom points.
    ///
    /// # Errors
    ///
    /// An [`Error`] when the glyph's data is broken or its program fails.
    pub fn advance(&mut self, glyph: u16) -> Result<i32, Error> {
        let data = self.data.clone();
        let font = Font::parse_index(data.bytes(), self.index)?;
        if font.scales_linearly(glyph, self.ppem) {
            let advance = i64::from(font.advance(glyph).ok_or(Error::Glyph(glyph))?);
            let units = i64::from(font.units_per_em());
            let doubled = 2 * advance * i64::from(self.ppem);
            return Ok(saturate((doubled + units).div_euclid(2 * units)));
        }
        let zone = self.hint(&font, glyph, 0, IDENTITY)?;
        let origin = zone
            .len()
            .checked_sub(PHANTOMS)
            .ok_or(Error::Glyph(glyph))?;
        let width = i64::from(zone.current(origin + 1)?.0) - i64::from(zone.current(origin)?.0);
        Ok(saturate((width + 32).div_euclid(64)))
    }

    /// Hints `glyph` of `font` under `transform`, `depth` composites deep.
    fn hint(
        &mut self,
        font: &Font<'_>,
        glyph: u16,
        depth: u32,
        transform: [i32; 4],
    ) -> Result<Zone, Error> {
        if depth > NESTING {
            return Err(Error::Limit);
        }
        if depth == 0 {
            self.components = 0;
        }
        let data = font.glyph_data(glyph)?;
        match glyph::parse(glyph, data)? {
            Glyph::Empty => {
                let x_min = font.left_side_bearing(glyph).map_or(0, i32::from);
                self.simple(
                    font,
                    glyph,
                    &Simple {
                        x_min,
                        ..Simple::default()
                    },
                    transform,
                )
            }
            Glyph::Simple(simple) => self.simple(font, glyph, &simple, transform),
            Glyph::Composite(composite) => {
                self.composite(font, glyph, &composite, (depth, transform))
            }
        }
    }

    /// `x` on the grid along x of the hinter's mode ([`on_grid`]).
    fn on_fine_grid(&self, x: i32) -> i32 {
        on_grid(x, self.vm.x_grid)
    }

    /// The four phantom points of `glyph`, scaled: the origin at the left side bearing's
    /// distance left of `x_min`, the advance point one advance right of it, and the two
    /// vertical points at zero.
    fn phantoms(&self, font: &Font<'_>, glyph: u16, x_min: i32) -> Result<Phantoms, Error> {
        let advance = i32::from(font.advance(glyph).ok_or(Error::Glyph(glyph))?);
        let bearing = i32::from(font.left_side_bearing(glyph).ok_or(Error::Glyph(glyph))?);
        let origin = x_min - bearing;
        let points = [(origin, 0), (origin + advance, 0), (0, 0), (0, 0)];
        Ok(points.map(|(x, y)| (self.vm.scale(x), self.vm.scale(y))))
    }

    /// Hints a simple glyph.
    fn simple(
        &mut self,
        font: &Font<'_>,
        glyph: u16,
        simple: &Simple<'_>,
        transform: [i32; 4],
    ) -> Result<Zone, Error> {
        let phantoms = self.phantoms(font, glyph, simple.x_min)?;
        let scaled: Vec<(i32, i32)> = simple
            .points
            .iter()
            .map(|&p| apply(transform, p))
            .map(|(x, y)| (self.vm.scale(x), self.vm.scale(y)))
            .chain(phantoms)
            .collect();
        let mut on_curve = simple.on_curve.clone();
        on_curve.extend([true; PHANTOMS]);
        let mut zone = Zone {
            original: scaled.clone(),
            touched: vec![0; scaled.len()],
            current: scaled,
            on_curve,
            ends: simple.ends.clone(),
        };
        // In the device-width mode the origin and the advance point start on the fine grid;
        // the original outline keeps the exact places.
        let at = zone.current.len().saturating_sub(PHANTOMS);
        for point in zone.current.iter_mut().skip(at).take(2) {
            point.0 = self.on_fine_grid(point.0);
        }
        self.run_glyph(&mut zone, simple.instructions)?;
        Ok(zone)
    }

    /// Hints a composite glyph: hints and places each component, then runs the composite's
    /// own program on the whole. The phantom points are the composite's own, or the hinted
    /// phantom points of the component with `USE_MY_METRICS`.
    fn composite(
        &mut self,
        font: &Font<'_>,
        glyph: u16,
        composite: &Composite<'_>,
        (depth, transform): (u32, [i32; 4]),
    ) -> Result<Zone, Error> {
        let mut zone = Zone::default();
        let mut metrics = None;
        for component in &composite.components {
            self.components += 1;
            if self.components > MOST_COMPONENTS {
                return Err(Error::Limit);
            }
            let placed = compose(transform, component.transform);
            let mut part = self.hint(font, component.glyph, depth + 1, placed)?;
            let cut = part
                .len()
                .checked_sub(PHANTOMS)
                .ok_or(Error::Glyph(glyph))?;
            let phantoms = split_phantoms(&mut part, cut);
            if component.flags & Component::USE_MY_METRICS != 0 {
                metrics = Some(phantoms);
            }
            let offset = self.offset(component, &zone, &part, transform)?;
            append(&mut zone, &part, offset);
            if zone.len() > MOST_POINTS {
                return Err(Error::Limit);
            }
        }
        let (original, current) = if let Some(found) = metrics {
            found
        } else {
            let own = self.phantoms(font, glyph, composite.x_min)?;
            let mut now = own;
            for point in now.iter_mut().take(2) {
                point.0 = self.on_fine_grid(point.0);
            }
            (own, now)
        };
        zone.original.extend(original);
        zone.current.extend(current);
        zone.on_curve.extend([true; PHANTOMS]);
        zone.touched = vec![0; zone.current.len()];
        self.run_glyph(&mut zone, composite.instructions)?;
        Ok(zone)
    }

    /// Where a component goes: its offset scaled, and rounded to the grid when its flag says
    /// so, or the shift that puts its point onto a point of the components before it.
    fn offset(
        &self,
        component: &Component,
        zone: &Zone,
        part: &Zone,
        transform: [i32; 4],
    ) -> Result<(i32, i32), Error> {
        let (a, b) = component.args;
        if component.flags & Component::ARGS_ARE_XY_VALUES == 0 {
            let to = zone.current(usize::try_from(a).map_err(|_| Error::Range)?)?;
            let from = part.current(usize::try_from(b).map_err(|_| Error::Range)?)?;
            return Ok((to.0 - from.0, to.1 - from.1));
        }
        let (x, y) = apply(transform, (a, b));
        let (x, y) = (self.vm.scale(x), self.vm.scale(y));
        if component.flags & Component::ROUND_XY_TO_GRID != 0 {
            Ok(((x + 32) & !63, (y + 32) & !63))
        } else {
            Ok((x, y))
        }
    }

    /// Runs a glyph program on `zone`, from the state that the control value program left (its
    /// graphics state for a glyph, the control value table, the storage area, the twilight zone
    /// and the function table), unless the program is empty or `INSTCTRL` turned glyph programs
    /// off.
    fn run_glyph(&mut self, zone: &mut Zone, code: &[u8]) -> Result<(), Error> {
        if code.is_empty() || self.prepared.gs.instruct_control & 1 != 0 {
            return Ok(());
        }
        self.vm.gs = self.prepared.gs.for_glyph();
        self.vm.cvt.clone_from(&self.prepared.cvt);
        self.vm.storage.clone_from(&self.prepared.storage);
        self.vm.zones[0].clone_from(&self.prepared.twilight);
        self.vm.functions.clone_from(&self.prepared.functions);
        self.vm.zones[1] = std::mem::take(zone);
        let result = self.vm.run_program(Program::Glyph, code);
        *zone = std::mem::take(&mut self.vm.zones[1]);
        result
    }
}

/// Takes the phantom points from `cut` on out of `zone`: their original and current places.
fn split_phantoms(zone: &mut Zone, cut: usize) -> (Phantoms, Phantoms) {
    let take = |points: &mut Vec<(i32, i32)>| {
        let mut out = Phantoms::default();
        for (slot, point) in out.iter_mut().zip(points.split_off(cut)) {
            *slot = point;
        }
        out
    };
    let original = take(&mut zone.original);
    let current = take(&mut zone.current);
    zone.on_curve.truncate(cut);
    zone.touched.truncate(cut);
    (original, current)
}

/// Appends the points and contours of `part`, moved by `offset`, to `zone`.
fn append(zone: &mut Zone, part: &Zone, offset: (i32, i32)) {
    let base = zone.current.len();
    let moved = |p: &(i32, i32)| (p.0.saturating_add(offset.0), p.1.saturating_add(offset.1));
    zone.original.extend(part.original.iter().map(moved));
    zone.current.extend(part.current.iter().map(moved));
    zone.on_curve.extend_from_slice(&part.on_curve);
    zone.touched.extend_from_slice(&part.touched);
    zone.ends.extend(part.ends.iter().map(|end| end + base));
}

/// The point `p` under the 2.14 transform `t`: x' = xx x + xy y, y' = yx x + yy y.
fn apply(t: [i32; 4], p: (i32, i32)) -> (i32, i32) {
    if t == IDENTITY {
        return p;
    }
    let [xx, yx, xy, yy] = t;
    (
        mul14(p.0, xx) + mul14(p.1, xy),
        mul14(p.0, yx) + mul14(p.1, yy),
    )
}

/// The transform that applies `inner` first, then `outer`.
fn compose(outer: [i32; 4], inner: [i32; 4]) -> [i32; 4] {
    let [xx, yx, xy, yy] = inner;
    let (first, second) = (apply(outer, (xx, yx)), apply(outer, (xy, yy)));
    [first.0, first.1, second.0, second.1]
}

/// The plain device width of an advance: the device width in whole pixels that the
/// device-width mode gives a glyph whose origin lies at zero and whose program leaves its
/// advance point alone, for an advance of `advance` font units of a face with `units_per_em`
/// units per em at `ppem` pixels per em ([`Hinter::device_width`]). The advance point is
/// scaled to 1/64 pixel, put on the fine grid and rounded to a whole pixel, each a half rounded
/// up, so that a scaled advance rounds up from 59/128 of a pixel.
#[must_use]
pub fn plain_device_width(advance: u16, units_per_em: u16, ppem: u16) -> i32 {
    let point = scaled(i32::from(advance), i32::from(ppem), i32::from(units_per_em));
    // The scaled point stops at the largest 32-bit value, so its width in pixels fits.
    i32::try_from(whole_pixels(i64::from(on_grid(point, XGrid::Fine)))).unwrap_or(i32::MAX)
}

/// `x` in 1/64 pixel on the grid `grid` along x, a half rounded up: unchanged on the grid of
/// whole pixels, which keeps the scaled phantom points of the bi-level mode.
fn on_grid(x: i32, grid: XGrid) -> i32 {
    if grid == XGrid::Whole {
        return x;
    }
    let unit = 64 / grid.parts_per_pixel();
    x.saturating_add(unit / 2).div_euclid(unit) * unit
}

/// `x` in 1/64 pixel in whole pixels, a half rounded up.
const fn whole_pixels(x: i64) -> i64 {
    (x + 32).div_euclid(64)
}

#[cfg(test)]
mod tests;
