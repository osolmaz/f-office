//! The named limits of the calls, each with its unit. A call above one fails with the error
//! kind `limit-exceeded` and a fix that names the arguments that ask for less.

use std::num::NonZeroU32;

use crate::failure::{Choice, ErrorKind, Failure, Piece, text};

/// The highest resolution of page images and region images that a call writes to files, in
/// pixels per inch. A US Letter page at this resolution is 5,100 × 6,600 pixels.
pub(crate) const MAX_DPI: u32 = 600;

/// Checks that `dpi` is at most `most` pixels per inch.
///
/// # Errors
///
/// A failure of [`ErrorKind::LimitExceeded`] above it.
pub(crate) fn check_dpi(dpi: NonZeroU32, most: u32) -> Result<(), Failure> {
    if dpi.get() <= most {
        return Ok(());
    }
    Err(Failure::of(
        ErrorKind::LimitExceeded,
        vec![
            text(format!(
                "a resolution of {dpi} pixels per inch is above the limit of {most}: choose a \
                 lower "
            )),
            Piece::Choice(Choice::Dpi),
        ],
    ))
}
