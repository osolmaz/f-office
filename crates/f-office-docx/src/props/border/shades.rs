//! The light, middle and dark shades of the bands of a 3-D border style. Every color but black,
//! the automatic color and white is read on the step scale, its hue, lightness and saturation in
//! whole steps of `THREE_D_LIGHTNESS_STEPS`, and each shade is a color of that scale with the
//! line's hue and saturation turned back into channels, each step of the way rounded as the
//! target rounds it.

use f_office_paint::Rgb;

use super::Color;
use crate::params;

/// A color on the step scale: its hue, lightness and saturation, each in whole steps of
/// `THREE_D_LIGHTNESS_STEPS`. A gray has no saturation, and its hue is not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Hls {
    /// The hue, from red at 0 through yellow, green, cyan, blue and magenta, each
    /// `THREE_D_HUE_SIXTH` after the one before.
    pub(super) hue: i64,
    /// The lightness, from black at 0 to white at `THREE_D_LIGHTNESS_STEPS`.
    pub(super) lightness: i64,
    /// The saturation, from a gray at 0 to a full color at `THREE_D_LIGHTNESS_STEPS`.
    pub(super) saturation: i64,
}

/// The light, middle and dark shades of the bands of a 3-D border style of the color `color`.
/// Black and the automatic color, and white, take shades of their own. Any other color's light
/// band is the color made lighter by `THREE_D_LIGHTER_STEP` once for each lightness of
/// `THREE_D_LIGHTER_BELOW` that it lies below, and its dark band is the second of
/// `THREE_D_DARKER` below the light band. Its middle band is the mean of two colors around the
/// lightness the first of `THREE_D_DARKER` below the light band, each channel's half rounded
/// up: the colors `THREE_D_MIDDLE_SPREAD` darker and lighter than it, or for a gray
/// `THREE_D_GRAY_MIDDLE_SPREAD`. Every band keeps the color's hue and saturation.
pub(super) fn relief_shades(color: Color) -> [Rgb; 3] {
    let rgb = |[r, g, b]: [u8; 3]| Rgb { r, g, b };
    let channels = match color {
        Color::Auto => return params::THREE_D_BLACK_BANDS.map(rgb),
        Color::Rgb(channels) => channels,
    };
    if channels == [0; 3] {
        return params::THREE_D_BLACK_BANDS.map(rgb);
    }
    if channels == super::super::color::WHITE {
        return params::THREE_D_WHITE_BANDS.map(rgb);
    }
    let line = Hls::of(channels);
    let light = line.lightness
        + params::THREE_D_LIGHTER_STEP
            * params::THREE_D_LIGHTER_BELOW
                .iter()
                .fold(0, |count, &below| count + i64::from(line.lightness < below));
    let [middle, dark] = params::THREE_D_DARKER.map(|darker| light - darker);
    let at = |lightness: i64| line.with_lightness(lightness).channels();
    let [darker, lighter] = if line.saturation == 0 {
        params::THREE_D_GRAY_MIDDLE_SPREAD
    } else {
        params::THREE_D_MIDDLE_SPREAD
    };
    let (low, high) = (at(middle - darker), at(middle + lighter));
    let mean = [0, 1, 2].map(|index| {
        let sum = |pair: [u8; 3]| u16::from(pair.get(index).copied().unwrap_or(0));
        u8::try_from((sum(low) + sum(high)).div_ceil(2)).unwrap_or(u8::MAX)
    });
    [rgb(at(light)), rgb(mean), rgb(at(dark))]
}

/// The red, green and blue channels of the light and the dark shade of a line of the style
/// `inset` or `outset` in the color `color`: the color itself and the color with each channel
/// divided by `DEPTH_DARK_PARTS`, rounded down, or for the automatic color the two grays of
/// `DEPTH_AUTO_SHADES`.
pub(super) fn depth_shades(color: Color) -> [[u8; 3]; 2] {
    match color {
        Color::Auto => params::DEPTH_AUTO_SHADES,
        Color::Rgb(channels) => [
            channels,
            channels.map(|channel| channel / params::DEPTH_DARK_PARTS),
        ],
    }
}

/// `numerator / denominator` to the nearest whole number, a half rounded up, for a numerator of
/// at least zero and a denominator above zero.
fn nearest(numerator: i64, denominator: i64) -> i64 {
    (2 * numerator + denominator) / (2 * denominator)
}

impl Hls {
    /// The color `channels` on the step scale. The lightness is the mean of the largest and the
    /// smallest channel, to the nearest step. The saturation is their difference over their sum,
    /// or over the room above their sum where the lightness lies above half, to the nearest step.
    /// The hue lies `THREE_D_HUE_SIXTH` steps around the largest channel's own hue for the whole
    /// difference: each channel's distance below the largest, in steps of a sixth to the nearest
    /// step, the one that follows less the one that leads.
    pub(super) fn of(channels: [u8; 3]) -> Self {
        let steps = params::THREE_D_LIGHTNESS_STEPS;
        let whole = i64::from(u8::MAX);
        let [r, g, b] = channels.map(i64::from);
        let high = r.max(g).max(b);
        let low = r.min(g).min(b);
        let lightness = nearest((high + low) * steps, 2 * whole);
        let delta = high - low;
        if delta == 0 {
            return Self {
                hue: 0,
                lightness,
                saturation: 0,
            };
        }
        let room = if lightness <= steps / 2 {
            high + low
        } else {
            2 * whole - high - low
        };
        let sixth = params::THREE_D_HUE_SIXTH;
        let below = |channel: i64| nearest((high - channel) * sixth, delta);
        let hue = if r == high {
            below(b) - below(g)
        } else if g == high {
            2 * sixth + below(r) - below(b)
        } else {
            steps - 2 * sixth + below(g) - below(r)
        };
        Self {
            hue: hue.rem_euclid(steps),
            lightness,
            saturation: nearest(delta * steps, room),
        }
    }

    /// The color with the lightness `lightness`, kept within the scale, and its own hue and
    /// saturation.
    fn with_lightness(self, lightness: i64) -> Self {
        Self {
            lightness: lightness.clamp(0, params::THREE_D_LIGHTNESS_STEPS),
            ..self
        }
    }

    /// The channels of the color. A gray's channel is its lightness in whole channel values,
    /// rounded down. Any other color's largest channel lies above its lightness by its
    /// saturation times the room to black or to white, the nearer one, to the nearest step, and
    /// its smallest as far below; each channel lies between them by its hue, to the nearest
    /// step, and turns into whole channel values to the nearest one.
    pub(super) fn channels(self) -> [u8; 3] {
        let steps = params::THREE_D_LIGHTNESS_STEPS;
        let whole = i64::from(u8::MAX);
        let Self {
            hue,
            lightness,
            saturation,
        } = self;
        let value = |steps_value: i64| u8::try_from(steps_value.clamp(0, whole)).unwrap_or(0);
        if saturation == 0 {
            return [value(lightness * whole / steps); 3];
        }
        let high = if lightness <= steps / 2 {
            nearest(lightness * (steps + saturation), steps)
        } else {
            lightness + saturation - nearest(lightness * saturation, steps)
        };
        let low = 2 * lightness - high;
        let sixth = params::THREE_D_HUE_SIXTH;
        let channel = |turn: i64| {
            let at = turn.rem_euclid(steps);
            let rising = |run: i64| nearest(low * sixth + (high - low) * run, sixth);
            let level = if at < sixth {
                rising(at)
            } else if at < steps / 2 {
                high
            } else if at < steps - 2 * sixth {
                rising(steps - 2 * sixth - at)
            } else {
                low
            };
            value(nearest(level * whole, steps))
        };
        [
            channel(hue + 2 * sixth),
            channel(hue),
            channel(hue - 2 * sixth),
        ]
    }
}

#[cfg(test)]
mod tests;
