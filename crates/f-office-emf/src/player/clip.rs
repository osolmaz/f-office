//! The clip of an EMF file's device context (MS-EMF 2.3.2): what the records draw shows only
//! inside it.
//!
//! The device context holds a meta region and a clip region, and a drawing shows only where
//! both let it. Each is kept as the outlines that cut what the records draw, in display list
//! units as the records set them, so that a later change of the mapping does not move them, as
//! GDI keeps a clip in device pixels. A clip rectangle or a clip path or region that cuts the
//! clip adds an outline; one that replaces it leaves only its own; a region record without a
//! region gives back the default clip, which cuts nothing; `EMR_SETMETARGN` moves the clip region
//! into the meta region. The saved states keep the clip with the rest of the device context.
//! A rectangle in logical units cuts only while the world transform is the identity: under
//! another world transform, a clip rectangle, and the rectangle of a clipped text, are left out
//! with a warning.
//! The drawings that come one after another under the same clip go into one [`Clipped`] for
//! each outline, the first outline outermost, so that their order stays the order of the
//! records. The clip keeps at most [`MAX_CLIP_OUTLINES`] outlines: a clip record that would give
//! it more is left out with a warning.

use std::rc::Rc;

use f_office_paint::{FillRule, GroupClip, PathCommand};

use super::{Figure, Player};
use crate::codes;
use crate::command::{ClipChange, Combine};
use crate::geometry::Rectangle;
use crate::map::{Affine, device_place};
use crate::stroke::point;
use crate::{Clipped, Drawing, RecordType, Warning};

/// The most outlines that the clip of a device context keeps, in its meta region and its clip
/// region together. Each drawing nests one group for each outline, so the bound limits the
/// work of each drawing and the depth of its groups for a file of many clip records.
const MAX_CLIP_OUTLINES: usize = 64;

/// The clip of a device context: the outlines of its meta region and of its clip region, each
/// of which cuts what the records draw. A device context with the default clip, in which both
/// are empty, holds no clip (`None` in [`super::Dc`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Clip {
    /// The meta region (`EMR_SETMETARGN`).
    meta: Vec<GroupClip>,
    /// The clip region.
    region: Vec<GroupClip>,
}

impl Clip {
    /// The outlines of the meta region and of the clip region.
    fn outlines(&self) -> usize {
        self.meta.len() + self.region.len()
    }

    /// `drawings` inside each outline of the clip, the first outline outermost.
    fn wrap(&self, drawings: Vec<Drawing>) -> Vec<Drawing> {
        self.meta
            .iter()
            .chain(&self.region)
            .rev()
            .fold(drawings, |drawings, clip| {
                vec![Drawing::Clipped(Clipped {
                    clip: clip.clone(),
                    drawings,
                })]
            })
    }
}

impl Player {
    /// Does what a change of the clip asks; `None` when the player cannot make it, as each
    /// change says.
    pub(super) fn apply_clip(&mut self, change: ClipChange) -> Option<()> {
        match change {
            ClipChange::Intersect(rectangle) => self.intersect_clip(rectangle),
            ClipChange::Path(combine) => self.clip_path(combine),
            ClipChange::Region { combine, region } => self.clip_region(combine, region),
            ClipChange::Meta => self.meta_region(),
        }
    }

    /// `IntersectClipRect`: a rectangle in logical units cuts the clip region; `None` under a
    /// world transform other than the identity, and for a clip of more than
    /// [`MAX_CLIP_OUTLINES`] outlines.
    fn intersect_clip(&mut self, rectangle: Rectangle) -> Option<()> {
        if !self.upright() {
            return None;
        }
        let outline = outline(&[rectangle], self.transform())?;
        self.change_clip(|clip| clip.region.push(outline))
    }

    /// `SelectClipPath`: the open path replaces the clip region or cuts it, as `combine` says;
    /// `None` without an open path, for a combination that the player does not make, which
    /// still uses up the path, and for a clip of more than [`MAX_CLIP_OUTLINES`] outlines.
    fn clip_path(&mut self, combine: Option<Combine>) -> Option<()> {
        let figures = self.path.take()?;
        let outline = GroupClip {
            commands: closed_commands(&figures)?,
            fill_rule: self.dc.fill_rule,
        };
        self.combine(combine?, outline)
    }

    /// `ExtSelectClipRgn`: a region in device pixels that replaces the clip region or cuts it,
    /// or without a region the default clip region, which only a replacement gives; `None` for
    /// a combination that the player does not make, and for a clip of more than
    /// [`MAX_CLIP_OUTLINES`] outlines.
    fn clip_region(
        &mut self,
        combine: Option<Combine>,
        region: Option<Vec<Rectangle>>,
    ) -> Option<()> {
        match region {
            None if combine == Some(Combine::Replace) => {
                self.change_clip(|clip| clip.region.clear())
            }
            None => None,
            Some(rectangles) => {
                let outline = outline(&rectangles, device_place(&self.header, self.frame))?;
                self.combine(combine?, outline)
            }
        }
    }

    /// `SetMetaRgn`: the clip region moves into the meta region; `None` for a clip of more
    /// than [`MAX_CLIP_OUTLINES`] outlines.
    fn meta_region(&mut self) -> Option<()> {
        self.change_clip(|clip| {
            let region = std::mem::take(&mut clip.region);
            clip.meta.extend(region);
        })
    }

    /// Replaces the clip region with `outline`, or cuts it by `outline`, as `combine` says;
    /// `None` for a clip of more than [`MAX_CLIP_OUTLINES`] outlines.
    fn combine(&mut self, combine: Combine, outline: GroupClip) -> Option<()> {
        match combine {
            Combine::Replace => self.change_clip(|clip| clip.region = vec![outline]),
            Combine::Cut => self.change_clip(|clip| clip.region.push(outline)),
        }
    }

    /// Changes the clip of the device context; `None`, with the clip as it was, when the
    /// changed clip would have more than [`MAX_CLIP_OUTLINES`] outlines.
    fn change_clip(&mut self, change: impl FnOnce(&mut Clip)) -> Option<()> {
        let mut clip = self.dc.clip.as_deref().cloned().unwrap_or_default();
        change(&mut clip);
        if clip.outlines() > MAX_CLIP_OUTLINES {
            return None;
        }
        self.dc.clip = (clip != Clip::default()).then(|| Rc::new(clip));
        Some(())
    }

    /// Whether the world transform is the identity, under which the player cuts the drawing at a
    /// rectangle in logical units.
    fn upright(&self) -> bool {
        self.dc.mapping.world == Affine::IDENTITY
    }

    /// Puts a drawing after the others, inside the clip of the device context.
    pub(super) fn push(&mut self, drawing: Drawing) {
        let clip = self.dc.clip.clone();
        self.push_clipped(drawing, clip);
    }

    /// Puts a text of a `record` after the others, inside the clip of the device context and
    /// the rectangle of the record in logical units, which `ETO_CLIPPED` asks for. Under a
    /// world transform that is not the identity, the text goes inside the clip of the device
    /// context alone, with a warning. A corner of the rectangle beyond the range of a length
    /// leaves the text out, with `None`.
    pub(super) fn push_in_rectangle(
        &mut self,
        drawing: Drawing,
        rectangle: Rectangle,
        record: RecordType,
    ) -> Option<()> {
        if !self.upright() {
            let option = codes::ETO_CLIPPED;
            self.warnings
                .push(Warning::OptionNotHonoured { record, option });
            self.push(drawing);
            return Some(());
        }
        let outline = outline(&[rectangle], self.transform())?;
        let mut clip = self.dc.clip.as_deref().cloned().unwrap_or_default();
        clip.region.push(outline);
        self.push_clipped(drawing, Some(Rc::new(clip)));
        Some(())
    }

    /// Puts a drawing after the others, inside `clip`.
    fn push_clipped(&mut self, drawing: Drawing, clip: Option<Rc<Clip>>) {
        let same = match (&clip, &self.run_clip) {
            (None, None) => true,
            (Some(new), Some(old)) => Rc::ptr_eq(new, old) || new == old,
            _ => false,
        };
        if !same {
            self.end_run();
            self.run_clip = clip;
        }
        self.run.push(drawing);
    }

    /// Ends the run of drawings under one clip: they go after the drawings before them, inside
    /// the run's clip.
    pub(super) fn end_run(&mut self) {
        let run = std::mem::take(&mut self.run);
        let drawings = match self.run_clip.as_deref() {
            Some(clip) if !run.is_empty() => clip.wrap(run),
            _ => run,
        };
        if self.out.is_empty() {
            self.out = drawings;
        } else {
            self.out.extend(drawings);
        }
    }
}

/// The figures of rectangles, each closed, with their corners mapped by `place`.
pub(super) fn rectangle_figures(rectangles: &[Rectangle], place: Affine) -> Vec<Figure> {
    rectangles
        .iter()
        .map(|rectangle| Figure {
            points: rectangle
                .corners()
                .map(|corner| place.apply(corner))
                .to_vec(),
            closed: true,
        })
        .collect()
}

/// The outline of rectangles whose corners `place` maps onto the page, as a clip cuts at it;
/// `None` for a corner beyond the range of a length.
fn outline(rectangles: &[Rectangle], place: Affine) -> Option<GroupClip> {
    Some(GroupClip {
        commands: closed_commands(&rectangle_figures(rectangles, place))?,
        fill_rule: FillRule::NonZero,
    })
}

/// The commands of figures in display list units, each closed, as a fill or a clip closes them;
/// `None` for a place beyond the range of a length.
pub(super) fn closed_commands(figures: &[Figure]) -> Option<Vec<PathCommand>> {
    let mut commands = Vec::new();
    for figure in figures {
        let mut points = figure.points.iter();
        if let Some(first) = points.next() {
            commands.push(PathCommand::MoveTo(point(*first)?));
            for p in points {
                commands.push(PathCommand::LineTo(point(*p)?));
            }
            commands.push(PathCommand::Close);
        }
    }
    Some(commands)
}

#[cfg(test)]
mod tests;
