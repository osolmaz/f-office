//! The round state: the period, phase and threshold of the rounding function that `RTG`,
//! `RTHG`, `RTDG`, `RDTG`, `RUTG`, `ROFF`, `SROUND` and `S45ROUND` set (OpenType
//! specification, "Managing the round state").

use crate::math::{ONE, mul14};

/// A rounding function, in 26.6 units of the grid that it rounds to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Round {
    /// No rounding (`ROFF`).
    Off,
    /// Rounding with a period, a phase and a threshold.
    Grid {
        period: i32,
        phase: i32,
        threshold: i32,
    },
}

impl Round {
    /// Round to the grid (`RTG`).
    pub(crate) const GRID: Self = Self::Grid {
        period: ONE,
        phase: 0,
        threshold: ONE / 2,
    };
    /// Round to the half grid (`RTHG`).
    pub(crate) const HALF_GRID: Self = Self::Grid {
        period: ONE,
        phase: ONE / 2,
        threshold: ONE / 2,
    };
    /// Round to the double grid (`RTDG`).
    pub(crate) const DOUBLE_GRID: Self = Self::Grid {
        period: ONE / 2,
        phase: 0,
        threshold: ONE / 4,
    };
    /// Round down to the grid (`RDTG`).
    pub(crate) const DOWN: Self = Self::Grid {
        period: ONE,
        phase: 0,
        threshold: 0,
    };
    /// Round up to the grid (`RUTG`).
    pub(crate) const UP: Self = Self::Grid {
        period: ONE,
        phase: 0,
        threshold: ONE - 1,
    };

    /// The state that `SROUND` (`diagonal` false) or `S45ROUND` (true) sets from `n`.
    pub(crate) fn super_round(n: i32, diagonal: bool) -> Self {
        let grid = if diagonal { mul14(ONE, 0x2D41) } else { ONE };
        let period = match (n >> 6) & 3 {
            0 => grid / 2,
            2 => grid * 2,
            _ => grid,
        };
        let phase = match (n >> 4) & 3 {
            1 => period / 4,
            2 => period / 2,
            3 => period * 3 / 4,
            _ => 0,
        };
        let threshold = match n & 15 {
            0 => period - 1,
            k => (k - 4) * period / 8,
        };
        Self::Grid {
            period,
            phase,
            threshold,
        }
    }

    /// Rounds the distance `d`, keeping its sign: a positive distance never rounds to a
    /// negative one, nor a negative distance to a positive one.
    pub(crate) fn apply(self, d: i32) -> i32 {
        let Self::Grid {
            period,
            phase,
            threshold,
        } = self
        else {
            return d;
        };
        let one = |v: i32| {
            let shifted = i64::from(v) - i64::from(phase) + i64::from(threshold);
            let period = i64::from(period);
            let r = shifted.div_euclid(period) * period + i64::from(phase);
            crate::math::saturate(if r < 0 { i64::from(phase) } else { r })
        };
        if d >= 0 { one(d) } else { -one(-d) }
    }
}
