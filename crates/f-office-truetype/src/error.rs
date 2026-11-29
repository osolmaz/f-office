//! Errors of reading a font and running its programs.

use std::fmt;

/// Why a font could not be read or a program could not run to its end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A table that the interpreter needs is missing or too short.
    Table(&'static str),
    /// A glyph's data is too short or inconsistent.
    Glyph(u16),
    /// The stack held too few values, or more than the font's limit.
    Stack,
    /// A program read a point, contour, zone, storage location, CVT entry or function that
    /// does not exist.
    Range,
    /// A program used an opcode that is not defined, or a definition where it is not allowed.
    Opcode(u8),
    /// A program ended inside a push, an `IF` or a function definition, or jumped outside its
    /// code.
    Flow,
    /// A program divided by zero or set a vector of length zero.
    Arithmetic,
    /// A program ran more instructions or nested more calls than the limits allow, or a
    /// composite glyph reached more components, points or levels than they allow.
    Limit,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Table(tag) => write!(f, "the font's {tag} table is missing or too short"),
            Self::Glyph(id) => write!(f, "glyph {id} cannot be read"),
            Self::Stack => f.write_str("a program underflowed or overflowed the stack"),
            Self::Range => f.write_str("a program read past a point, zone or table"),
            Self::Opcode(op) => write!(f, "a program used opcode {op:#04x} where it is not valid"),
            Self::Flow => f.write_str("a program ended or jumped outside its code"),
            Self::Arithmetic => f.write_str("a program divided by zero or made a null vector"),
            Self::Limit => f.write_str("a program or a composite glyph ran past a limit"),
        }
    }
}

impl std::error::Error for Error {}
