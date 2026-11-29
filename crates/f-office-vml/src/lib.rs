//! Legacy VML shapes (ECMA-376 Part 4).
//!
//! Older files, and Word text boxes saved for older Word versions, still use VML. This crate
//! reads the values that the format crates share: the CSS of a shape's `style`, VML lengths,
//! fractions and colors. A format crate reads VML shapes into DrawingML shapes, which
//! `f-office-drawingml` draws, and lays out the text inside them.

#![deny(clippy::float_arithmetic)]

pub mod css;
pub mod path;
pub mod shape_type;
