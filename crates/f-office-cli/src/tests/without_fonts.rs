//! Tests of the base tools on a host without fonts: the calls that need no layout run, give what
//! a host with fonts gives and leave out what only the layout gives, and the calls that need the
//! layout fail with `no-fonts`.

use std::fmt::Display;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};

use super::{ErrorKind, TEST_FONTS, paragraph, two_pages, write_checked_docx, write_docx};
use crate::Environment;
use crate::args::{MarkupArg, OutputKind, PageRange};
use crate::context::{Context, GlobalOptions};
use crate::convert::{self, ConvertRequest};
use crate::diff::{self, DiffRequest};
use crate::edit::{self, EditRequest, ListInput};
use crate::failure::Failure;
use crate::output::Notes;
use crate::read::{self, Block, ReadReply, ReadRequest};
use crate::redline::{self, RedlineRequest};

/// Notes that keep nothing.
struct Quiet;

impl Notes for Quiet {
    fn warning(&mut self, _kind: &str, _text: &dyn Display, _count: u32) {}
}

/// The options of a host whose font folder holds the test fonts.
fn options() -> GlobalOptions {
    GlobalOptions {
        fonts: vec![PathBuf::from(TEST_FONTS)],
        no_system_fonts: true,
        ..GlobalOptions::default()
    }
}

/// The context of a host with the test fonts.
fn with_fonts() -> Context {
    Context::new(options(), &Environment::empty()).unwrap()
}

/// The context of a host without fonts.
fn without_fonts() -> Context {
    Context::without_fonts(options(), &Environment::empty()).unwrap()
}

/// The request of `read` for the blocks of `file`, of the pages `pages`, or the revisions and
/// comments when `review`.
fn read_request(file: &Path, pages: Option<PageRange>, review: bool) -> ReadRequest {
    ReadRequest {
        file: file.to_path_buf(),
        at: None,
        pages,
        revisions: review,
        comments: review,
    }
}

/// The blocks of a read reply.
fn blocks(reply: &ReadReply) -> &crate::read::BlocksReply {
    match reply {
        ReadReply::Blocks(blocks) => blocks,
        _ => panic!("not blocks: {reply:?}"),
    }
}

/// The address, the path and the text of each block, which do not need the layout.
fn texts(blocks: &[Block]) -> Vec<String> {
    blocks
        .iter()
        .map(|block| {
            let json = serde_json::to_value(block).unwrap();
            format!("{} {} {}", json["address"], json["path"], json["text"])
        })
        .collect()
}

#[test]
fn reads_the_blocks_of_a_host_with_fonts_without_their_pages() {
    let dir = tempfile::tempdir().unwrap();
    let file = write_docx(dir.path(), "doc.docx", &two_pages());
    let request = read_request(&file, None, false);
    let laid = read::execute(&request, &with_fonts(), &mut Quiet).unwrap();
    let unlaid = read::execute(&request, &without_fonts(), &mut Quiet).unwrap();
    let (laid, unlaid) = (blocks(&laid.reply), blocks(&unlaid.reply));
    assert_eq!(laid.page_count, Some(2));
    assert_eq!(unlaid.page_count, None);
    assert!(!laid.blocks.is_empty());
    assert_eq!(texts(&unlaid.blocks), texts(&laid.blocks));
    for block in &unlaid.blocks {
        assert_eq!(
            serde_json::to_value(block).unwrap()["pages"],
            serde_json::Value::Null
        );
    }
}

/// The review reply of `read` for the revisions and comments of `file` on `context`, as JSON.
fn review(file: &Path, context: &Context) -> serde_json::Value {
    let request = read_request(file, None, true);
    match read::execute(&request, context, &mut Quiet).map(|done| done.reply) {
        Ok(ReadReply::Review(review)) => serde_json::to_value(review).unwrap(),
        Ok(reply) => panic!("not a review: {reply:?}"),
        Err(failure) => panic!("{failure}"),
    }
}

/// The items of `kind`, revisions or comments, of the review `review`, each with its text and
/// its boxes.
fn items(review: &serde_json::Value, kind: &str) -> Vec<(serde_json::Value, serde_json::Value)> {
    (review[kind].as_array().unwrap().iter())
        .map(|item| (item["text"].clone(), item["boxes"].clone()))
        .collect()
}

#[test]
fn reads_the_revisions_and_comments_without_their_boxes() {
    let dir = tempfile::tempdir().unwrap();
    let file = tracked_file(dir.path());
    let (laid, unlaid) = (
        review(&file, &with_fonts()),
        review(&file, &without_fonts()),
    );
    assert_eq!(unlaid["page_count"], serde_json::Value::Null);
    for kind in ["revisions", "comments"] {
        let (laid, unlaid) = (items(&laid, kind), items(&unlaid, kind));
        assert_ne!(laid.len(), 0, "{kind}");
        let texts = |items: &[(serde_json::Value, serde_json::Value)]| -> Vec<serde_json::Value> {
            items.iter().map(|(text, _)| text.clone()).collect()
        };
        assert_eq!(texts(&unlaid), texts(&laid), "{kind}");
        assert!(laid.iter().all(|(_, boxes)| boxes.is_array()), "{kind}");
        assert!(unlaid.iter().all(|(_, boxes)| boxes.is_null()), "{kind}");
    }
}

/// A file with tracked revisions and a comment, made by `edit` on a host with fonts.
fn tracked_file(folder: &Path) -> PathBuf {
    let original = write_checked_docx(
        folder,
        "original.docx",
        &format!(
            "{}{}",
            paragraph("", "Payment is due within 30 days."),
            paragraph("", "Governing law is New York.")
        ),
    );
    let out = folder.join("tracked.docx");
    let request = EditRequest {
        file: original,
        list: ListInput::Json(
            br#"[
                {"op": "replace", "at": "p1", "text": "30 days", "value": "45 business days"},
                {"op": "add", "at": "p2", "text": "New York", "comment": {"value": "Verify venue."}}
            ]"#
            .to_vec(),
        ),
        out: Some(out.clone()),
        dry_run: false,
        overwrite: false,
        author: Some("Alice".to_owned()),
        track_changes: true,
        date: None,
        enable_track_revisions: false,
        refresh_fields: false,
    };
    edit::execute(&request, &with_fonts(), &mut Quiet).unwrap();
    out
}

/// Edits `original` into `edited` on a host without fonts, and checks that the reply leaves out
/// the pages and that the written file holds the edit.
fn edit_without_fonts(original: &Path, edited: &Path) {
    let edit = EditRequest {
        file: original.to_path_buf(),
        list: ListInput::Json(
            br#"[{"op": "replace", "at": "p1", "text": "30", "value": "45"}]"#.to_vec(),
        ),
        out: Some(edited.to_path_buf()),
        dry_run: false,
        overwrite: false,
        author: None,
        track_changes: false,
        date: None,
        enable_track_revisions: false,
        refresh_fields: false,
    };
    let done = edit::execute(&edit, &without_fonts(), &mut Quiet).unwrap();
    assert!(done.reply.written);
    assert!(done.reply.pages.is_none());
    let json = serde_json::to_value(&done.reply).unwrap();
    assert!(json.get("pages_before").is_none(), "{json}");
    let read = read::execute(
        &read_request(edited, None, false),
        &without_fonts(),
        &mut Quiet,
    );
    let read = read.unwrap();
    assert!(texts(&blocks(&read.reply).blocks)[0].contains("Term is 45 days."));
}

#[test]
fn edits_and_redlines_and_leaves_out_the_pages() {
    let dir = tempfile::tempdir().unwrap();
    let original = write_checked_docx(dir.path(), "v1.docx", &paragraph("", "Term is 30 days."));
    let edited = dir.path().join("v2.docx");
    edit_without_fonts(&original, &edited);
    let redline = |out: &str, context: &Context| {
        let request = RedlineRequest {
            original: original.clone(),
            revised: edited.clone(),
            out: dir.path().join(out),
            author: "Counsel".to_owned(),
            date: None,
            enable_track_revisions: false,
            overwrite: false,
        };
        redline::execute(&request, context, &mut Quiet)
            .unwrap()
            .reply
    };
    let (laid, unlaid) = (
        redline("laid.docx", &with_fonts()),
        redline("unlaid.docx", &without_fonts()),
    );
    assert_eq!(laid.pages, Some(1));
    assert_eq!(unlaid.pages, None);
    assert_ne!(unlaid.revisions, 0);
    assert_eq!(unlaid.revisions, laid.revisions);
}

#[test]
fn refuses_each_call_that_needs_the_layout_with_no_fonts() {
    let dir = tempfile::tempdir().unwrap();
    let file = write_docx(dir.path(), "doc.docx", &two_pages());
    let context = without_fonts();
    let refused = |result: Result<(), Failure>| {
        let Err(failure) = result else {
            panic!("the call ran without fonts");
        };
        assert_eq!(failure.kind, ErrorKind::NoFonts, "{failure}");
        assert!(failure.to_string().contains("no fonts"), "{failure}");
    };
    let first = PageRange::new(1, 1);
    for review in [false, true] {
        let request = read_request(&file, first, review);
        refused(read::execute(&request, &context, &mut Quiet).map(|_| ()));
    }
    let convert = ConvertRequest {
        file: file.clone(),
        to: OutputKind::Png,
        out: None,
        outdir: None,
        pages: first,
        dpi: None,
        region: None,
        markup_mode: MarkupArg::NoMarkup,
        overwrite: false,
    };
    refused(convert::execute(&convert, &context, &mut Quiet).map(|_| ()));
    let diff = DiffRequest {
        before: file.clone(),
        after: file.clone(),
        pages: None,
        dpi: NonZeroU32::MIN,
        max_regions: 1,
        outdir: None,
        overwrite: false,
    };
    refused(diff::execute(&diff, &context, &mut Quiet).map(|_| ()));
    let refresh = EditRequest {
        file,
        list: ListInput::Json(b"[]".to_vec()),
        out: None,
        dry_run: true,
        overwrite: false,
        author: None,
        track_changes: false,
        date: None,
        enable_track_revisions: false,
        refresh_fields: true,
    };
    refused(edit::execute(&refresh, &context, &mut Quiet).map(|_| ()));
}
