//! The output of each command in each format, kept in `src/tests/snapshots/`: the exit code,
//! stdout and stderr of `new`, `read`, `convert`, `edit`, `check` and `diff`, with their errors, on the
//! generated documents. A change of the code that prints a command's output changes a file here,
//! so the diff of a pull request shows every change of the output. With the variable
//! `F_OFFICE_CLI_SNAPSHOTS=write`, the test writes the files in place of comparing them.

use std::fmt::Write as _;
use std::path::Path;

use super::{foffice, paragraph, text, two_pages, write_checked_docx, write_docx};

/// The formats of the output, in the order of a snapshot file.
const FORMATS: [&str; 4] = ["human", "agent", "json", "quiet"];

/// The edit list of the scenarios of `edit`: a replace in the paragraph of the second page.
const EDITS: &str = r#"[{"op": "replace", "at": "p3", "text": "Second", "value": "Next"}]"#;

/// The document of two pages with another text on its second page.
fn two_pages_changed() -> String {
    two_pages().replace(
        &paragraph("<w:pageBreakBefore/>", "Second page"),
        &paragraph("<w:pageBreakBefore/>", "Second page, changed"),
    )
}

/// One run of each format of the command `args`, in which `{format}` stands for the format's
/// name, so that each format writes into its own files; with each path of `dir` written as
/// `$DIR`.
fn runs(dir: &Path, args: &[&str]) -> String {
    let mut all = String::new();
    for format in FORMATS {
        let args: Vec<String> = args
            .iter()
            .map(|arg| arg.replace("{format}", format))
            .collect();
        let mut with_format: Vec<&str> = args.iter().map(String::as_str).collect();
        with_format.extend(["--format", format]);
        let ran = foffice(&with_format);
        let dir = text(dir);
        let (stdout, stderr) = (
            ran.stdout.replace(dir, "$DIR"),
            ran.stderr.replace(dir, "$DIR"),
        );
        let _ = write!(
            all,
            "== {format}: exit {}\n-- stdout\n{stdout}-- stderr\n{stderr}",
            ran.code
        );
    }
    all
}

/// Compares `actual` with the snapshot `name`, or writes it when the variable asks for that.
#[track_caller]
fn check(name: &str, actual: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/tests/snapshots")
        .join(format!("{name}.txt"));
    if std::env::var_os("F_OFFICE_CLI_SNAPSHOTS").is_some_and(|value| value == "write") {
        std::fs::write(&path, actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        expected == actual,
        "the output differs from {}:\n{actual}",
        path.display()
    );
}

#[test]
fn new_prints_the_same_output_in_each_format() {
    let dir = tempfile::tempdir().unwrap();
    let file = format!("{}/new-{{format}}.docx", text(dir.path()));
    check("new", &runs(dir.path(), &["new", &file]));
    check("new-exists", &runs(dir.path(), &["new", &file]));
}

#[test]
fn read_prints_the_same_output_in_each_format() {
    let dir = tempfile::tempdir().unwrap();
    let file = write_docx(dir.path(), "doc.docx", &two_pages());
    let file = text(&file);
    check("read", &runs(dir.path(), &["read", file]));
    check("read-at", &runs(dir.path(), &["read", file, "--at", "t1"]));
    check(
        "read-at-missing",
        &runs(dir.path(), &["read", file, "--at", "p9"]),
    );
    check(
        "read-part",
        &runs(
            dir.path(),
            &[
                "read",
                file,
                "--part",
                "word/document.xml",
                "--at",
                "w:document/w:body/w:p[3]",
            ],
        ),
    );
    check(
        "read-search",
        &runs(
            dir.path(),
            &[
                "read",
                file,
                "--part",
                "word/document.xml",
                "--at",
                "w:document//w:t/text()",
            ],
        ),
    );
}

#[test]
fn convert_prints_the_same_output_in_each_format() {
    let dir = tempfile::tempdir().unwrap();
    let file = write_docx(dir.path(), "doc.docx", &two_pages());
    let file = text(&file);
    let outdir = format!("{}/pdf-{{format}}", text(dir.path()));
    check(
        "convert-pdf",
        &runs(
            dir.path(),
            &["convert", file, "--to", "pdf", "--outdir", &outdir],
        ),
    );
    check(
        "convert-pdf-exists",
        &runs(
            dir.path(),
            &["convert", file, "--to", "pdf", "--outdir", &outdir],
        ),
    );
    let pngs = format!("{}/png-{{format}}", text(dir.path()));
    check(
        "convert-png",
        &runs(
            dir.path(),
            &[
                "convert", file, "--to", "png", "--pages", "1-2", "--outdir", &pngs,
            ],
        ),
    );
    check(
        "convert-png-past-the-last-page",
        &runs(
            dir.path(),
            &[
                "convert", file, "--to", "png", "--pages", "3", "--outdir", &pngs,
            ],
        ),
    );
    check(
        "convert-pdf-with-pages",
        &runs(
            dir.path(),
            &["convert", file, "--to", "pdf", "--pages", "1"],
        ),
    );
}

#[test]
fn edit_prints_the_same_output_in_each_format() {
    let dir = tempfile::tempdir().unwrap();
    let file = write_docx(dir.path(), "doc.docx", &two_pages());
    let file = text(&file);
    let list = dir.path().join("edits.json");
    std::fs::write(&list, EDITS).unwrap();
    let list = text(&list);
    let out = format!("{}/edited-{{format}}.docx", text(dir.path()));
    check(
        "edit",
        &runs(dir.path(), &["edit", file, list, "--out", &out]),
    );
    check(
        "edit-out-exists",
        &runs(dir.path(), &["edit", file, list, "--out", &out]),
    );
    check(
        "edit-dry-run",
        &runs(dir.path(), &["edit", file, list, "--dry-run"]),
    );
}

#[test]
fn check_prints_the_same_output_in_each_format() {
    let dir = tempfile::tempdir().unwrap();
    let file = write_docx(dir.path(), "doc.docx", &two_pages());
    check("check", &runs(dir.path(), &["check", text(&file)]));
    let valid = write_checked_docx(dir.path(), "valid.docx", &paragraph("", "Text"));
    check("check-valid", &runs(dir.path(), &["check", text(&valid)]));
    let not_zip = dir.path().join("text.docx");
    std::fs::write(&not_zip, "not a package").unwrap();
    check(
        "check-not-docx",
        &runs(dir.path(), &["check", text(&not_zip)]),
    );
}

#[test]
fn diff_prints_the_same_output_in_each_format() {
    let dir = tempfile::tempdir().unwrap();
    let old = write_docx(dir.path(), "old.docx", &two_pages());
    let new = write_docx(dir.path(), "new.docx", &two_pages_changed());
    let (old, new) = (text(&old), text(&new));
    let outdir = format!("{}/diff-{{format}}", text(dir.path()));
    check(
        "diff",
        &runs(dir.path(), &["diff", old, new, "--outdir", &outdir]),
    );
    check(
        "diff-equal",
        &runs(dir.path(), &["diff", old, old, "--outdir", &outdir]),
    );
    let none = format!("{}/none-{{format}}", text(dir.path()));
    check(
        "diff-no-images",
        &runs(
            dir.path(),
            &["diff", old, new, "--outdir", &none, "--max-regions", "0"],
        ),
    );
}
