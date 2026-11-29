//! The output of `foffice`: the format, the data on stdout, and the hints, warnings and errors
//! on stderr.

use std::borrow::Cow;
use std::fmt::Display;
use std::io::Write;
use std::ops::RangeInclusive;
use std::path::Path;

use clap::ValueEnum;
use serde_json::json;

use crate::failure::Failure;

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
    stdout: &'w mut dyn Write,
    stderr: &'w mut dyn Write,
}

impl<'w> Out<'w> {
    /// The outputs `stdout` and `stderr` in `format`.
    pub(crate) fn new(
        format: Format,
        stdout: &'w mut dyn Write,
        stderr: &'w mut dyn Write,
    ) -> Self {
        Self {
            format,
            stdout,
            stderr,
        }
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

    /// Writes the next command, a hint for a person or an agent, to stderr in human and agent
    /// output.
    pub(crate) fn next(&mut self, command: impl Display) {
        if matches!(self.format, Format::Human | Format::Agent) {
            let _ = writeln!(self.stderr, "next: {command}");
        }
    }

    /// Writes a warning of `kind` that came `count` times to stderr, except in quiet output.
    pub(crate) fn warning(&mut self, kind: &str, text: impl Display, count: u32) {
        match self.format {
            Format::Quiet => {}
            Format::Json => {
                let line = json!({"warning": kind, "message": text.to_string(), "count": count});
                let _ = writeln!(self.stderr, "{line}");
            }
            Format::Human | Format::Agent => {
                let times = if count > 1 {
                    format!(" ({count} times)")
                } else {
                    String::new()
                };
                let _ = writeln!(self.stderr, "warning[{kind}]: {text}{times}");
            }
        }
    }

    /// Writes each warning of `warnings`, each distinct warning once with its count.
    pub(crate) fn warnings(&mut self, warnings: &f_office::Warnings) {
        for (warning, count) in warnings.iter() {
            self.warning(warning.kind(), warning, count);
        }
    }

    /// Writes the error `failure` to stderr, in every format.
    pub(crate) fn error(&mut self, failure: &Failure) {
        let kind = failure.kind.name();
        if self.format == Format::Json {
            let line =
                json!({"error": kind, "code": failure.kind.code(), "message": failure.message});
            let _ = writeln!(self.stderr, "{line}");
        } else {
            let _ = writeln!(self.stderr, "error[{kind}]: {failure}");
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

/// The pages of `indices`, which count from 0, as the output writes them, from 1: `3` or
/// `2-4`, and empty for none.
pub(crate) fn pages_text(indices: Option<&RangeInclusive<usize>>) -> String {
    match indices {
        None => String::new(),
        Some(span) if span.start() == span.end() => format!("{}", span.start().saturating_add(1)),
        Some(span) => format!(
            "{}-{}",
            span.start().saturating_add(1),
            span.end().saturating_add(1)
        ),
    }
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
