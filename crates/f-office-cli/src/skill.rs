//! `foffice skill` (**Skill**): the SKILL.md file of `foffice` for agents,
//! made at run time from the command tree that parses the arguments, so that it agrees with the
//! binary that prints it: a new command or option is in the skill with no change here.

use std::fmt::Write as _;
use std::path::Path;

use clap::{Arg, ArgAction, Command, CommandFactory as _};
use serde_json::json;

use crate::args::{Cli, SkillArgs};
use crate::failure::Failure;
use crate::files::{self, Written};
use crate::output::{Format, Out, escaped};

/// The skill's name: the first field of its front matter, and its folder in a folder of skills.
const NAME: &str = "foffice";
/// The name of the file of a skill in its folder.
const FILE: &str = "SKILL.md";
/// The sentence after the about text in the skill's description: when an agent uses the skill.
const WHEN: &str =
    "Use it for each task that makes, reads, edits, converts or compares a DOCX file.";
/// The folder of skills that the next command names after the skill is printed.
const SKILLS_FOLDER: &str = ".agents/skills";

/// Runs `foffice skill`: prints the skill, or writes it into the folder of skills `--outdir`.
///
/// # Errors
///
/// When the file exists without `--overwrite`, or the file or its folder cannot be written.
pub(crate) fn run(args: &SkillArgs, out: &mut Out<'_>) -> Result<(), Failure> {
    let text = skill(Cli::command());
    let Some(outdir) = &args.outdir else {
        print(&text, out);
        return Ok(());
    };
    let folder = outdir.join(NAME);
    let file = Written {
        path: folder.join(FILE),
        bytes: text.into_bytes(),
    };
    files::write_all(std::slice::from_ref(&file), &folder, args.overwrite)?;
    report(&file.path, out);
    Ok(())
}

/// Writes the skill `text` to stdout: as it is, or in JSON output as the value of `skill`.
fn print(text: &str, out: &mut Out<'_>) {
    if out.format == Format::Json {
        out.json(&json!({ "skill": text }));
    } else {
        out.data(text.trim_end());
    }
    out.next(format_args!("{NAME} skill --outdir {SKILLS_FOLDER}"));
}

/// Writes the path of the skill's file, written at `path`, to stdout.
fn report(path: &Path, out: &mut Out<'_>) {
    match out.format {
        Format::Json => out.json(&json!({ "files": [{ "path": path }] })),
        Format::Agent => {
            out.data("path");
            out.data(escaped(&path.to_string_lossy()));
        }
        Format::Human | Format::Quiet => out.data(path.display()),
    }
}

/// The skill of the command tree `root`: its front matter and about text, the options of every
/// command, a section for each command, and the notes after the help of `root`.
fn skill(mut root: Command) -> String {
    root.build();
    let mut text = front(&root);
    text.push_str("\n## Options of every command\n\n");
    for arg in root.get_arguments().filter(|arg| shown(arg)) {
        text.push_str(&arg_line(arg));
    }
    for command in commands(&root) {
        text.push_str(&section(command));
    }
    if let Some(notes) = root.get_after_help() {
        let _ = write!(text, "\n## Notes of every command\n\n{}", fenced(notes));
    }
    text
}

/// The commands of `root` that its help shows, without the `help` command of clap.
pub(crate) fn commands(root: &Command) -> impl Iterator<Item = &Command> {
    root.get_subcommands()
        .filter(|command| !command.is_hide_set() && command.get_name() != "help")
}

/// The front matter, the title with the version, and the about text of `root`.
fn front(root: &Command) -> String {
    let about = root
        .get_about()
        .map_or_else(String::new, ToString::to_string);
    // A JSON string is a YAML string in double quotes.
    let description = serde_json::Value::from(format!("{about} {WHEN}"));
    let version = root.get_version().unwrap_or_default();
    format!(
        "---\nname: {NAME}\ndescription: {description}\n---\n\n# {NAME} {version}\n\n{about}\n\n\
         `{NAME} COMMAND --help` prints the part of this file about one command.\n"
    )
}

/// The section of the command `command`: its usage, its about text, a line for each of its own
/// arguments and options, and the notes after its help.
fn section(command: &Command) -> String {
    let mut text = format!("\n## {}\n\n", heading(command));
    let usage = command.clone().render_usage().to_string();
    let usage = usage.strip_prefix("Usage: ").unwrap_or(&usage);
    let _ = writeln!(text, "Usage: `{usage}`\n");
    if let Some(about) = command.get_long_about().or_else(|| command.get_about()) {
        let _ = writeln!(text, "{about}\n");
    }
    for arg in command
        .get_arguments()
        .filter(|arg| shown(arg) && !arg.is_global_set())
    {
        text.push_str(&arg_line(arg));
    }
    if let Some(notes) = command.get_after_help() {
        let _ = write!(text, "\n{}", fenced(notes));
    }
    text
}

/// The heading of the section of `command`, as the command is typed: `foffice convert`.
pub(crate) fn heading(command: &Command) -> String {
    format!("{NAME} {}", command.get_name())
}

/// Whether the skill lists `arg`: every argument and option that the help shows, but `--help`
/// and `--version`.
fn shown(arg: &Arg) -> bool {
    !arg.is_hide_set()
        && !matches!(
            arg.get_action(),
            ArgAction::Help | ArgAction::HelpShort | ArgAction::HelpLong | ArgAction::Version
        )
}

/// The line of `arg` in a list: its name as typed, its values and default, and its help.
fn arg_line(arg: &Arg) -> String {
    let help = arg
        .get_long_help()
        .or_else(|| arg.get_help())
        .map_or_else(String::new, ToString::to_string);
    format!("- `{}`{}: {help}\n", typed(arg), values(arg))
}

/// `arg` as it is typed: `<FILE>`, `--to <KIND>` or `--overwrite`.
pub(crate) fn typed(arg: &Arg) -> String {
    let value = || format!("<{}>", value_name(arg));
    match arg.get_long() {
        None => value(),
        Some(long) if takes_value(arg) => format!("--{long} {}", value()),
        Some(long) => format!("--{long}"),
    }
}

/// The name of the value of `arg`, which its help shows.
fn value_name(arg: &Arg) -> String {
    arg.get_value_names()
        .and_then(<[_]>::first)
        .map_or_else(|| arg.get_id().as_str().to_uppercase(), ToString::to_string)
}

/// Whether `arg` takes a value, as a positional argument and an option such as `--to` do.
fn takes_value(arg: &Arg) -> bool {
    matches!(arg.get_action(), ArgAction::Set | ArgAction::Append)
}

/// The values that `arg` takes and its default, as ` (one of pdf, png; default 96)`, or nothing
/// for an argument that takes any value and has no default, and for a flag.
fn values(arg: &Arg) -> String {
    if !takes_value(arg) {
        return String::new();
    }
    let mut notes = Vec::new();
    let choices: Vec<String> = arg
        .get_possible_values()
        .iter()
        .filter(|choice| !choice.is_hide_set())
        .map(|choice| choice.get_name().to_owned())
        .collect();
    if !choices.is_empty() {
        notes.push(format!("one of {}", choices.join(", ")));
    }
    let defaults: Vec<String> = arg
        .get_default_values()
        .iter()
        .map(|value| value.to_string_lossy().into_owned())
        .collect();
    if !defaults.is_empty() {
        notes.push(format!("default {}", defaults.join(" ")));
    }
    if notes.is_empty() {
        String::new()
    } else {
        format!(" ({})", notes.join("; "))
    }
}

/// `text` in a fence of plain text, which keeps its lines and their indents.
fn fenced(text: impl std::fmt::Display) -> String {
    format!("```text\n{}\n```\n", text.to_string().trim_end())
}
