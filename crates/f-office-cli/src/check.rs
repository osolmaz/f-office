//! `foffice check`: the findings of the package check of a DOCX file (**Package check**,
//! **Finding**): the faults of its package, of the XML of its parts against the schemas and of
//! the references between and inside its parts, each with its severity, its kind, its part, the
//! path of its element and its fix.

use std::path::PathBuf;

use f_office::package_check::{self, Finding, Severity};
use serde::Serialize;

use crate::Done;
use crate::args::CheckArgs;
use crate::context::Context;
use crate::document;
use crate::failure::Failure;
use crate::next::Next;
use crate::output::{Format, Out, escaped};

/// The exit code of `foffice check` when a finding is an error; the codes of errors of the
/// command start at 2.
pub const FILE_HAS_ERRORS: u8 = 1;

/// What `check` is asked for.
#[derive(Debug)]
pub(crate) struct CheckRequest {
    /// The DOCX file.
    pub(crate) file: PathBuf,
}

/// The reply of `check` (**Command reply**).
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct CheckReply {
    /// The DOCX file.
    pub(crate) file: PathBuf,
    /// The findings that are errors.
    pub(crate) error_count: usize,
    /// The findings that are warnings.
    pub(crate) warning_count: usize,
    /// The findings: those of the package, then those of the schemas, then those of the
    /// references, each in the order of the parts and of their elements.
    pub(crate) findings: Vec<FindingLine>,
}

/// One finding, as the reply gives it.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct FindingLine {
    /// `error` or `warning`.
    pub(crate) severity: &'static str,
    /// The kind, such as `target-missing`, `child-order` or `no-such-style`.
    pub(crate) kind: &'static str,
    /// The part where the fault lies, such as `word/document.xml`.
    pub(crate) part: String,
    /// The path of the element of the part where the fault lies, such as
    /// `w:document/w:body/w:p[3]/w:pPr/w:pStyle`, which `read` takes with the part; none for a
    /// fault of the whole part.
    pub(crate) at: Option<String>,
    /// What is wrong and how to fix it.
    pub(crate) message: String,
}

impl FindingLine {
    /// The line of `finding`.
    fn of(finding: Finding) -> Self {
        Self {
            severity: finding.severity.name(),
            kind: finding.kind.name(),
            part: finding.part,
            at: finding.path,
            message: finding.message,
        }
    }

    /// Whether the finding is an error.
    fn is_error(&self) -> bool {
        self.severity == Severity::Error.name()
    }
}

/// Runs `foffice check`, and returns whether a finding is an error.
///
/// # Errors
///
/// When [`execute`] fails.
pub(crate) fn run(args: &CheckArgs, context: &Context, out: &mut Out<'_>) -> Result<bool, Failure> {
    let request = CheckRequest {
        file: args.file.clone(),
    };
    let done = execute(&request, context)?;
    print(&done.reply, out);
    if let Some(next) = &done.next {
        out.next(next.command_line());
    }
    Ok(done.reply.error_count > 0)
}

/// Checks the file of `request`.
///
/// # Errors
///
/// When the file lies outside the allowed folders, cannot be read, or is not a DOCX package.
pub(crate) fn execute(
    request: &CheckRequest,
    context: &Context,
) -> Result<Done<CheckReply>, Failure> {
    context.files().check_allowed(&request.file)?;
    let bytes = document::read(&request.file, context)?;
    let target = context.layered()?.configuration.target.unwrap_or_default();
    let findings: Vec<FindingLine> = package_check::check(&bytes, target, &context.limits.package)
        .map_err(|error| Failure::of_package(&request.file, &error))?
        .into_iter()
        .map(FindingLine::of)
        .collect();
    let error_count = findings.iter().filter(|line| line.is_error()).count();
    let next = next(&request.file, &findings);
    Ok(Done {
        reply: CheckReply {
            file: request.file.clone(),
            error_count,
            warning_count: findings.len() - error_count,
            findings,
        },
        next,
    })
}

/// The next step: the element of the first finding that has one, an error before a warning; the
/// blocks of the file when it has no finding; else none.
fn next(file: &std::path::Path, findings: &[FindingLine]) -> Option<Next> {
    if findings.is_empty() {
        return Some(Next::Read {
            file: file.to_path_buf(),
        });
    }
    let with_path =
        |error: bool| (findings.iter()).find(|line| line.is_error() == error && line.at.is_some());
    let line = with_path(true).or_else(|| with_path(false))?;
    Some(Next::ReadElement {
        file: file.to_path_buf(),
        part: line.part.clone(),
        at: line.at.clone()?,
    })
}

/// Writes the reply in the format of `out`.
fn print(reply: &CheckReply, out: &mut Out<'_>) {
    match out.format {
        Format::Json => out.reply(reply),
        Format::Quiet => {
            for line in &reply.findings {
                out.data(line.kind);
            }
        }
        Format::Agent => {
            out.data("severity\tkind\tpart\tat\tmessage");
            for line in &reply.findings {
                out.data(format_args!(
                    "{}\t{}\t{}\t{}\t{}",
                    line.severity,
                    line.kind,
                    escaped(&line.part),
                    escaped(line.at.as_deref().unwrap_or("")),
                    escaped(&line.message)
                ));
            }
        }
        Format::Human => print_human(reply, out),
    }
}

/// Writes the counts, then each finding on two lines: its severity, kind and place, then its
/// message.
fn print_human(reply: &CheckReply, out: &mut Out<'_>) {
    let p = out.palette();
    if reply.findings.is_empty() {
        out.data(p.success("no finding"));
        return;
    }
    let errors_text = format!("errors: {}", reply.error_count);
    let errors_summary = if reply.error_count > 0 {
        p.error(errors_text)
    } else {
        p.success(errors_text)
    };
    let warnings_text = format!("warnings: {}", reply.warning_count);
    let warnings_summary = if reply.warning_count > 0 {
        p.warning(warnings_text)
    } else {
        p.dim(warnings_text)
    };
    out.data(format_args!("{errors_summary}, {warnings_summary}"));
    for line in &reply.findings {
        let severity = if line.severity == "error" {
            p.error(line.severity)
        } else {
            p.warning(line.severity)
        };
        let at = line
            .at
            .as_deref()
            .map_or_else(String::new, |at| format!(" {}", escaped(at)));
        out.data(format_args!(
            "{severity} {} {}",
            p.bold(line.kind),
            p.dim(format_args!("in {}{at}", escaped(&line.part)))
        ));
        out.data(format_args!("  {}", escaped(&line.message)));
    }
}
