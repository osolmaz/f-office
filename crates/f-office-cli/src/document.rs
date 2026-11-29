//! The step that each command starts with: read the file, load the fonts, and open and lay out
//! the document for the target.

use std::path::Path;

use f_office::{Document, FontDatabase, Options, Warned};

use crate::Environment;
use crate::args::Cli;
use crate::configuration::{self, Layered};
use crate::failure::{ErrorKind, Failure};
use crate::fonts;
use crate::output::Out;

/// A document laid out for the target of the command, with the fonts that drew it.
pub(crate) struct Opened {
    /// The document.
    pub(crate) document: Document,
    /// The fonts, which the outputs draw with too.
    pub(crate) fonts: FontDatabase,
    /// The configuration that laid it out.
    pub(crate) layered: Layered,
}

/// Reads `file`, loads the fonts of the command and lays the document out for its target,
/// with the warnings of the fonts and of the layout on `out`.
///
/// # Errors
///
/// When the file cannot be read, the fonts do not load, or the document does not open.
pub(crate) fn open(
    file: &Path,
    cli: &Cli,
    environment: &Environment,
    out: &mut Out<'_>,
) -> Result<Opened, Failure> {
    let layered = configuration::read(cli)?;
    check_readable(file)?;
    let fonts = load_fonts(cli, environment, out)?;
    let opened = lay_out_file(file, &fonts, &layered)
        .map_err(|error| Failure::of_document(file, &error, &layered))?;
    out.warnings(&opened.warnings);
    Ok(Opened {
        document: opened.value,
        fonts,
        layered,
    })
}

/// Checks that `file` exists and can be opened as a readable file, reporting the same
/// [`ErrorKind::InputUnreadable`] error as [`read`] without loading its bytes into memory.
pub(crate) fn check_readable(file: &Path) -> Result<(), Failure> {
    let unreadable = |error: &std::io::Error| {
        Failure::new(
            ErrorKind::InputUnreadable,
            format!("{} cannot be read: {error}: check the path", file.display()),
        )
    };
    let handle = std::fs::File::open(file).map_err(|error| unreadable(&error))?;
    let meta = handle.metadata().map_err(|error| unreadable(&error))?;
    if meta.is_dir() {
        return Err(Failure::new(
            ErrorKind::InputUnreadable,
            format!(
                "{} cannot be read: is a directory: check the path",
                file.display()
            ),
        ));
    }
    Ok(())
}

/// The bytes of `file`.
///
/// # Errors
///
/// When the file cannot be read.
pub(crate) fn read(file: &Path) -> Result<Vec<u8>, Failure> {
    std::fs::read(file).map_err(|error| {
        Failure::new(
            ErrorKind::InputUnreadable,
            format!("{} cannot be read: {error}: check the path", file.display()),
        )
    })
}

/// The fonts of the command: those of `--fonts`, then those of the system unless
/// `--no-system-fonts`, with the warnings of the font files on `out`.
///
/// # Errors
///
/// When a font folder cannot be read or no font file is found.
pub(crate) fn load_fonts(
    cli: &Cli,
    environment: &Environment,
    out: &mut Out<'_>,
) -> Result<FontDatabase, Failure> {
    let system: &[_] = if cli.no_system_fonts {
        &[]
    } else {
        &environment.system_fonts
    };
    fonts::load(&cli.fonts, system, out)
}

/// The DOCX file `bytes` laid out with `fonts` and the configuration `layered`, with the
/// warnings of the layout.
///
/// # Errors
///
/// When the document does not open.
pub(crate) fn lay_out(
    bytes: &[u8],
    fonts: &FontDatabase,
    layered: &Layered,
) -> Result<Warned<Document>, f_office::Error> {
    let mut options = Options::default();
    options.configuration = layered.configuration.clone();
    Document::open(bytes, fonts, &options)
}

/// Opens `file` lazily from disk and lays it out with `fonts` and the configuration `layered`,
/// avoiding loading the entire DOCX archive into memory.
///
/// # Errors
///
/// When the document does not open.
pub(crate) fn lay_out_file(
    file: &Path,
    fonts: &FontDatabase,
    layered: &Layered,
) -> Result<Warned<Document>, f_office::Error> {
    let mut options = Options::default();
    options.configuration = layered.configuration.clone();
    Document::open_file(file, fonts, &options)
}
