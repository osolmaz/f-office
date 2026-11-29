//! The errors of `foffice`: one kind for each exit code, and a failure that holds the kind and
//! a text that names the fix.

use std::fmt;

use crate::configuration::{self, Layered};

/// The kind of an error of `foffice`, with its exit code and its name. `foffice --help` lists
/// each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ErrorKind {
    /// An unknown option or a wrong value of an option, such as a page range, an address or a
    /// key of the configuration.
    Usage,
    /// The input file cannot be read.
    InputUnreadable,
    /// The file is not a DOCX package, or its content cannot be laid out.
    NotDocx,
    /// No font file was found in the font folders.
    NoFonts,
    /// A folder of `--fonts` cannot be read.
    FontFolder,
    /// An output file exists, and `--force` is not given.
    OutputExists,
    /// An output file or folder cannot be written.
    OutputUnwritable,
    /// `--pages` names a page past the last page.
    PageOutOfRange,
    /// `--at` names a block that the body does not have.
    AddressNotFound,
    /// The PDF file or a page image cannot be made.
    Render,
    /// The target's profile or font environment does not read, a fault of `foffice` itself.
    Target,
    /// The edit list is not JSON, or an entry of it is not an edit.
    EditList,
    /// An edit does not fit the file, or the edited file does not open in F-Office.
    EditNotMade,
}

impl ErrorKind {
    /// Every kind, in the order of their codes.
    pub const ALL: [Self; 13] = [
        Self::Usage,
        Self::InputUnreadable,
        Self::NotDocx,
        Self::NoFonts,
        Self::FontFolder,
        Self::OutputExists,
        Self::OutputUnwritable,
        Self::PageOutOfRange,
        Self::AddressNotFound,
        Self::Render,
        Self::Target,
        Self::EditList,
        Self::EditNotMade,
    ];

    /// The exit code, from 2: 1 is the answer of `foffice diff` that a page differs
    /// ([`crate::PAGES_DIFFER`]), as diff(1) gives it.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Usage => 2,
            Self::InputUnreadable => 3,
            Self::NotDocx => 4,
            Self::NoFonts => 5,
            Self::FontFolder => 6,
            Self::OutputExists => 7,
            Self::OutputUnwritable => 8,
            Self::PageOutOfRange => 9,
            Self::AddressNotFound => 10,
            Self::Render => 11,
            Self::Target => 12,
            Self::EditList => 13,
            Self::EditNotMade => 14,
        }
    }

    /// The name that an error line shows, which stays the same across versions.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Usage => "usage",
            Self::InputUnreadable => "input-unreadable",
            Self::NotDocx => "not-docx",
            Self::NoFonts => "no-fonts",
            Self::FontFolder => "font-folder",
            Self::OutputExists => "output-exists",
            Self::OutputUnwritable => "output-unwritable",
            Self::PageOutOfRange => "page-out-of-range",
            Self::AddressNotFound => "address-not-found",
            Self::Render => "render",
            Self::Target => "target",
            Self::EditList => "edit-list",
            Self::EditNotMade => "edit-not-made",
        }
    }
}

/// An error of a command: its kind and a text that says what went wrong and names the fix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Failure {
    /// The kind, which gives the exit code.
    pub(crate) kind: ErrorKind,
    /// What went wrong and the fix.
    pub(crate) message: String,
}

impl Failure {
    /// A failure of `kind` with the text `message`.
    pub(crate) fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    /// The failure of a document that does not open with the configuration `layered`: the kind
    /// of `error` and its chain.
    pub(crate) fn of_document(
        file: &std::path::Path,
        error: &f_office::Error,
        layered: &Layered,
    ) -> Self {
        let chain = f_office::error_chain(error);
        let (kind, fix) = match error {
            f_office::Error::Pdf(_) => (ErrorKind::Render, "report the file to F-Office"),
            f_office::Error::Configuration(error) => {
                match configuration::failure_kind(error, layered) {
                    Some(kind) => (
                        kind,
                        "change that value of --config or --set; foffice config prints the configuration",
                    ),
                    None => (ErrorKind::Target, "report this fault of foffice"),
                }
            }
            _ => (
                ErrorKind::NotDocx,
                "check that it is a DOCX file that Word saved; foffice reads DOCX only",
            ),
        };
        Self::new(kind, format!("{}: {chain}: {fix}", file.display()))
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
