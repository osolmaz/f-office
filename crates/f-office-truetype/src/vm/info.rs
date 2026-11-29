//! `GETINFO`: the answers of a bi-level rasterizer.

use super::Vm;
use crate::Error;

/// The rasterizer version that `GETINFO` reports. No written width depends on it: versions 35,
/// 37, 38 and 40 give the same widths on the faces of the targets.
const VERSION: i32 = 35;

/// The version that the device-width mode answers: the last one before the fonts' programs
/// ask for sub-pixel positioning, which Word's widths do not show.
const FINE_VERSION: i32 = 37;

impl Vm {
    /// `GETINFO`: the version for selector bit 0, and no other answer bit, since the glyphs
    /// are neither rotated nor stretched and the rendering is neither grayscale nor ClearType.
    /// The device-width mode answers its own version, ClearType (bit 13 for selector bit 6)
    /// and sub-pixel positioning (bit 17 for selector bit 10), which a program may ask only
    /// from a later version on.
    pub(super) fn get_info(&mut self) -> Result<(), Error> {
        let selector = self.pop()?;
        let mut result = if selector & 1 != 0 { VERSION } else { 0 };
        if self.x_grid == super::XGrid::Fine {
            if selector & 1 != 0 {
                result = FINE_VERSION;
            }
            if selector & (1 << 6) != 0 {
                result |= 1 << 13;
            }
            if selector & (1 << 10) != 0 {
                result |= 1 << 17;
            }
        }
        self.push(result)
    }
}
