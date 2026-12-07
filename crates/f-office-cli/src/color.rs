//! Terminal ANSI color policy and semantic styling for human-mode CLI output.

use std::ffi::OsString;
use std::fmt::{self, Display};

use anstyle::{AnsiColor, Effects, Style};
use clap::ValueEnum;

/// When `foffice` emits ANSI color escape sequences.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub(crate) enum ColorChoice {
    /// Emit color when writing to an interactive terminal and not suppressed by the environment.
    #[default]
    Auto,
    /// Always emit color in human-mode output and help, even when output is piped.
    Always,
    /// Never emit ANSI escape sequences.
    Never,
}

impl ColorChoice {
    /// Resolves whether color is enabled for a stream with TTY state `is_tty` and environment
    /// override `env_override`.
    pub(crate) const fn enabled(self, is_tty: bool, env_override: Option<bool>) -> bool {
        match self {
            Self::Always => true,
            Self::Never => false,
            Self::Auto => match env_override {
                Some(forced) => forced,
                None => is_tty,
            },
        }
    }
}

/// Evaluates `NO_COLOR`, `TERM`, `CLICOLOR_FORCE`, and `CLICOLOR` from `var`.
///
/// Precedence:
/// 1. Non-empty `NO_COLOR` disables color.
/// 2. `TERM=dumb` disables color.
/// 3. Non-empty `CLICOLOR_FORCE` other than `"0"` enables color.
/// 4. `CLICOLOR=0` disables color.
/// 5. Otherwise `None` (defer to terminal detection).
pub(crate) fn env_override(var: &dyn Fn(&str) -> Option<OsString>) -> Option<bool> {
    if var("NO_COLOR").is_some_and(|v| !v.is_empty()) {
        return Some(false);
    }
    if var("TERM").is_some_and(|v| v == "dumb") {
        return Some(false);
    }
    if var("CLICOLOR_FORCE").is_some_and(|v| !v.is_empty() && v != "0") {
        return Some(true);
    }
    if var("CLICOLOR").is_some_and(|v| v == "0") {
        return Some(false);
    }
    None
}

/// Standard 16-color palette for `clap` help and usage messages (readable on dark and light
/// terminals).
pub(crate) const fn clap_styles() -> clap::builder::styling::Styles {
    clap::builder::styling::Styles::styled()
        .header(AnsiColor::Cyan.on_default().effects(Effects::BOLD))
        .usage(AnsiColor::Cyan.on_default().effects(Effects::BOLD))
        .literal(AnsiColor::Green.on_default().effects(Effects::BOLD))
        .placeholder(AnsiColor::Cyan.on_default())
        .valid(AnsiColor::Green.on_default().effects(Effects::BOLD))
        .invalid(AnsiColor::Red.on_default().effects(Effects::BOLD))
        .error(AnsiColor::Red.on_default().effects(Effects::BOLD))
        .context(AnsiColor::Yellow.on_default().effects(Effects::BOLD))
}

/// A value optionally wrapped in an ANSI style when displayed.
pub(crate) struct Styled<T> {
    style: Option<Style>,
    value: T,
}

impl<T: Display> Display for Styled<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.style {
            Some(style) => write!(f, "{style}{}{style:#}", self.value),
            None => self.value.fmt(f),
        }
    }
}

/// Semantic ANSI styles for one output stream; when disabled, every method emits plain text with
/// zero escape sequences.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Palette {
    enabled: bool,
}

impl Palette {
    /// Creates a palette that emits ANSI escapes iff `enabled`.
    pub(crate) const fn new(enabled: bool) -> Self {
        Self { enabled }
    }

    /// Creates a plain palette that never emits ANSI escapes.
    pub(crate) const fn plain() -> Self {
        Self { enabled: false }
    }

    fn paint<T>(self, style: Style, value: T) -> Styled<T> {
        Styled {
            style: self.enabled.then_some(style),
            value,
        }
    }

    /// Bold red for errors and removals.
    pub(crate) fn error<T>(self, value: T) -> Styled<T> {
        self.paint(AnsiColor::Red.on_default().effects(Effects::BOLD), value)
    }

    /// Bold yellow for warnings and modifications.
    pub(crate) fn warning<T>(self, value: T) -> Styled<T> {
        self.paint(AnsiColor::Yellow.on_default().effects(Effects::BOLD), value)
    }

    /// Bold green for successes, written paths, and additions.
    pub(crate) fn success<T>(self, value: T) -> Styled<T> {
        self.paint(AnsiColor::Green.on_default().effects(Effects::BOLD), value)
    }

    /// Bold cyan for addresses, keys, and highlighted identifiers.
    pub(crate) fn accent<T>(self, value: T) -> Styled<T> {
        self.paint(AnsiColor::Cyan.on_default().effects(Effects::BOLD), value)
    }

    /// Bold default foreground for primary headings and emphasis.
    pub(crate) fn bold<T>(self, value: T) -> Styled<T> {
        self.paint(Style::new().effects(Effects::BOLD), value)
    }

    /// Dimmed default foreground for metadata, paths, and hints.
    pub(crate) fn dim<T>(self, value: T) -> Styled<T> {
        self.paint(Style::new().effects(Effects::DIMMED), value)
    }
}
