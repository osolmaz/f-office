//! End-to-end Tier 1 & Tier 2 tests for tracked authoring, XSD package validation, algebraic
//! invariants (`AcceptAll == Direct`, `RejectAll == Original`, byte-exact untouched parts),
//! `Document::revisions()`, and JSON envelope parsing.

use std::collections::HashSet;

use f_office_docx::testing::{self, MAIN, WordParts as _};
use f_office_opc::{Limits, Package};
use f_office_units::Length;

use super::super::{
    At, EditError, EditFault, EditLimits, EditOptions, ListContext, Operation, PatchFault, Payload,
    Position, TrackChanges, Verb, list_schema, parse,
};
use super::{part, target, texts};
use crate::test_fonts::carlito;
use crate::{Document, Options, RevisionKind, Target, TextBlockKind};

fn open_doc(docx: &[u8]) -> Document {
    Document::open(docx, &carlito(), &Options::default())
        .unwrap()
        .value
}

fn blocks_of_win(docx: &[u8]) -> Vec<crate::TextBlock> {
    open_doc(docx).text_blocks().to_vec()
}

fn apply_with(docx: &[u8], operations: &[Operation], options: &EditOptions) -> Vec<u8> {
    let blocks = blocks_of_win(docx);
    super::super::apply(docx, &blocks, operations, Target::default(), options)
        .unwrap_or_else(|e| panic!("apply failed: {e}"))
        .value
        .docx
}

fn track(author: &str, enable_in_settings: bool) -> EditOptions {
    let mut tc = TrackChanges::new(author.to_owned());
    tc.date = Some("2026-12-07T10:00:00Z".to_owned());
    tc.enable_in_settings = enable_in_settings;
    let mut options = EditOptions::default();
    options.track_changes = Some(tc);
    options
}

fn replace_text(at: &str, old: &str, new: &str) -> Operation {
    let mut op = Operation::new(Verb::Replace);
    op.at = Some(target(at));
    op.text = Some(old.to_owned());
    op.payload = Some(Payload::Value(new.to_owned()));
    op
}

fn add_text(at: &str, anchor: &str, pos: Position, text: &str) -> Operation {
    let mut op = Operation::new(Verb::Add);
    op.at = Some(target(at));
    op.text = Some(anchor.to_owned());
    op.pos = Some(pos);
    op.payload = Some(Payload::Value(text.to_owned()));
    op
}

fn remove_text(at: &str, old: &str) -> Operation {
    let mut op = Operation::new(Verb::Remove);
    op.at = Some(target(at));
    op.text = Some(old.to_owned());
    op
}

fn accept_all() -> Operation {
    let mut op = Operation::new(Verb::Accept);
    op.at = Some(At::AllRevisions);
    op
}

fn reject_all() -> Operation {
    let mut op = Operation::new(Verb::Reject);
    op.at = Some(At::AllRevisions);
    op
}

fn accept_id(id: &str) -> Operation {
    let mut op = Operation::new(Verb::Accept);
    op.at = Some(At::Revision(id.to_owned()));
    op
}

fn reject_id(id: &str) -> Operation {
    let mut op = Operation::new(Verb::Reject);
    op.at = Some(At::Revision(id.to_owned()));
    op
}

const CONTENT_TYPES: &str = concat!(
    r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">"#,
    r#"<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>"#,
    r#"<Default Extension="xml" ContentType="application/xml"/>"#,
    "</Types>",
);

const CALIBRI_STYLES: &str = concat!(
    "<w:docDefaults><w:rPrDefault><w:rPr>",
    r#"<w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/>"#,
    r#"<w:sz w:val="22"/>"#,
    "</w:rPr></w:rPrDefault><w:pPrDefault/></w:docDefaults>",
);

/// Richer multi-paragraph + table document with an extra untouched custom part for byte-preservation
/// checks.
fn contract_docx() -> Vec<u8> {
    let body = concat!(
        "<w:p><w:r><w:t>Master Services Agreement between Alpha Corp and Beta LLC.</w:t></w:r></w:p>",
        "<w:p><w:r><w:t>Payment is due within 30 days of invoice receipt.</w:t></w:r></w:p>",
        "<w:tbl><w:tr><w:tc><w:p><w:r><w:t>Fee</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>1000 USD</w:t></w:r></w:p></w:tc></w:tr></w:tbl>",
        "<w:p><w:r><w:t>Governing law shall be the State of Delaware.</w:t></w:r></w:p>",
        "<w:p><w:r><w:t>Untouched confidentiality clause with exact bytes preserved.</w:t></w:r></w:p>",
    );
    testing::docx(body)
        .word_part("styles", "styles", "styles.xml", "styles", CALIBRI_STYLES)
        .part("[Content_Types].xml", CONTENT_TYPES)
        .part("word/custom-untouched.bin", b"EXACT-BYTES-0123456789")
        .zip()
        .unwrap()
}

fn assert_contains_all(haystack: &str, needles: &[&str]) {
    for needle in needles {
        assert!(
            haystack.contains(needle),
            "missing {needle:?} in: {haystack}"
        );
    }
}

fn assert_contains_none(haystack: &str, needles: &[&str]) {
    for needle in needles {
        assert!(
            !haystack.contains(needle),
            "unexpected {needle:?} in: {haystack}"
        );
    }
}

#[test]
fn xsd_package_check_passes_for_all_tracked_operations_and_settings() {
    let original = contract_docx();
    let orig_styles = part(&original, "word/styles.xml");
    let orig_custom = part(&original, "word/custom-untouched.bin");

    let mut add_para = Operation::new(Verb::Add);
    add_para.at = Some(target("p2"));
    add_para.pos = Some(Position::After);
    add_para.payload = Some(Payload::Value(
        "<w:p><w:r><w:t>Late fees accrue at 1.5% per month.</w:t></w:r></w:p>".to_owned(),
    ));

    let mut add_row = Operation::new(Verb::Add);
    add_row.at = Some(target("t1/r1"));
    add_row.pos = Some(Position::After);
    add_row.payload = Some(Payload::Value(
        "<w:tr><w:tc><w:p><w:r><w:t>Cap</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>50000 USD</w:t></w:r></w:p></w:tc></w:tr>".to_owned(),
    ));

    let round1 = apply_with(
        &original,
        &[
            replace_text("p2", "30 days", "60 calendar days"),
            add_text("p1", "Beta LLC", Position::After, " (the Parties)"),
            remove_text("p3", "the State of "),
            replace_text("t1/r1/c2/p1", "1000 USD", "2500 USD"),
            add_para,
            add_row,
        ],
        &track("Alice", true),
    );
    assert_eq!(part(&round1, "word/styles.xml"), orig_styles);
    assert_eq!(part(&round1, "word/custom-untouched.bin"), orig_custom);
    let settings = String::from_utf8(part(&round1, "word/settings.xml")).unwrap();
    assert_contains_all(&settings, &["<w:trackRevisions/>"]);
    let untouched = "<w:p><w:r><w:t>Untouched confidentiality clause with exact bytes preserved.</w:t></w:r></w:p>";
    assert_contains_all(
        &String::from_utf8(part(&round1, "word/document.xml")).unwrap(),
        &[untouched],
    );

    let round2 = apply_with(
        &round1,
        &[replace_text("p2", "calendar", "business")],
        &track("Bob", true),
    );
    let settings2 = String::from_utf8(part(&round2, "word/settings.xml")).unwrap();
    assert_eq!(
        settings2.matches("trackRevisions").count(),
        1,
        "{settings2}"
    );

    let round3 = apply_with(
        &round2,
        &[replace_text("p2", "60 business days", "45 days")],
        &track("Carol", false),
    );
    let accepted = apply_with(&round3, &[accept_all()], &EditOptions::default());
    let rejected = apply_with(&round3, &[reject_all()], &EditOptions::default());
    assert_eq!(
        texts(&blocks_of_win(&accepted)),
        texts(&blocks_of_win(&round3))
    );
    assert_eq!(
        texts(&blocks_of_win(&rejected)),
        texts(&blocks_of_win(&original))
    );
    assert_eq!(open_doc(&accepted).revisions(), []);
    assert_eq!(open_doc(&rejected).revisions(), []);
}

#[test]
fn xsd_package_check_passes_for_ppr_and_rpr_tracked_changes_and_existing_settings() {
    let body = r#"<w:p><w:pPr><w:jc w:val="left"/></w:pPr><w:r><w:rPr><w:b/></w:rPr><w:t>Bold heading</w:t></w:r></w:p>"#;
    let original = testing::docx(body)
        .plain_styles()
        .word_part(
            "settings",
            "settings",
            "settings.xml",
            "settings",
            r#"<w:zoom w:percent="100"/><w:defaultTabStop w:val="720"/>"#,
        )
        .zip()
        .unwrap();

    let mut ppr = Operation::new(Verb::Replace);
    ppr.at = Some(target("w:document/w:body/w:p[1]/w:pPr"));
    ppr.expect = Some(r#"<w:pPr><w:jc w:val="left"/></w:pPr>"#.to_owned());
    ppr.payload = Some(Payload::Value(
        r#"<w:pPr><w:jc w:val="center"/></w:pPr>"#.to_owned(),
    ));

    let mut rpr = Operation::new(Verb::Replace);
    rpr.at = Some(target("w:document/w:body/w:p[1]/w:r[1]/w:rPr"));
    rpr.expect = Some("<w:rPr><w:b/></w:rPr>".to_owned());
    rpr.payload = Some(Payload::Value("<w:rPr><w:i/></w:rPr>".to_owned()));

    let tracked = apply_with(&original, &[ppr, rpr], &track("Alice", true));
    let doc = open_doc(&tracked);
    let format_count = doc
        .revisions()
        .iter()
        .filter(|r| r.kind == RevisionKind::FormatChange)
        .count();
    assert_eq!(format_count, 2);

    let rejected = apply_with(&tracked, &[reject_all()], &EditOptions::default());
    let rej_xml = String::from_utf8(part(&rejected, "word/document.xml")).unwrap();
    assert_contains_all(&rej_xml, &[r#"w:val="left""#, "<w:b/>"]);
    assert_contains_none(&rej_xml, &["pPrChange", "rPrChange"]);

    let accepted = apply_with(&tracked, &[accept_all()], &EditOptions::default());
    let acc_xml = String::from_utf8(part(&accepted, "word/document.xml")).unwrap();
    assert_contains_all(&acc_xml, &[r#"w:val="center""#, "<w:i/>"]);
    assert_contains_none(&acc_xml, &["pPrChange", "rPrChange"]);
}

#[test]
fn document_revisions_reports_metadata_addresses_and_layout_boxes() {
    let original = contract_docx();
    let edited = apply_with(
        &original,
        &[
            replace_text("p2", "30 days", "45 days"),
            remove_text("p3", "Delaware"),
        ],
        &track("Alice", false),
    );
    let doc = open_doc(&edited);
    let revs = doc.revisions();
    assert_eq!(revs.len(), 3, "{revs:?}");

    let summary: Vec<_> = revs
        .iter()
        .map(|r| {
            (
                r.kind,
                r.author.as_str(),
                r.date.as_deref(),
                r.text.as_str(),
                r.address.as_ref().map(ToString::to_string),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            (
                RevisionKind::Delete,
                "Alice",
                Some("2026-12-07T10:00:00Z"),
                "30 days",
                Some("p2".to_owned()),
            ),
            (
                RevisionKind::Insert,
                "Alice",
                Some("2026-12-07T10:00:00Z"),
                "45 days",
                Some("p2".to_owned()),
            ),
            (
                RevisionKind::Delete,
                "Alice",
                Some("2026-12-07T10:00:00Z"),
                "Delaware",
                Some("p3".to_owned()),
            ),
        ]
    );
    assert_eq!(revs[0].boxes, []);
    let first_box = revs[1]
        .boxes
        .first()
        .expect("visible insertion has a PageBox");
    assert_eq!(first_box.page, 0);
    assert!(first_box.width > Length::ZERO && first_box.height > Length::ZERO);

    let partial = apply_with(
        &edited,
        &[accept_id(&revs[1].id), reject_id(&revs[2].id)],
        &EditOptions::default(),
    );
    let remaining = open_doc(&partial);
    let ids: Vec<&str> = remaining
        .revisions()
        .iter()
        .map(|r| r.id.as_str())
        .collect();
    assert_eq!(ids, [revs[0].id.as_str()]);
    assert_contains_all(&texts(&blocks_of_win(&partial))[4], &["Delaware"]);
}

/// Deterministic LCG so algebraic property tests cover 42 varied multi-round edit sequences
/// with zero external RNG dependencies and 100% reproducibility.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0
    }

    fn range(&mut self, upper: usize) -> usize {
        usize::try_from((self.next() >> 33) % (upper as u64)).unwrap_or(0)
    }
}

fn trial_fixture() -> Vec<u8> {
    let body = concat!(
        "<w:p><w:r><w:t>P1 alpha beta gamma end.</w:t></w:r></w:p>",
        "<w:p><w:r><w:t>P2 delta epsilon zeta end.</w:t></w:r></w:p>",
        "<w:tbl><w:tr><w:tc><w:p><w:r><w:t>Cell eta theta ok.</w:t></w:r></w:p></w:tc></w:tr></w:tbl>",
        "<w:p><w:r><w:t>P3 iota kappa end.</w:t></w:r></w:p>",
    );
    testing::docx(body)
        .word_part("styles", "styles", "styles.xml", "styles", CALIBRI_STYLES)
        .part("[Content_Types].xml", CONTENT_TYPES)
        .zip()
        .unwrap()
}

fn random_operation(
    rng: &mut Lcg,
    blocks: &[crate::TextBlock],
    trial: usize,
    round: usize,
) -> Option<Operation> {
    let para_addrs = ["p1", "p2", "t1/r1/c1/p1", "p3"];
    let replacements = [
        "north", "south", "east", "west", "prime", "final", "draft", "signed", "term", "clause",
    ];
    let addr_str = para_addrs[rng.range(para_addrs.len())];
    let block_text = blocks.iter().find_map(|b| {
        if b.address.to_string() != addr_str {
            return None;
        }
        match &b.kind {
            TextBlockKind::Paragraph { text, .. } => Some(text.as_str()),
            _ => None,
        }
    })?;
    let unique_words: Vec<&str> = block_text
        .split_whitespace()
        .filter(|w| block_text.matches(w).count() == 1 && w.len() >= 3)
        .collect();
    if unique_words.is_empty() {
        return None;
    }
    let word = unique_words[rng.range(unique_words.len())];
    let fresh = format!(
        "{}_{}_{}",
        replacements[rng.range(replacements.len())],
        trial,
        round
    );
    Some(match rng.range(4) {
        0 => replace_text(addr_str, word, &fresh),
        1 => add_text(addr_str, word, Position::After, &format!(" {fresh}")),
        2 => add_text(addr_str, word, Position::Before, &format!("{fresh} ")),
        _ => remove_text(addr_str, word),
    })
}

fn assert_unique_revision_ids(docx: &[u8], trial: usize) {
    let pkg = Package::open(docx, &Limits::default()).unwrap();
    let xml_bytes = pkg.part("word/document.xml").unwrap();
    let parsed =
        f_office_xml::Document::parse(xml_bytes, &f_office_xml::Limits::default()).unwrap();
    let mut ids = HashSet::new();
    let mut stack = vec![parsed.root().unwrap()];
    while let Some(node) = stack.pop() {
        if let Some(el) = parsed.element(node)
            && matches!(
                el.name.local,
                "ins" | "del" | "moveFrom" | "moveTo" | "pPrChange" | "rPrChange" | "trPrChange"
            )
            && let Some(id) = parsed.attribute(node, Some(MAIN), "id")
        {
            assert!(
                ids.insert(id.to_owned()),
                "trial {trial}: duplicate w:id={id:?}"
            );
        }
        for &child in parsed.children(node) {
            stack.push(child);
        }
    }
}

fn run_algebraic_trial(rng: &mut Lcg, trial: usize) {
    let authors = ["Alice", "Bob", "Carol"];
    let original = trial_fixture();
    let orig_styles = part(&original, "word/styles.xml");
    let orig_texts = texts(&blocks_of_win(&original));

    let mut tracked_doc = original.clone();
    let mut direct_doc = original;
    let rounds = 2 + rng.range(4);

    for round in 0..rounds {
        let author = authors[rng.range(authors.len())];
        let current_blocks = blocks_of_win(&tracked_doc);
        assert_eq!(texts(&current_blocks), texts(&blocks_of_win(&direct_doc)));
        if let Some(op) = random_operation(rng, &current_blocks, trial, round) {
            tracked_doc = apply_with(
                &tracked_doc,
                std::slice::from_ref(&op),
                &track(author, false),
            );
            direct_doc = apply_with(
                &direct_doc,
                std::slice::from_ref(&op),
                &EditOptions::default(),
            );
            assert_eq!(part(&tracked_doc, "word/styles.xml"), orig_styles);
        }
    }

    assert_trial_invariants(&tracked_doc, &direct_doc, &orig_texts, trial);
}

fn assert_trial_invariants(
    tracked_doc: &[u8],
    direct_doc: &[u8],
    orig_texts: &[String],
    trial: usize,
) {
    let accepted = apply_with(tracked_doc, &[accept_all()], &EditOptions::default());
    let rejected = apply_with(tracked_doc, &[reject_all()], &EditOptions::default());
    assert_eq!(
        texts(&blocks_of_win(&accepted)),
        texts(&blocks_of_win(direct_doc))
    );
    assert_eq!(texts(&blocks_of_win(&rejected)), orig_texts);
    let accepted_again = apply_with(&accepted, &[accept_all()], &EditOptions::default());
    assert_eq!(
        texts(&blocks_of_win(&accepted_again)),
        texts(&blocks_of_win(&accepted))
    );
    assert_eq!(open_doc(&accepted).revisions(), []);
    assert_eq!(open_doc(&rejected).revisions(), []);
    assert_unique_revision_ids(tracked_doc, trial);
}

#[test]
fn algebraic_property_accept_all_equals_direct_and_reject_all_equals_original() {
    let mut rng = Lcg(0xC0FF_EE20_2612_0700);
    for trial in 0..42 {
        run_algebraic_trial(&mut rng, trial);
    }
}

#[test]
fn json_envelope_parses_plain_and_tracked_lists() {
    let limits = EditLimits::default();
    let ctx = ListContext::default();

    let plain = parse(
        br#"[{"op":"accept","at":"revisions"},{"op":"reject","at":"revision:7"}]"#,
        &limits,
        &ctx,
    )
    .unwrap();
    assert!(plain.track_changes.is_none());
    assert_eq!(plain.operations.len(), 2);
    assert_eq!(
        (plain.operations[0].verb, &plain.operations[0].at),
        (Verb::Accept, &Some(At::AllRevisions))
    );
    assert_eq!(
        (plain.operations[1].verb, &plain.operations[1].at),
        (Verb::Reject, &Some(At::Revision("7".to_owned())))
    );

    let env = parse(
        br#"{"track_changes":{"author":"Alice","date":"2026-12-07T10:00:00Z","enable_in_settings":true},"edits":[{"op":"replace","at":"p1","text":"old","value":"new"}]}"#,
        &limits,
        &ctx,
    )
    .unwrap();
    let tc = env.track_changes.unwrap();
    assert_eq!(
        (
            tc.author.as_str(),
            tc.date.as_deref(),
            tc.enable_in_settings
        ),
        ("Alice", Some("2026-12-07T10:00:00Z"), true)
    );
    assert_eq!(env.operations.len(), 1);
}

#[test]
fn json_envelope_rejects_invalid_inputs_and_publishes_schema() {
    let limits = EditLimits::default();
    let ctx = ListContext::default();

    let blank_err = parse(
        br#"{"track_changes":{"author":"   "},"edits":[]}"#,
        &limits,
        &ctx,
    )
    .unwrap_err()
    .to_string();
    assert_contains_all(&blank_err, &["author"]);
    let bogus_err = parse(br#"{"edits":[],"bogus":1}"#, &limits, &ctx)
        .unwrap_err()
        .to_string();
    assert_contains_all(&bogus_err, &["bogus"]);

    let original = contract_docx();
    let mut bad = Operation::new(Verb::Accept);
    bad.at = Some(At::Revision("999".to_owned()));
    let EditError { edit, fault } = super::super::apply(
        &original,
        &blocks_of_win(&original),
        &[bad],
        Target::default(),
        &EditOptions::default(),
    )
    .unwrap_err();
    assert_eq!(
        (edit, fault),
        (
            Some(0),
            EditFault::Patch(PatchFault::NoRevision("999".to_owned()))
        )
    );

    let schema = list_schema().to_string();
    assert_contains_all(
        &schema,
        &[
            "\"oneOf\"",
            "\"track_changes\"",
            "\"enable_in_settings\"",
            "\"accept\"",
            "\"reject\"",
        ],
    );
}
