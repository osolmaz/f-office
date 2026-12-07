//! The step that each command starts with: read the file, load the fonts, and open and lay out
//! the document for the target.

use std::path::Path;

use f_office::{Document, FontDatabase, MarkupMode, Options, Warned};

use crate::configuration::Layered;
use crate::context::Context;
use crate::failure::{ErrorKind, Failure};
use crate::output::Notes;

/// Reads `file`, loads the fonts of the context and lays the document out for its target, with
/// the warnings of the fonts and of the layout on `notes`.
///
/// # Errors
///
/// When the configuration does not read, the file cannot be read, the fonts do not load, or the
/// document does not open.
pub(crate) fn open(
    file: &Path,
    context: &Context,
    notes: &mut dyn Notes,
) -> Result<Document, Failure> {
    open_with_markup(file, MarkupMode::NoMarkup, context, notes)
}

/// Reads `file`, loads the fonts of the context and lays the document out for its target under
/// `markup_mode`, with the warnings of the fonts and of the layout on `notes`.
///
/// # Errors
///
/// When the configuration does not read, the file cannot be read, the fonts do not load, or the
/// document does not open.
pub(crate) fn open_with_markup(
    file: &Path,
    markup_mode: MarkupMode,
    context: &Context,
    notes: &mut dyn Notes,
) -> Result<Document, Failure> {
    let layered = context.layered()?;
    check_readable(file)?;
    let fonts = context.fonts(notes)?;
    let opened = lay_out_file_with_markup(file, fonts, layered, markup_mode)
        .map_err(|error| Failure::of_document(file, &error, layered))?;
    notes.warnings(&opened.warnings);
    Ok(opened.value)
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

/// Opens `file` lazily from disk and lays it out with `fonts`, `layered`, and `markup_mode`,
/// avoiding loading the entire DOCX archive into memory.
///
/// # Errors
///
/// When the document does not open.
pub(crate) fn lay_out_file_with_markup(
    file: &Path,
    fonts: &FontDatabase,
    layered: &Layered,
    markup_mode: MarkupMode,
) -> Result<Warned<Document>, f_office::Error> {
    let mut options = Options::default();
    options.configuration = layered.configuration.clone();
    options.markup_mode = markup_mode;
    Document::open_file(file, fonts, &options)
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
    lay_out_file_with_markup(file, fonts, layered, MarkupMode::NoMarkup)
}
