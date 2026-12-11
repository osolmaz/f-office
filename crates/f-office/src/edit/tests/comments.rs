//! End-to-end Tier 1 & 2 tests for `Document::comments()` inspection, threaded comment JSON
//! edit lists, and JSON Schema coverage.

use f_office_docx::testing::{self, WordParts as _};

use super::super::{
    At, EditLimits, EditOptions, EntryFault, ListContext, ListError, Payload, TrackChanges, Verb,
    apply, list_schema, parse,
};
use crate::test_fonts::carlito;
use crate::{Document, Options, Target};

const STYLES: &str = r#"<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/><w:sz w:val="22"/></w:rPr></w:style>"#;

const CONTENT_TYPES: &str = r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/></Types>"#;

fn contract_docx(body: &str) -> Vec<u8> {
    testing::docx(body)
        .word_part("styles", "styles", "styles.xml", "styles", STYLES)
        .part("[Content_Types].xml", CONTENT_TYPES)
        .zip()
        .unwrap()
}

fn open_win(bytes: &[u8]) -> Document {
    let warned = Document::open(bytes, &carlito(), &Options::default()).unwrap();
    let unexpected: Vec<_> = warned
        .warnings
        .iter()
        .filter(|(w, _)| {
            !matches!(
                w,
                crate::Warning::Docx(f_office_docx::Warning::FontSubstituted { .. })
            )
        })
        .collect();
    assert!(
        unexpected.is_empty(),
        "unexpected default-target warnings: {unexpected:?}"
    );
    warned.value
}

fn apply_json(bytes: &[u8], json: &str, author: Option<&str>) -> Vec<u8> {
    let doc = open_win(bytes);
    let ctx = ListContext {
        author,
        date: None,
        read_file: &|_| Err("no files".to_owned()),
    };
    let parsed = parse(json.as_bytes(), &EditLimits::default(), &ctx).unwrap();
    let mut opts = EditOptions::default();
    opts.track_changes = parsed.track_changes;
    apply(
        bytes,
        doc.text_blocks(),
        &parsed.operations,
        Target::default(),
        &opts,
    )
    .unwrap()
    .value
    .docx
}

fn assert_root_comment(doc: &Document) {
    assert_eq!(doc.comments().len(), 1);
    let root = &doc.comments()[0];
    assert_eq!(
        (
            root.id.as_str(),
            root.parent_id.as_deref(),
            root.author.as_str(),
            root.initials.as_deref(),
            root.date.as_deref(),
            root.text.as_str(),
            root.resolved,
            root.anchor_address.as_ref().map(ToString::to_string),
            root.anchor_text.as_deref(),
        ),
        (
            "0",
            None,
            "Alice",
            Some("AL"),
            Some("2026-12-07T09:00:00Z"),
            "Request net 60.",
            false,
            Some("p1".to_owned()),
            Some("30 days"),
        )
    );
    assert_ne!(root.boxes.len(), 0);
}

fn assert_replied_and_resolved(doc: &Document) {
    assert_eq!(doc.comments().len(), 2);
    let reply = &doc.comments()[1];
    assert_eq!(
        (
            doc.comments()[0].resolved,
            reply.id.as_str(),
            reply.parent_id.as_deref(),
            reply.author.as_str(),
            reply.text.as_str(),
            reply.resolved,
            reply.anchor_text.as_deref(),
        ),
        (
            true,
            "1",
            Some("0"),
            "Bob",
            "Agreed, updated to 45 days.",
            false,
            Some("30 days"),
        )
    );
    assert_ne!(reply.boxes.len(), 0);
}

#[test]
fn document_comments_exposes_threads_resolved_state_and_page_boxes() {
    let base = contract_docx(
        "<w:p><w:r><w:t>Payment is due within 30 days of invoice.</w:t></w:r></w:p><w:p><w:r><w:t>Governing law is New York.</w:t></w:r></w:p>",
    );
    assert_eq!(open_win(&base).comments(), []);

    let step1 = apply_json(
        &base,
        r#"[
            {"op": "add", "at": "p1", "text": "30 days", "comment": {"author": "Alice", "initials": "AL", "date": "2026-12-07T09:00:00Z", "value": "Request net 60."}}
        ]"#,
        None,
    );
    assert_root_comment(&open_win(&step1));

    let step2 = apply_json(
        &step1,
        r#"[
            {"op": "add", "at": "comment:0", "comment": {"author": "Bob", "value": "Agreed, updated to 45 days."}},
            {"op": "replace", "at": "comment:0", "resolved": true}
        ]"#,
        None,
    );
    assert_replied_and_resolved(&open_win(&step2));

    let step3 = apply_json(&step2, r#"[{"op": "remove", "at": "comment:0"}]"#, None);
    assert_eq!(open_win(&step3).comments(), []);
}

#[test]
fn combined_tracked_changes_and_threaded_comments_roundtrip() {
    let base = contract_docx("<w:p><w:r><w:t>Liability is capped at $100,000.</w:t></w:r></w:p>");
    let round1 = apply_json(
        &base,
        r#"{
            "track_changes": {"author": "Buyer", "date": "2026-12-07T10:00:00Z", "enable_in_settings": true},
            "edits": [
                {"op": "replace", "at": "p1", "text": "$100,000", "value": "$500,000"},
                {"op": "add", "at": "p1", "comment": {"author": "Buyer", "value": "Higher cap needed."}}
            ]
        }"#,
        None,
    );
    let doc1 = open_win(&round1);
    assert_eq!(doc1.revisions().len(), 2);
    assert_eq!(doc1.comments().len(), 1);
    let cid = doc1.comments()[0].id.clone();

    let round2 = apply_json(
        &round1,
        &format!(
            r#"[
                {{"op": "add", "at": "comment:{cid}", "comment": {{"author": "Seller", "value": "Countering at $250,000."}}}},
                {{"op": "replace", "at": "comment:{cid}", "resolved": true}}
            ]"#
        ),
        None,
    );
    let doc2 = open_win(&round2);
    assert_eq!(doc2.revisions().len(), 2);
    assert_eq!(doc2.comments().len(), 2);
    assert!(doc2.comments()[0].resolved);
    assert_eq!(doc2.comments()[1].parent_id.as_deref(), Some(cid.as_str()));
    let _ = TrackChanges::new("ok".to_owned());
}

#[test]
fn json_parser_covers_comment_targets_and_resolved() {
    let ctx = ListContext {
        author: Some("Default"),
        date: None,
        read_file: &|_| Err("no files".to_owned()),
    };
    let parsed = parse(
        br#"[
            {"op": "add", "at": "comment:7", "comment": {"value": "Reply"}},
            {"op": "replace", "at": "comment:7", "resolved": true},
            {"op": "remove", "at": "comment:7"}
        ]"#,
        &EditLimits::default(),
        &ctx,
    )
    .unwrap();
    assert_eq!(parsed.operations[0].verb, Verb::Add);
    assert_eq!(parsed.operations[0].at, Some(At::Comment("7".to_owned())));
    assert_eq!(parsed.operations[1].verb, Verb::Replace);
    assert_eq!(parsed.operations[1].payload, Some(Payload::Resolved(true)));
    assert_eq!(parsed.operations[2].verb, Verb::Remove);
}

#[test]
fn json_schema_and_two_payload_check_cover_resolved() {
    let ctx = ListContext {
        author: Some("Default"),
        date: None,
        read_file: &|_| Err("no files".to_owned()),
    };
    let err = parse(
        br#"[{"op": "replace", "at": "comment:7", "resolved": true, "value": "x"}]"#,
        &EditLimits::default(),
        &ctx,
    )
    .unwrap_err();
    assert!(matches!(
        err,
        ListError::Entry {
            index: 0,
            fault: EntryFault::TwoPayloads
        }
    ));
    let schema = list_schema().to_string();
    assert!(schema.contains("\"resolved\""), "{schema}");
    assert!(schema.contains("comment:<id>"), "{schema}");
}
