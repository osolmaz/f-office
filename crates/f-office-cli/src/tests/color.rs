//! Tests of ANSI color policy (`--color`, `NO_COLOR`, `CLICOLOR`, `CLICOLOR_FORCE`, TTY
//! detection, machine formats, and `foffice skill`) and the crisp top-level help layout.

use std::ffi::OsString;

use super::{Environment, ErrorKind, foffice, has, paragraph, run_with, text, write_checked_docx};

const ESC: &str = "\x1b[";

fn tty_env() -> Environment {
    Environment {
        stdout_is_tty: true,
        stderr_is_tty: true,
        ..Environment::empty()
    }
}

fn env_with_vars(vars: &[(&str, &str)], is_tty: bool) -> Environment {
    let mut env = Environment::of_variables(&|name| {
        vars.iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| OsString::from(v))
    });
    env.stdout_is_tty = is_tty;
    env.stderr_is_tty = is_tty;
    env
}

fn assert_plain(ran: &super::Ran, label: &str) {
    assert!(!ran.stdout.contains(ESC), "{label} stdout: {}", ran.stdout);
    assert!(!ran.stderr.contains(ESC), "{label} stderr: {}", ran.stderr);
}

#[test]
fn bare_and_short_help_show_crisp_tagline_and_examples() {
    let bare = run_with(&Environment::empty(), &[]);
    assert_eq!(bare.code, ErrorKind::Usage.code());
    has(&bare.stderr, "Swiss Army knife for DOCX files");
    has(&bare.stderr, "Examples:\n  foffice convert ");
    has(&bare.stderr, "Run `foffice --help`");
    assert!(!bare.stderr.contains("Exit codes:"), "{}", bare.stderr);
    assert_plain(&bare, "bare");

    let short = run_with(&Environment::empty(), &["-h"]);
    assert_eq!(short.code, 0);
    has(&short.stdout, "Swiss Army knife for DOCX files");
    assert!(!short.stdout.contains("Exit codes:"), "{}", short.stdout);
    assert_plain(&short, "-h");
}

#[test]
fn long_help_retains_full_sections_and_color_docs() {
    let long = run_with(&Environment::empty(), &["--help"]);
    assert_eq!(long.code, 0);
    has(&long.stdout, "Exit codes:");
    has(&long.stdout, "Color (--color):");
    assert_plain(&long, "--help");

    let forced_help = run_with(&Environment::empty(), &["--color", "always", "--help"]);
    assert_eq!(forced_help.code, 0);
    assert!(forced_help.stdout.contains(ESC), "{}", forced_help.stdout);
}

#[test]
fn non_tty_stays_plain_unless_color_always() {
    let dir = tempfile::tempdir().unwrap();
    let file = write_checked_docx(dir.path(), "doc.docx", &paragraph("", "Hello"));

    let plain = run_with(&Environment::empty(), &["check", text(&file)]);
    assert_eq!(plain.code, 0);
    assert_plain(&plain, "non-tty auto");

    let forced = run_with(
        &Environment::empty(),
        &["--color", "always", "check", text(&file)],
    );
    assert_eq!(forced.code, 0);
    assert!(forced.stdout.contains(ESC), "{}", forced.stdout);
    assert!(forced.stderr.contains(ESC), "{}", forced.stderr);
}

#[test]
fn tty_auto_emits_ansi_and_color_never_suppresses_it() {
    let dir = tempfile::tempdir().unwrap();
    let file = write_checked_docx(dir.path(), "doc.docx", &paragraph("", "Hello"));

    let tty_auto = run_with(&tty_env(), &["check", text(&file)]);
    assert_eq!(tty_auto.code, 0);
    assert!(tty_auto.stdout.contains(ESC), "{}", tty_auto.stdout);

    let tty_never = run_with(&tty_env(), &["--color", "never", "check", text(&file)]);
    assert_eq!(tty_never.code, 0);
    assert_plain(&tty_never, "tty never");
}

#[test]
fn env_vars_no_color_clicolor_and_clicolor_force_are_honored() {
    let dir = tempfile::tempdir().unwrap();
    let file = write_checked_docx(dir.path(), "doc.docx", &paragraph("", "Hello"));

    // NO_COLOR=1 disables color even on a TTY and even alongside CLICOLOR_FORCE=1.
    let no_color = env_with_vars(&[("NO_COLOR", "1"), ("CLICOLOR_FORCE", "1")], true);
    assert_plain(&run_with(&no_color, &["check", text(&file)]), "NO_COLOR=1");

    // Empty NO_COLOR="" does not disable color on a TTY.
    let empty_no_color = env_with_vars(&[("NO_COLOR", "")], true);
    assert!(
        run_with(&empty_no_color, &["check", text(&file)])
            .stdout
            .contains(ESC)
    );

    // CLICOLOR=0 disables color on a TTY; CLICOLOR_FORCE=1 enables color on non-TTY.
    let clicolor_off = env_with_vars(&[("CLICOLOR", "0")], true);
    assert_plain(
        &run_with(&clicolor_off, &["check", text(&file)]),
        "CLICOLOR=0",
    );
    let clicolor_force = env_with_vars(&[("CLICOLOR_FORCE", "1")], false);
    assert!(
        run_with(&clicolor_force, &["check", text(&file)])
            .stdout
            .contains(ESC)
    );
}

#[test]
fn machine_formats_never_emit_ansi_even_with_color_always_and_tty() {
    let dir = tempfile::tempdir().unwrap();
    let file = write_checked_docx(dir.path(), "doc.docx", &paragraph("", "Hello"));
    let missing = dir.path().join("missing.docx");
    let tty = tty_env();

    for fmt in ["agent", "json", "quiet"] {
        let ok = run_with(
            &tty,
            &["--color", "always", "--format", fmt, "check", text(&file)],
        );
        assert_eq!(ok.code, 0, "{fmt}: {}", ok.stderr);
        assert_plain(&ok, fmt);

        let err = run_with(
            &tty,
            &[
                "--color",
                "always",
                "--format",
                fmt,
                "check",
                text(&missing),
            ],
        );
        assert_ne!(err.code, 0);
        assert_plain(&err, fmt);

        let usage = run_with(&tty, &["--color", "always", "--format", fmt, "--bogus"]);
        assert_eq!(usage.code, ErrorKind::Usage.code());
        assert_plain(&usage, fmt);
    }
}

#[test]
fn skill_stdout_remains_pure_markdown_even_with_color_always_and_tty() {
    let skill_tty = run_with(&tty_env(), &["--color", "always", "skill"]);
    assert_eq!(skill_tty.code, 0);
    assert_plain(&skill_tty, "skill");
    let skill_plain = foffice(&["skill"]);
    assert_eq!(skill_tty.stdout, skill_plain.stdout);
}

#[test]
fn errors_and_human_commands_style_cleanly_under_color_always() {
    let dir = tempfile::tempdir().unwrap();
    let file = write_checked_docx(dir.path(), "doc.docx", &paragraph("", "Hello"));
    let out_docx = dir.path().join("blank.docx");

    let created = run_with(
        &Environment::empty(),
        &["--color", "always", "new", text(&out_docx)],
    );
    assert_eq!(created.code, 0);
    assert!(created.stdout.contains(ESC), "{}", created.stdout);

    let read = run_with(
        &Environment::empty(),
        &["--color", "always", "read", text(&file)],
    );
    assert_eq!(read.code, 0);
    assert!(read.stdout.contains(ESC), "{}", read.stdout);

    let missing = run_with(
        &Environment::empty(),
        &[
            "--color",
            "always",
            "check",
            text(&dir.path().join("nope.docx")),
        ],
    );
    assert_eq!(missing.code, ErrorKind::InputUnreadable.code());
    assert!(missing.stderr.contains(ESC), "{}", missing.stderr);
    assert!(missing.stderr.contains("error[input-unreadable]"));
}
