//! `foffice edit`: an edit list made all or none, with the check after: the new file must open
//! in F-Office and, after named edits, have the text blocks that they make, and the command
//! prints the pages that the edits changed, added or removed, and each new warning.

use std::collections::HashSet;
use std::fs::OpenOptions;
use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};

use f_office::edit::{
    self, Edit, EditError, EditFault, EditLimits, ExpectedBlocks, ListContext, NamedFault,
};
use f_office::{Document, TextBlock, Warned, Warning, Warnings};
use serde_json::json;

use crate::Environment;
use crate::args::{Cli, EditArgs};
use crate::configuration;
use crate::document;
use crate::failure::{ErrorKind, Failure};
use crate::output::{Format, Out, escaped, shell_word};
use crate::pages::{PageChanges, pages_word};

/// The name of the edit list that `foffice edit` reads from stdin.
const STDIN: &str = "-";

/// Runs `foffice edit`.
///
/// # Errors
///
/// When `--out` exists without `--force`, a file cannot be read, the edit list does not read,
/// the list holds a named edit and the file does not open in F-Office, an edit does not fit the
/// file, the edited file does not open in F-Office or lacks the text blocks that the named edits
/// make, or `--out` cannot be written. In each case the command writes nothing.
pub(crate) fn run(
    cli: &Cli,
    args: &EditArgs,
    environment: &Environment,
    out: &mut Out<'_>,
) -> Result<(), Failure> {
    let target = if args.dry_run {
        None
    } else {
        args.out.as_deref()
    };
    if let Some(path) = target
        && !args.force
        && path.exists()
    {
        return Err(Failure::new(
            ErrorKind::OutputExists,
            format!(
                "{} exists: pass --force to overwrite it, or choose another --out",
                path.display()
            ),
        ));
    }
    let bytes = document::read(&args.file)?;
    let limits = EditLimits::default();
    let list = read_list(&args.edits, limits.max_list_bytes)?;
    let read_image = |path: &str| {
        std::fs::File::open(path)
            .and_then(|file| read_capped(file, limits.max_image_bytes))
            .map_err(|error| format!("{path} cannot be read: {error}: check the path"))
    };
    let context = ListContext {
        author: args.author.as_deref(),
        read_image: &read_image,
    };
    let edits = edit::parse(&list, &limits, &context).map_err(|error| {
        Failure::new(
            ErrorKind::EditList,
            format!("{}: {error}", args.edits.display()),
        )
    })?;
    let layered = configuration::read(cli)?;
    let fonts = document::load_fonts(cli, environment, out)?;
    let before = document::lay_out(&bytes, &fonts, &layered);
    let blocks = blocks_before(&before, &edits)?;
    let edited = edit::apply(&bytes, blocks, &edits, &limits)
        .map_err(|error| failure_of_edit(&args.file, &error))?;
    let before = before.ok();
    let after = document::lay_out(&edited.value.docx, &fonts, &layered).map_err(|error| {
        Failure::new(
            ErrorKind::EditNotMade,
            format!(
                "the edited file does not open in F-Office: {}: nothing was written; change the edits",
                f_office::error_chain(&error)
            ),
        )
    })?;
    check_blocks(edited.value.expected.as_ref(), after.value.text_blocks())?;
    let old_pages = before
        .as_ref()
        .map_or(&[][..], |opened| opened.value.pages());
    let changes = PageChanges::between(old_pages, after.value.pages());
    let old_warnings = before.as_ref().map(|opened| &opened.warnings);
    out.warnings(&new_warnings(
        &edited.warnings,
        &after.warnings,
        old_warnings,
    ));
    let replaces_file = target.is_some_and(|path| same_file(&args.file, path));
    if let Some(path) = target {
        write_new(path, &edited.value.docx)?;
    }
    report(
        &Report {
            args,
            written: target,
            edits: edits.len(),
            pages: (old_pages.len(), after.value.pages().len()),
            before_kept: before.is_some() && !replaces_file,
            changes: &changes,
        },
        out,
    );
    Ok(())
}

/// Whether the paths `file` and `out` name the same file that exists, so that writing `out`
/// replaces `file`.
fn same_file(file: &Path, out: &Path) -> bool {
    match (std::fs::canonicalize(file), std::fs::canonicalize(out)) {
        (Ok(file), Ok(out)) => file == out,
        _ => false,
    }
}

/// The text blocks of the file before the edits, which its named edits name: none when the list
/// holds no named edit and the file does not open.
fn blocks_before<'d>(
    before: &'d Result<Warned<Document>, f_office::Error>,
    edits: &[Edit],
) -> Result<&'d [TextBlock], Failure> {
    match before {
        Ok(opened) => Ok(opened.value.text_blocks()),
        Err(error) if edits.iter().any(|edit| matches!(edit, Edit::Named(_))) => Err(Failure::new(
            ErrorKind::EditNotMade,
            format!(
                "the file does not open in F-Office, and a named edit needs its blocks: {}: nothing was written; use raw edits (\"op\": \"xml\")",
                f_office::error_chain(error)
            ),
        )),
        Err(_) => Ok(&[]),
    }
}

/// The check after named edits: the new file's text blocks must be those that the edits make.
fn check_blocks(expected: Option<&ExpectedBlocks>, after: &[TextBlock]) -> Result<(), Failure> {
    let Some(expected) = expected else {
        return Ok(());
    };
    expected.compare(after).map_err(|mismatch| {
        Failure::new(
            ErrorKind::EditNotMade,
            format!(
                "the edited file's text blocks differ from those that the edits make: {mismatch}: nothing was written; make the edit with a raw edit (\"op\": \"xml\")"
            ),
        )
    })
}

/// The failure of an edit list that could not be made: a file that is no package, an address
/// that names nothing, or an edit that does not fit the file.
pub(crate) fn failure_of_edit(file: &Path, error: &EditError) -> Failure {
    let kind = match error.fault {
        EditFault::Package(_) => ErrorKind::NotDocx,
        EditFault::NoSuchPart(_)
        | EditFault::UndeclaredPathPrefix(_)
        | EditFault::NoElement { .. }
        | EditFault::Ambiguous { .. }
        | EditFault::Named(NamedFault::NoBlock(_)) => ErrorKind::AddressNotFound,
        _ => ErrorKind::EditNotMade,
    };
    let fix = match kind {
        ErrorKind::EditNotMade | ErrorKind::AddressNotFound => ": nothing was written",
        _ => "",
    };
    Failure::new(
        kind,
        format!("{}: {}{fix}", file.display(), f_office::error_chain(error)),
    )
}

/// The bytes of the edit list `path`, or of stdin for `-`: at most one byte more than `limit`,
/// so that the list's reader refuses a larger list without reading all of it.
fn read_list(path: &Path, limit: usize) -> Result<Vec<u8>, Failure> {
    let unreadable = |error: std::io::Error| {
        Failure::new(
            ErrorKind::InputUnreadable,
            format!("{} cannot be read: {error}: check the path", path.display()),
        )
    };
    if path.as_os_str() == STDIN {
        read_capped(std::io::stdin().lock(), limit).map_err(unreadable)
    } else {
        std::fs::File::open(path)
            .and_then(|file| read_capped(file, limit))
            .map_err(unreadable)
    }
}

/// The bytes of `reader`: at most one byte more than `limit`, so that the reader of what it
/// holds refuses a larger input without reading all of it.
fn read_capped(reader: impl std::io::Read, limit: usize) -> std::io::Result<Vec<u8>> {
    let cap = u64::try_from(limit).unwrap_or(u64::MAX).saturating_add(1);
    let mut bytes = Vec::new();
    reader.take(cap).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// The warnings of the edits, and those of the edited file that the file before did not have.
fn new_warnings(edits: &Warnings, after: &Warnings, before: Option<&Warnings>) -> Warnings {
    let known: HashSet<&Warning> = before.map_or_else(HashSet::new, |warnings| {
        warnings.iter().map(|(warning, _)| warning).collect()
    });
    let mut new = Warnings::new();
    for (warning, count) in edits.iter() {
        new.add(warning.clone(), count);
    }
    for (warning, count) in after.iter().filter(|(warning, _)| !known.contains(warning)) {
        new.add(warning.clone(), count);
    }
    new
}

/// Writes `bytes` to `path` through a temporary file in its folder and a rename, so that a
/// failure leaves no part of a file at `path`.
fn write_new(path: &Path, bytes: &[u8]) -> Result<(), Failure> {
    let unwritable = |error: std::io::Error| {
        Failure::new(
            ErrorKind::OutputUnwritable,
            format!(
                "{} cannot be written: {error}: choose an --out in a folder that can be written",
                path.display()
            ),
        )
    };
    let folder = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = path
        .file_name()
        .map_or_else(|| "edited".into(), |name| name.to_string_lossy());
    let temporary: PathBuf = folder.join(format!(".{name}.foffice-{}.tmp", std::process::id()));
    let written = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .and_then(|mut file| {
            file.write_all(bytes)?;
            file.sync_all()
        })
        .and_then(|()| std::fs::rename(&temporary, path));
    if written.is_err() {
        // The temporary file may not exist; a failure to remove it changes nothing to report.
        let _ = std::fs::remove_file(&temporary);
    }
    written.map_err(unwritable)
}

/// What `foffice edit` reports.
struct Report<'r> {
    /// The command's arguments.
    args: &'r EditArgs,
    /// The written file, or `None` for a dry run.
    written: Option<&'r Path>,
    /// The number of edits.
    edits: usize,
    /// The page counts before and after.
    pages: (usize, usize),
    /// Whether the file before the edits opened in F-Office and stays beside the written file,
    /// which does not replace it, so that `foffice diff` can compare the two.
    before_kept: bool,
    /// The pages that changed.
    changes: &'r PageChanges,
}

/// Writes the report and the next command.
fn report(report: &Report<'_>, out: &mut Out<'_>) {
    let changes = report.changes;
    let list = |pages: &[usize]| {
        pages
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<String>>()
            .join(",")
    };
    let (before, after) = report.pages;
    match out.format {
        Format::Json => out.json(&json!({
            "file": report.written,
            "written": report.written.is_some(),
            "edits": report.edits,
            "pages_before": before,
            "pages_after": after,
            "changed": changes.changed,
            "added": changes.added,
            "removed": changes.removed,
        })),
        Format::Quiet => {
            if let Some(path) = report.written {
                out.data(path.display());
            }
        }
        Format::Agent => {
            out.data("file\tedits\tpages_before\tpages_after\tchanged\tadded\tremoved");
            let file = report
                .written
                .map_or_else(Default::default, Path::to_string_lossy);
            out.data(format_args!(
                "{}\t{}\t{before}\t{after}\t{}\t{}\t{}",
                escaped(&file),
                report.edits,
                list(&changes.changed),
                list(&changes.added),
                list(&changes.removed)
            ));
        }
        Format::Human => {
            match report.written {
                Some(path) => out.data(format_args!(
                    "wrote {}  {} edits",
                    path.display(),
                    report.edits
                )),
                None => out.data(format_args!(
                    "dry run: {} edits made, nothing written",
                    report.edits
                )),
            }
            out.data(format_args!("pages: {before} before, {after} after"));
            for (name, pages) in [
                ("changed", &changes.changed),
                ("added", &changes.added),
                ("removed", &changes.removed),
            ] {
                if !pages.is_empty() {
                    out.data(format_args!("{name} pages: {}", list(pages)));
                }
            }
        }
    }
    next(report, out);
}

/// Writes the next command: the changed regions of the changed and added pages of the written
/// file, or their page images when the file before did not open or the written file replaced
/// it, or the same edit without `--dry-run`.
fn next(report: &Report<'_>, out: &mut Out<'_>) {
    let args = report.args;
    let Some(written) = report.written else {
        let target = args
            .out
            .as_deref()
            .map_or_else(|| "OUT.docx".to_owned(), shell_word);
        out.next(format_args!(
            "foffice edit {} {} --out {target}",
            shell_word(&args.file),
            shell_word(&args.edits)
        ));
        return;
    };
    match report.changes.span() {
        Some((first, last)) if report.before_kept => out.next(format_args!(
            "foffice diff {} {} --pages {}",
            shell_word(&args.file),
            shell_word(written),
            pages_word(first, last)
        )),
        Some((first, last)) => out.next(format_args!(
            "foffice convert {} --to png --pages {}",
            shell_word(written),
            pages_word(first, last)
        )),
        None => out.next(format_args!("foffice read {}", shell_word(written))),
    }
}
