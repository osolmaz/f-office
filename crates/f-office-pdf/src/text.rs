//! Glyphs in the form that krilla draws.
//!
//! krilla places each glyph at a pen position and then moves the pen by the glyph's advance,
//! with every value in ems. The display list gives each glyph its own origin instead, so each
//! glyph here advances to the origin of the next one, and its offset moves it to its own
//! baseline. The last glyph has no advance, because nothing follows it. krilla writes the
//! difference between these advances and the font's own advances as text position adjustments,
//! so a viewer puts every glyph at its display list origin.

use f_office_fonts::FontDb;
use f_office_paint::{Glyph, GlyphRun};
use f_office_units::Length;
use krilla::geom::Point;
use krilla::surface::Location;
use krilla::text::{GlyphId, KrillaGlyph};

use crate::{Error, exact_points, to_f32};

/// Converts `shown`, glyphs of `run` drawn from one pen position at the first of them, into
/// krilla's glyphs. The run's size must not be zero.
///
/// # Errors
///
/// Returns an error when the font lacks a glyph, or when a glyph's text range is not a range of
/// whole characters in the run's text.
pub(crate) fn glyphs(
    run: &GlyphRun,
    shown: &[Glyph],
    fonts: &FontDb,
) -> Result<Vec<KrillaGlyph>, Error> {
    let size = exact_points(run.size);
    let baseline = shown.first().map_or(Length::ZERO, |glyph| glyph.y);
    let next_origins = shown.iter().skip(1).chain(shown.last());
    shown
        .iter()
        .zip(next_origins)
        .map(|(glyph, next)| {
            if fonts.advance(run.font, glyph.id).is_none() {
                return Err(Error::UnknownGlyph {
                    font: run.font,
                    glyph: glyph.id,
                });
            }
            Ok(KrillaGlyph {
                glyph_id: GlyphId::new(glyph.id),
                text_range: run.glyph_range(glyph).ok_or(Error::TextRange)?,
                x_advance: to_f32(distance(glyph.x, next.x) / size),
                x_offset: 0.0,
                y_offset: to_f32(distance(glyph.y, baseline) / size),
                y_advance: 0.0,
                location: None,
            })
        })
        .collect()
}

/// The glyphs of a run, as ranges of its glyphs, that krilla writes each from its own pen
/// position: a glyph with the glyphs after it that show no text or a part of its text, such as
/// the glyphs of one character with its marks. A viewer copies the text of such a group once,
/// so the group stays together; every other glyph gets its own position.
pub(crate) fn positioned_groups(run: &GlyphRun) -> Vec<std::ops::Range<usize>> {
    let mut groups = Vec::new();
    let mut start = 0;
    let mut text: Option<(u32, u32)> = None;
    for (index, glyph) in run.glyphs.iter().enumerate() {
        let (from, to) = (glyph.text_start, glyph.text_end);
        let joins = match text {
            None => true,
            Some((low, high)) => from == to || (from < high && low < to),
        };
        if joins {
            text = Some(text.map_or((from, to), |(low, high)| (low.min(from), high.max(to))));
        } else {
            groups.push(start..index);
            start = index;
            text = Some((from, to));
        }
    }
    if start < run.glyphs.len() {
        groups.push(start..run.glyphs.len());
    }
    groups
}

/// Returns the distance in points from `from` to `to`.
fn distance(from: Length, to: Length) -> f64 {
    exact_points(to) - exact_points(from)
}

/// The vertical offset in ems by which two text positions next to each other differ in one
/// call of krilla, 2^-60, so that krilla gives each its own text position. krilla places a
/// text position at its pen position less the offset times the size, which for any size of a
/// run and any pen position that is not zero rounds back to the pen position.
const GROUP_NUDGE: f32 = 8.673_617e-19;

/// How far from its own place, in points, a glyph that a reader finds from the numbers of the
/// text position before it may lie, with [`Reading::allowance`]: 0.4 half-EMUs, below the half
/// that a reader rounds away.
#[expect(
    clippy::cast_precision_loss,
    reason = "the number of half-EMUs to the point is exact in double precision"
)]
const READING_ERROR: f64 = 0.4 / Length::UNITS_PER_POINT as f64;

/// How far from its own place, in points, a glyph may lie when it follows the glyph before it
/// at that glyph's own width, with no adjustment written between them: 0.2 half-EMUs.
#[expect(
    clippy::cast_precision_loss,
    reason = "the number of half-EMUs to the point is exact in double precision"
)]
const WIDTH_ERROR: f64 = 0.2 / Length::UNITS_PER_POINT as f64;

/// krilla's widths and adjustments are in thousandths of an em.
const THOUSANDTHS: f32 = 1000.0;

/// A glyph in one call of krilla that draws many groups of a run ([`joined`]): krilla's glyph,
/// with its advance in points at the run's size given whole, so that krilla's single-precision
/// sum of the advances reaches the pen position of each text position. At any other size it is
/// krilla's glyph.
#[derive(Clone, Debug)]
pub(crate) struct JoinedGlyph {
    glyph: KrillaGlyph,
    /// The advance in points at `size`.
    advance: f32,
    /// The run's size in points.
    size: f32,
}

impl krilla::text::Glyph for JoinedGlyph {
    fn glyph_id(&self) -> GlyphId {
        self.glyph.glyph_id
    }

    fn text_range(&self) -> std::ops::Range<usize> {
        self.glyph.text_range.clone()
    }

    fn x_advance(&self, size: f32) -> f32 {
        // krilla adds the advance at the run's size to its pen position, and takes the advance
        // in ems at size 1 for the adjustments between the glyphs of one text position.
        if size.to_bits() == self.size.to_bits() {
            self.advance
        } else {
            self.glyph.x_advance * size
        }
    }

    fn x_offset(&self, size: f32) -> f32 {
        self.glyph.x_offset * size
    }

    fn y_offset(&self, size: f32) -> f32 {
        self.glyph.y_offset * size
    }

    fn y_advance(&self, size: f32) -> f32 {
        self.glyph.y_advance * size
    }

    fn location(&self) -> Option<Location> {
        self.glyph.location
    }
}

/// One group of [`positioned_groups`] that a call of krilla may draw with others ([`joined`]).
pub(crate) struct Placed<'a> {
    /// The pen position of the group's first glyph in the call's space.
    pub(crate) start: Point,
    /// The group's glyphs as the display list places them.
    pub(crate) places: &'a [Glyph],
    /// The place across the page from which the call's space measures.
    pub(crate) from: Length,
    /// krilla's glyphs of the group.
    pub(crate) glyphs: &'a [KrillaGlyph],
}

impl Placed<'_> {
    /// The place of the group's glyph `index` across the call's space, in points.
    fn place(&self, index: usize) -> Option<f64> {
        self.places
            .get(index)
            .map(|glyph| exact_points(glyph.x - self.from))
    }

    /// Whether the group's glyphs lie on one baseline with no offset, so that krilla writes
    /// them in one text position with the glyphs before them.
    fn plain(&self) -> bool {
        self.glyphs
            .iter()
            .all(|glyph| glyph.x_offset.abs().to_bits() == 0 && glyph.y_offset.abs().to_bits() == 0)
    }
}

/// Where a reader finds a glyph of a text position, from the decimals that krilla writes: the
/// text position, and then each glyph's width and each adjustment, in points. A reader that
/// adds them in single precision may lie up to `allowance` points away: one unit in the last
/// place of each number that it adds, and the difference between the text position's
/// single-precision number and its decimal.
#[derive(Clone, Copy, Debug)]
struct Reading {
    place: f64,
    allowance: f64,
}

impl Reading {
    /// The reading of a text position at `pen`, the number that krilla writes for it.
    fn at(pen: f32) -> Self {
        let printed = pen.to_string().parse().unwrap_or(f64::from(pen));
        Self {
            place: printed,
            allowance: (printed - f64::from(pen)).abs(),
        }
    }

    /// The reading moved by `thousandths` of an em of a run of `size` points.
    fn moved(self, thousandths: f32, size: f32) -> Self {
        let step = thousandths / THOUSANDTHS * size;
        Self {
            place: self.place + f64::from(thousandths) * f64::from(size) / f64::from(THOUSANDTHS),
            allowance: self.allowance + f64::from(step.abs().next_up() - step.abs()),
        }
    }

    /// Whether a reader finds the glyph at `place` points.
    fn finds(self, place: f64) -> bool {
        (self.place - place).abs() + self.allowance <= READING_ERROR
    }
}

/// The advance in ems that krilla gets for a glyph of `width` thousandths of an em (krilla's
/// own width of it) in a text position at `reading`, and the reading of the glyph after it,
/// whose place is `to` points, in a run of `size` points. krilla writes the difference between
/// the advance and the width as an adjustment when it is more than a thousandth of a
/// thousandth, and carries a smaller one on to the next glyph. The advance is the width itself
/// when the next glyph lies within [`WIDTH_ERROR`] of its place at it, else the one whose
/// adjustment brings the next glyph to its place, so that krilla carries nothing.
fn step(reading: Reading, width: f32, to: f64, size: f32) -> Option<(f32, Reading)> {
    let even = reading.moved(width, size);
    let own = to_f32(f64::from(width) / f64::from(THOUSANDTHS));
    let own = [own, own.next_up(), own.next_down()]
        .into_iter()
        .find(|em| (em * THOUSANDTHS).to_bits() == width.to_bits());
    if let Some(em) = own
        && (even.place - to).abs() <= WIDTH_ERROR
    {
        return Some((em, even));
    }
    let wanted = (to - even.place) * f64::from(THOUSANDTHS) / f64::from(size);
    let em = to_f32((f64::from(width) + wanted) / f64::from(THOUSANDTHS));
    let adjustment = em * THOUSANDTHS - width;
    if adjustment.abs() > 0.001 {
        let written = adjustment / THOUSANDTHS * THOUSANDTHS;
        return Some((em, even.moved(written, size)));
    }
    own.map(|em| (em, even))
}

/// The glyphs of the first of `groups`, and of each group after it that one call of krilla
/// reaches, as that call draws them from the first group's pen position, with how many groups
/// they hold, for a run of `size` points whose glyphs have krilla's widths of `widths`. A group
/// joins when its pen position lies on the first one's line, which is not zero, when its text
/// follows the text of the group before it, and when it either goes on in the text position of
/// the glyphs before it, which a reader finds each of its glyphs from at its place
/// ([`Reading`]), as from krilla's pen position ([`pen_finds`]), or the last glyph before it has an advance whose single-precision sum with
/// krilla's pen position is the group's pen position. A group that does not go on moves down by
/// [`GROUP_NUDGE`] or not at all, so that its first glyph's offset differs from the last
/// glyph's before it, and krilla writes it from a text position of its own. krilla bounds the
/// call's drawing by the font's box at its start and by its pen position after each glyph, so
/// the last glyph's advance reaches at least `reach` points, as far as its ink may.
pub(crate) fn joined<'a>(
    groups: impl IntoIterator<Item = Placed<'a>>,
    size: f32,
    widths: impl Fn(GlyphId) -> Option<f32>,
    reach: f32,
) -> (Vec<JoinedGlyph>, usize) {
    let mut groups = groups.into_iter().peekable();
    let Some(first) = groups.peek().map(|group| group.start) else {
        return (Vec::new(), 0);
    };
    let mut joining = Joining {
        out: Vec::new(),
        pen: first.x,
        reading: None,
        ems: Vec::new(),
        size,
        widths,
    };
    let mut text_end = 0;
    let mut taken = 0;
    for group in groups {
        let text_start = group.glyphs.iter().map(|glyph| glyph.text_range.start);
        let on_line = group.start.y.to_bits() == first.y.to_bits() && first.y.abs() > 0.0;
        let follows = text_start.min().is_some_and(|text| text >= text_end);
        let joins = taken == 0 || (on_line && follows);
        if !joins || !joining.add(&group) {
            break;
        }
        let text = group.glyphs.iter().map(|glyph| glyph.text_range.end);
        text_end = text.max().unwrap_or(text_end);
        taken += 1;
    }
    if let Some(last) = joining.out.last_mut() {
        last.advance = last.advance.max(reach);
    }
    (joining.out, taken)
}

/// The glyphs of one call of krilla so far ([`joined`]).
struct Joining<W> {
    out: Vec<JoinedGlyph>,
    /// krilla's pen position before the last glyph's advance.
    pen: f32,
    /// The reading of the last glyph, while the next group may go on in its text position.
    reading: Option<Reading>,
    /// The advances in ems before each glyph of the group being added: the first of the glyph
    /// before it, and then of each of its glyphs but the last.
    ems: Vec<f32>,
    size: f32,
    widths: W,
}

impl<W: Fn(GlyphId) -> Option<f32>> Joining<W> {
    /// Adds `group`'s glyphs, unless it neither goes on in the text position of the glyphs
    /// before it nor has a text position that krilla's pen reaches.
    fn add(&mut self, group: &Placed<'_>) -> bool {
        let Some(nudge) = self.going_on(group).or_else(|| self.new_position(group)) else {
            return false;
        };
        let count = group.glyphs.len();
        for (index, glyph) in group.glyphs.iter().enumerate() {
            let em = self.ems.get(index + 1).copied().unwrap_or(glyph.x_advance);
            let advance = em * self.size;
            if index + 1 < count {
                self.pen += advance;
            }
            self.out.push(JoinedGlyph {
                glyph: KrillaGlyph {
                    x_advance: em,
                    y_offset: glyph.y_offset + nudge,
                    ..glyph.clone()
                },
                advance,
                size: self.size,
            });
        }
        true
    }

    /// The offset of the glyphs before `group`, when its glyphs go on in their text position
    /// and a reader finds each of them at its place, with the advances that it takes. krilla
    /// starts a text position of its own at its pen position where a glyph needs a text span of
    /// its own, such as a space glyph that shows a no-break space after it showed a space, so
    /// a reader must find each glyph from krilla's pen position too ([`pen_finds`]).
    fn going_on(&mut self, group: &Placed<'_>) -> Option<f32> {
        let reading = self.reading.filter(|_| group.plain())?;
        let last = self.out.last_mut()?;
        let width = (self.widths)(last.glyph.glyph_id)?;
        self.ems.clear();
        let (mut reading, mut width, mut pen) = (reading, width, self.pen);
        for (index, glyph) in group.glyphs.iter().enumerate() {
            let place = group.place(index)?;
            let (em, next) = step(reading, width, place, self.size)?;
            pen += em * self.size;
            if !next.finds(place) || !pen_finds(pen, place) {
                return None;
            }
            self.ems.push(em);
            reading = next;
            width = (self.widths)(glyph.glyph_id)?;
        }
        let em = *self.ems.first()?;
        last.glyph.x_advance = em;
        last.advance = em * self.size;
        self.pen += last.advance;
        self.reading = Some(reading);
        Some(last.glyph.y_offset)
    }

    /// The offset of `group`'s glyphs in a text position of its own, when krilla's pen reaches
    /// it, with the advances inside it, which a reader follows while it can.
    fn new_position(&mut self, group: &Placed<'_>) -> Option<f32> {
        let mut nudge = 0.0;
        if let Some(last) = self.out.last_mut() {
            last.advance = advance_to(self.pen, group.start.x)?;
            if last.glyph.y_offset.abs() < GROUP_NUDGE {
                nudge = GROUP_NUDGE;
            }
        }
        self.pen = group.start.x;
        let mut reading = group.plain().then(|| Reading::at(group.start.x));
        self.ems.clear();
        self.ems.push(0.0);
        for (index, pair) in group.glyphs.windows(2).enumerate() {
            let [glyph, _] = pair else { continue };
            let next = reading
                .zip((self.widths)(glyph.glyph_id))
                .zip(group.place(index + 1))
                .and_then(|((reading, width), place)| step(reading, width, place, self.size));
            reading = next.map(|(_, reading)| reading);
            self.ems.push(next.map_or(glyph.x_advance, |(em, _)| em));
        }
        self.reading = reading;
        Some(nudge)
    }
}

/// Whether a reader finds a glyph at `place` points from a text position that krilla writes at
/// `pen`, whether it reads the decimal that krilla prints or its single-precision number.
fn pen_finds(pen: f32, place: f64) -> bool {
    let printed = Reading::at(pen).place;
    (printed - place).abs().max((f64::from(pen) - place).abs()) <= READING_ERROR
}

/// The single-precision advance whose sum with `from` is `to`, if one of the difference and its
/// two neighbors gives it.
fn advance_to(from: f32, to: f32) -> Option<f32> {
    let difference = to - from;
    [difference, difference.next_up(), difference.next_down()]
        .into_iter()
        .find(|advance| (from + advance).to_bits() == to.to_bits())
}
