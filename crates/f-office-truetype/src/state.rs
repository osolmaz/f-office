//! The graphics state (OpenType specification, "Graphics state summary"), with the defaults
//! that the specification gives.

use crate::math::{ONE, UNIT};
use crate::round::Round;

/// The graphics state variables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GraphicsState {
    pub(crate) auto_flip: bool,
    pub(crate) cut_in: i32,
    pub(crate) delta_base: i32,
    pub(crate) delta_shift: i32,
    /// The dual projection vector, set by `SDPVTL` from the original outline.
    pub(crate) dual: (i32, i32),
    pub(crate) freedom: (i32, i32),
    pub(crate) projection: (i32, i32),
    pub(crate) instruct_control: i32,
    pub(crate) loop_count: i32,
    pub(crate) min_distance: i32,
    pub(crate) round: Round,
    pub(crate) rp: [usize; 3],
    pub(crate) single_width_cut_in: i32,
    pub(crate) single_width: i32,
    pub(crate) zp: [usize; 3],
}

impl Default for GraphicsState {
    fn default() -> Self {
        Self {
            auto_flip: true,
            cut_in: ONE * 17 / 16,
            delta_base: 9,
            delta_shift: 3,
            dual: (UNIT, 0),
            freedom: (UNIT, 0),
            projection: (UNIT, 0),
            instruct_control: 0,
            loop_count: 1,
            min_distance: ONE,
            round: Round::GRID,
            rp: [0; 3],
            single_width_cut_in: 0,
            single_width: 0,
            zp: [1; 3],
        }
    }
}

impl GraphicsState {
    /// The state that a glyph program starts in: the state that the control value program left,
    /// with the vectors, reference points, zone pointers and loop of the defaults. With
    /// `INSTCTRL` selector 2 set, every variable starts at its default.
    pub(crate) fn for_glyph(self) -> Self {
        let defaults = Self::default();
        if self.instruct_control & 2 != 0 {
            return Self {
                instruct_control: self.instruct_control,
                ..defaults
            };
        }
        Self {
            dual: defaults.dual,
            freedom: defaults.freedom,
            projection: defaults.projection,
            loop_count: 1,
            rp: defaults.rp,
            zp: defaults.zp,
            ..self
        }
    }
}
