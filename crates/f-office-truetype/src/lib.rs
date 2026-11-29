//! A TrueType instruction interpreter that gives the advance of a glyph at a size, as bi-level
//! rendering gives it: the linear advance when the font says that the glyph's advance scales
//! linearly at that size, else the advance that the glyph's instructions hint.
//!
//! It follows the public specifications only: the OpenType specification (the `head`, `glyf`,
//! `loca`, `hmtx`, `maxp`, `LTSH`, `cvt `, `fpgm` and `prep` tables and the TrueType
//! instruction set) and Apple's TrueType Reference Manual. Microsoft's page on TrueType hinting
//! and ClearType says that compatible-width ClearType gives the advance widths of bi-level
//! rendering, so a bi-level hinter gives those widths too.
//!
//! ```no_run
//! # fn run(data: std::sync::Arc<[u8]>) -> Result<(), f_office_truetype::Error> {
//! use f_office_truetype::Hinter;
//!
//! let mut hinter = Hinter::new(data, 0, 1000)?;
//! let pixels = hinter.advance(36)?;
//! # let _ = pixels;
//! # Ok(())
//! # }
//! ```

mod error;
mod font;
mod glyph;
mod hinter;
mod math;
mod round;
mod state;
mod vm;
mod zone;

pub use error::Error;
pub use font::Font;
pub use hinter::{Hinter, plain_device_width};
