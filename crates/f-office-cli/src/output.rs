//! The output of `foffice`: the format, the data on stdout, and the hints, warnings and errors
//! on stderr.

use std::borrow::Cow;
use std::fmt::Display;
use std::io::Write;
use std::path::Path;

use clap::ValueEnum;
use serde::Serialize;
use serde_json::json;

use crate::color::Palette;
use crate::failure::{ErrorKind, Failure};

/// How `foffice` writes its output (**Agent mode** for [`Format::Agent`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
#[non_exhaustive]
pub enum Format {
    /// Readable lines, for a person.
    Human,
    /// Tab-separated values with a header line, nothing cut, for an agent.
    Agent,
    /// One JSON value on stdout, and JSON lines of warnings and errors on stderr.
    Json,
    /// Only the names, one on each line: no hints and no warnings.
    Quiet,
}

/// The two outputs of a command in one format.
pub(crate) struct Out<'w> {
    /// The format.
    pub(crate) format: Format,
    stdout_palette: Palette,
    stderr_palette: Palette,
    stdout: &'w mut dyn Write,
    stderr: &'w mut dyn Write,
}

impl<'w> Out<'w> {
    /// The outputs `stdout` and `stderr` in `format`, with ANSI color disabled by default.
    pub(crate) fn new(
        format: Format,
        stdout: &'w mut dyn Write,
        stderr: &'w mut dyn Write,
    ) -> Self {
        Self {
            format,
            stdout_palette: Palette::plain(),
            stderr_palette: Palette::plain(),
            stdout,
            stderr,
        }
    }

    /// Enables or disables ANSI color for stdout and stderr (only effective in [`Format::Human`]).
    pub(crate) const fn with_color(mut self, stdout: bool, stderr: bool) -> Self {
        let human = matches!(self.format, Format::Human);
        self.stdout_palette = Palette::new(human && stdout);
        self.stderr_palette = Palette::new(human && stderr);
        self
    }

    /// The semantic ANSI palette for stdout (plain in non-human formats).
    pub(crate) const fn palette(&self) -> Palette {
        self.stdout_palette
    }

    /// Writes a line of data to stdout. A write that fails, as to a closed pipe, ends nothing:
    /// the exit code still says how the command went.
    pub(crate) fn data(&mut self, line: impl Display) {
        let _ = writeln!(self.stdout, "{line}");
    }

    /// Writes a JSON value of data to stdout.
    pub(crate) fn json(&mut self, value: &serde_json::Value) {
        self.data(value);
    }

    /// Writes the command reply `reply` as one JSON value to stdout, with its keys in the order of
    /// their names. A reply that does not serialize, which no command reply does, gives an error
    /// line on stderr in place of the value.
    pub(crate) fn reply(&mut self, reply: &impl Serialize) {
        match serde_json::to_value(reply) {
            Ok(value) => self.data(value),
            Err(error) => {
                let _ = writeln!(
                    self.stderr,
                    "error: the reply cannot be written as JSON: {error}: report this fault of foffice"
                );
            }
        }
    }

    /// Writes the next command, a hint for a person or an agent, to stderr in human and agent
    /// output.
    pub(crate) fn next(&mut self, command: impl Display) {
        if matches!(self.format, Format::Human | Format::Agent) {
            let p = self.stderr_palette;
            let _ = writeln!(self.stderr, "{} {command}", p.dim("next:"));
        }
    }

    /// Writes the error `failure` to stderr, in every format.
    pub(crate) fn error(&mut self, failure: &Failure) {
        let kind = failure.kind.name();
        if self.format == Format::Json {
            let line =
                json!({"error": kind, "code": failure.kind.code(), "message": failure.to_string()});
            let _ = writeln!(self.stderr, "{line}");
        } else {
            let p = self.stderr_palette;
            let _ = writeln!(
                self.stderr,
                "{}: {failure}",
                p.error(format_args!("error[{kind}]"))
            );
        }
    }
}

/// Where the warnings of a command go as it makes them: stderr for the command line, the result
/// of the call for the MCP server.
pub(crate) trait Notes {
    /// Takes a warning of `kind` that came `count` times.
    fn warning(&mut self, kind: &str, text: &dyn Display, count: u32);

    /// Takes a warning of `kind` about the input file `file` of a call that reads several, such
    /// as `convert` of a folder, which came `count` times in that file. A front end without a
    /// place for the file writes it before the text.
    fn file_warning(&mut self, file: &Path, kind: &str, text: &dyn Display, count: u32) {
        self.warning(kind, &format_args!("{}: {text}", file.display()), count);
    }

    /// Takes each warning of `warnings`, each distinct warning once with its count.
    fn warnings(&mut self, warnings: &f_office::Warnings) {
        note_each(self, warnings.iter(), f_office::Warning::kind);
    }

    /// Takes each warning of the drawing `warnings`, each distinct warning once with its count.
    fn drawing_warnings(&mut self, warnings: &f_office_raster::Warnings) {
        note_each(self, warnings.iter(), f_office_raster::Warning::kind);
    }

    /// Takes the progress of a call that draws pages: `done` of `total` pages. The command line
    /// shows none.
    fn progress(&mut self, _done: usize, _total: usize) {}

    /// Whether the front end cancelled the call. The command line never does.
    fn cancelled(&self) -> bool {
        false
    }
}

/// Gives `notes` each warning of `warnings`, a distinct warning with its count, with the kind that
/// `kind` names.
fn note_each<'w, N, W>(
    notes: &mut N,
    warnings: impl Iterator<Item = (&'w W, u32)>,
    kind: fn(&W) -> &'static str,
) where
    N: Notes + ?Sized,
    W: Display + 'w,
{
    for (warning, count) in warnings {
        notes.warning(kind(warning), warning, count);
    }
}

/// Ends a call that its front end cancelled, before its next page or its next file.
///
/// # Errors
///
/// A failure that says that the call was cancelled. The MCP server sends nothing for a cancelled
/// call, so no client reads it.
pub(crate) fn stop_if_cancelled(notes: &dyn Notes) -> Result<(), Failure> {
    if notes.cancelled() {
        return Err(Failure::new(
            ErrorKind::Usage,
            "the client cancelled the call",
        ));
    }
    Ok(())
}

impl Notes for Out<'_> {
    /// Writes the warning to stderr, except in quiet output.
    fn warning(&mut self, kind: &str, text: &dyn Display, count: u32) {
        match self.format {
            Format::Quiet => {}
            Format::Json => {
                let line = json!({"warning": kind, "message": text.to_string(), "count": count});
                let _ = writeln!(self.stderr, "{line}");
            }
            Format::Human | Format::Agent => {
                let p = self.stderr_palette;
                let times = if count > 1 {
                    format!(" ({count} times)")
                } else {
                    String::new()
                };
                let _ = writeln!(
                    self.stderr,
                    "{}: {text}{}",
                    p.warning(format_args!("warning[{kind}]")),
                    p.dim(times)
                );
            }
        }
    }

    /// Writes the warning with its file to stderr, except in quiet output: in JSON output, as a
    /// field of its own.
    fn file_warning(&mut self, file: &Path, kind: &str, text: &dyn Display, count: u32) {
        if self.format == Format::Json {
            let line = json!({
                "warning": kind,
                "file": file.to_string_lossy(),
                "message": text.to_string(),
                "count": count,
            });
            let _ = writeln!(self.stderr, "{line}");
        } else {
            self.warning(kind, &format_args!("{}: {text}", file.display()), count);
        }
    }
}

/// `text` with each backslash, tab, line break and carriage return written as `\\`, `\t`,
/// `\n` and `\r`, so that it takes one field of one line.
pub(crate) fn escaped(text: &str) -> Cow<'_, str> {
    if !text.contains(['\\', '\t', '\n', '\r']) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    Cow::Owned(out)
}

/// `path` as a word of a shell command: as it is when it holds only letters, digits and
/// `_ . / + , : @ % -`, and else in single quotes, with each single quote of it closed, escaped
/// and opened again.
pub(crate) fn shell_word(path: &Path) -> String {
    let text = path.to_string_lossy();
    let plain = !text.is_empty()
        && text
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || "_./+,:@%-".contains(ch));
    if plain {
        text.into_owned()
    } else {
        format!("'{}'", text.replace('\'', r"'\''"))
    }
}
