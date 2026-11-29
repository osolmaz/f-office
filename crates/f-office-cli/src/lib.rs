//! The `foffice` command (**foffice**): it converts a DOCX file to a PDF file
//! or to page images with Word's pages, prints the paragraphs and tables of its body with their
//! addresses, styles, pages and text, makes the edits of an edit list, shows where the pages of
//! two files differ, and prints its skill for agents.
//!
//! The crate holds no layout: each command calls the public interface of `f-office`, draws
//! pages with `f-office-raster` and loads fonts with `f-office-fonts`. Data goes to the output
//! that [`run`] takes as `stdout`; hints, warnings and errors go to `stderr`.

use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;

use clap::Parser as _;

mod args;
mod config;
mod configuration;
mod convert;
mod diff;
mod document;
mod edit;
mod failure;
mod files;
mod fonts;
mod output;
mod pages;
mod read;
mod skill;

pub use diff::PAGES_DIFFER;
pub use failure::ErrorKind;
pub use output::Format;

/// What `foffice` reads of the environment of its process: whether an agent runs it, and the
/// font folders of the system.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Environment {
    /// Whether an environment variable of [`AGENT_VARIABLES`] is set and not empty. The output
    /// format is then [`Format::Agent`] unless `--format` chooses another.
    pub agent: bool,
    /// The font folders of the system, in the order in which their fonts are added after those
    /// of `--fonts`. A folder that does not exist is passed over.
    pub system_fonts: Vec<PathBuf>,
}

/// The environment variables that show that an agent runs the command.
pub const AGENT_VARIABLES: [&str; 5] = [
    "CLAUDECODE",
    "CLAUDE_CODE",
    "CODEX_SANDBOX",
    "GEMINI_CLI",
    "AI_AGENT",
];

impl Environment {
    /// The environment of this process.
    #[must_use]
    pub fn of_process() -> Self {
        Self::of_variables(&|name| std::env::var_os(name))
    }

    /// The environment that the variables of `var` give, which returns a variable's value or
    /// `None` when it is not set: a variable with an empty value counts as not set.
    fn of_variables(var: &dyn Fn(&str) -> Option<OsString>) -> Self {
        let var = |name: &str| var(name).filter(|value| !value.is_empty());
        Self {
            agent: AGENT_VARIABLES.iter().any(|name| var(name).is_some()),
            system_fonts: fonts::system_folders(&var),
        }
    }

    /// An environment of no agent and no system fonts, as a test starts from.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }
}

/// Runs `foffice` with the arguments `args`, whose first item is the command's name, and
/// returns its exit code: 0 when it succeeded, [`PAGES_DIFFER`] when `foffice diff` found a
/// page that differs, and else the code of its error's kind ([`ErrorKind::code`]), which
/// `foffice --help` lists. A usage error of the arguments, such as an unknown option, has the
/// code of [`ErrorKind::Usage`].
pub fn run(
    args: impl IntoIterator<Item = impl Into<OsString> + Clone>,
    environment: &Environment,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> u8 {
    let args: Vec<OsString> = args.into_iter().map(Into::into).collect();
    let cli = match args::Cli::try_parse_from(&args) {
        Ok(cli) => cli,
        Err(error) => {
            return args::report_parse_error(&error, args::wants_json(&args), stdout, stderr);
        }
    };
    let format = cli.format(environment);
    let mut out = output::Out::new(format, stdout, stderr);
    let done = |result: Result<(), failure::Failure>| result.map(|()| 0);
    let result = match &cli.command {
        args::Command::Convert(convert) => done(convert::run(&cli, convert, environment, &mut out)),
        args::Command::Read(read) => done(read::run(&cli, read, environment, &mut out)),
        args::Command::Edit(edit) => done(edit::run(&cli, edit, environment, &mut out)),
        args::Command::Diff(diff) => diff::run(&cli, diff, environment, &mut out)
            .map(|differs| if differs { PAGES_DIFFER } else { 0 }),
        args::Command::Config => done(config::run(&cli, &mut out)),
        args::Command::Skill(skill) => done(skill::run(skill, &mut out)),
    };
    match result {
        Ok(code) => code,
        Err(failure) => {
            out.error(&failure);
            failure.kind.code()
        }
    }
}

#[cfg(test)]
mod tests;
