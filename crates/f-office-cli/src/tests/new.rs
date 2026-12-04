//! Tests of `foffice new`: the blank document that it writes, its page and margins, and the
//! rule that it writes no file over another without `--overwrite`.

use super::{foffice, has, text};

#[test]
fn makes_a_blank_document_that_reads_as_one_empty_paragraph() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("new.docx");
    let made = foffice(&["new", text(&file), "--format", "agent"]);
    assert_eq!(made.code, 0, "{}", made.stderr);
    assert_eq!(made.stdout, format!("path\n{}\n", text(&file)));
    has(&made.stderr, "next: foffice read ");
    let read = foffice(&["read", text(&file), "--format", "json"]);
    assert_eq!(read.code, 0, "{}", read.stderr);
    let reply: serde_json::Value = serde_json::from_str(&read.stdout).unwrap();
    assert_eq!(reply["page_count"], 1);
    let blocks = reply["blocks"].as_array().unwrap();
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0]["address"], "p1");
    assert_eq!(blocks[0]["text"], "");
}

/// The XML of the element at `at` of the main document part of `file`.
fn element(file: &str, at: &str) -> String {
    let read = foffice(&["read", file, "--part", "word/document.xml", "--at", at]);
    assert_eq!(read.code, 0, "{}", read.stderr);
    read.stdout
}

#[test]
fn takes_the_page_its_side_and_its_margins() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("wide.docx");
    let file = text(&file);
    let made = foffice(&[
        "new",
        file,
        "--page",
        "letter",
        "--landscape",
        "--margins",
        "2cm",
    ]);
    assert_eq!(made.code, 0, "{}", made.stderr);
    assert_eq!(
        element(file, "w:document/w:body/w:sectPr/w:pgSz"),
        "<w:pgSz w:w=\"15840\" w:h=\"12240\" w:orient=\"landscape\"/>\n"
    );
    has(
        &element(file, "w:document/w:body/w:sectPr/w:pgMar"),
        "w:top=\"1134\" w:right=\"1134\" w:bottom=\"1134\" w:left=\"1134\"",
    );
    let a4 = dir.path().join("a4.docx");
    assert_eq!(foffice(&["new", text(&a4)]).code, 0);
    assert_eq!(
        element(text(&a4), "w:document/w:body/w:sectPr/w:pgSz"),
        "<w:pgSz w:w=\"11906\" w:h=\"16838\"/>\n"
    );
}

#[test]
fn refuses_margins_that_are_no_length_or_leave_no_room() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("new.docx");
    for margins in ["2", "-1in", "5in"] {
        let made = foffice(&["new", text(&file), "--margins", margins]);
        assert_eq!(made.code, 2, "{margins}: {}", made.stderr);
    }
    assert!(!file.exists());
}

#[test]
fn writes_over_a_file_only_with_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("new.docx");
    std::fs::write(&file, "old").unwrap();
    let refused = foffice(&["new", text(&file)]);
    assert_eq!(refused.code, 7, "{}", refused.stderr);
    has(&refused.stderr, "exists: pass --overwrite ");
    assert_eq!(std::fs::read(&file).unwrap(), b"old");
    let made = foffice(&["new", text(&file), "--overwrite"]);
    assert_eq!(made.code, 0, "{}", made.stderr);
    assert!(std::fs::read(&file).unwrap().starts_with(b"PK"));
}
