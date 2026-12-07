//! Tier 1 & 2 tests for `MarkupMode::{NoMarkup, SimpleMarkup, AllMarkup, Original}` rendering
//! and deterministic `f_office::redline(v1, v2)` algebraic duality & OOXML invariants.

use f_office_docx::package_check::{PackageCheck, Severity};
use f_office_docx::testing::{self, WordParts as _};
use f_office_opc::{Limits, Package};
use f_office_paint::{Item, Rgb};

use super::redline;
use crate::edit::{At, EditLimits, EditOptions, Operation, TrackChanges, Verb, apply};
use crate::test_fonts::carlito;
use crate::{Document, MarkupMode, Options, RevisionKind, Target, TextBlockKind};

const BALLOON_STYLE: &str = concat!(
    r#"<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/><w:sz w:val="22"/></w:rPr></w:style>"#,
    r#"<w:style w:type="paragraph" w:styleId="BalloonText"><w:name w:val="Balloon Text"/><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/><w:sz w:val="16"/></w:rPr></w:style>"#,
);

fn make_docx(body: &str) -> Vec<u8> {
    make_docx_with_comments(body, None)
}

fn make_docx_with_comments(body: &str, comments: Option<&str>) -> Vec<u8> {
    let mut b =
        testing::docx(body).word_part("styles", "styles", "styles.xml", "styles", BALLOON_STYLE);
    if let Some(c) = comments {
        b = b.word_part("comments", "comments", "comments.xml", "comments", c);
    }
    let ct = concat!(
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">"#,
        r#"<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>"#,
        r#"<Default Extension="xml" ContentType="application/xml"/>"#,
        r#"<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>"#,
        r#"<Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>"#,
        r#"</Types>"#,
    );
    b.part("[Content_Types].xml", ct).zip().unwrap()
}

fn p(text: &str) -> String {
    format!(r#"<w:p><w:r><w:t xml:space="preserve">{text}</w:t></w:r></w:p>"#)
}

fn open_mode(bytes: &[u8], mode: MarkupMode) -> Document {
    let opts = Options {
        markup_mode: mode,
        ..Options::default()
    };
    Document::open(bytes, &carlito(), &opts).unwrap().value
}

fn block_texts(doc: &Document) -> Vec<String> {
    doc.text_blocks()
        .iter()
        .filter_map(|b| match &b.kind {
            TextBlockKind::Paragraph { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn page_glyph_text(doc: &Document) -> String {
    doc.pages()
        .iter()
        .flat_map(f_office_paint::Page::items)
        .filter_map(|item| match item {
            Item::Glyphs(run) => Some(run.text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("")
}

fn has_black_change_bar(doc: &Document) -> bool {
    doc.pages().iter().any(|page| {
        page.items().iter().any(|item| {
            matches!(
                item,
                Item::Rect(r) if r.color == Rgb::BLACK && r.width.units() > 0 && r.height > r.width
            )
        })
    })
}

fn has_pale_blue_highlight(doc: &Document) -> bool {
    doc.pages().iter().any(|page| {
        page.items().iter().any(|item| {
            matches!(
                item,
                Item::Rect(r) if r.color == Rgb { r: 213, g: 237, b: 255 }
            )
        })
    })
}

fn apply_review(bytes: &[u8], verb: Verb) -> Vec<u8> {
    let doc = open_mode(bytes, MarkupMode::NoMarkup);
    let mut op = Operation::new(verb);
    op.at = Some(At::AllRevisions);
    apply(
        bytes,
        doc.text_blocks(),
        &[op],
        Target::default(),
        &EditOptions::default(),
    )
    .unwrap()
    .value
    .docx
}

fn assert_package_valid(bytes: &[u8]) {
    let findings = PackageCheck::of(Target::default())
        .unwrap()
        .check(bytes, &Limits::default())
        .unwrap();
    let errors: Vec<_> = findings
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .collect();
    assert_eq!(errors.len(), 0, "PackageCheck errors: {errors:#?}");
}

fn assert_no_and_simple_markup(bytes: &[u8]) {
    let no_markup = open_mode(bytes, MarkupMode::NoMarkup);
    assert_eq!(
        block_texts(&no_markup),
        [
            "Payment due in 45 days.",
            "Inserted clause.",
            "Unchanged footer."
        ]
    );
    assert!(!has_black_change_bar(&no_markup) && !has_pale_blue_highlight(&no_markup));

    let simple = open_mode(bytes, MarkupMode::SimpleMarkup);
    assert_eq!(block_texts(&simple), block_texts(&no_markup));
    assert!(has_black_change_bar(&simple) && !has_pale_blue_highlight(&simple));
}

fn assert_all_and_original_markup(bytes: &[u8]) {
    let all = open_mode(bytes, MarkupMode::AllMarkup);
    let all_text = page_glyph_text(&all);
    assert!(
        all_text.contains("30") && all_text.contains("45") && all_text.contains("Commented [BC1]")
    );
    assert!(has_black_change_bar(&all) && has_pale_blue_highlight(&all));
    let del_rev = all
        .revisions()
        .iter()
        .find(|r| r.kind == RevisionKind::Delete)
        .unwrap();
    assert_ne!(del_rev.boxes.len(), 0);

    let original = open_mode(bytes, MarkupMode::Original);
    assert_eq!(
        block_texts(&original),
        ["Payment due in 30 days.", "Unchanged footer."]
    );
    assert!(!has_black_change_bar(&original));
    let rejected_bytes = apply_review(bytes, Verb::Reject);
    let rejected = open_mode(&rejected_bytes, MarkupMode::NoMarkup);
    assert_eq!(block_texts(&original), block_texts(&rejected));
}

#[test]
fn markup_modes_render_distinct_display_lists_and_original_matches_reject_all() {
    let body = concat!(
        r#"<w:p><w:r><w:t xml:space="preserve">Payment due in </w:t></w:r>"#,
        r#"<w:del w:id="1" w:author="Alice"><w:r><w:delText>30</w:delText></w:r></w:del>"#,
        r#"<w:ins w:id="2" w:author="Alice"><w:commentRangeStart w:id="10"/><w:r><w:t>45</w:t></w:r><w:commentRangeEnd w:id="10"/><w:r><w:commentReference w:id="10"/></w:r></w:ins>"#,
        r#"<w:r><w:t xml:space="preserve"> days.</w:t></w:r></w:p>"#,
        r#"<w:p><w:pPr><w:rPr><w:ins w:id="3" w:author="Alice"/></w:rPr></w:pPr><w:ins w:id="4" w:author="Alice"><w:r><w:t>Inserted clause.</w:t></w:r></w:ins></w:p>"#,
        r#"<w:p><w:r><w:t>Unchanged footer.</w:t></w:r></w:p>"#,
    );
    let comments = r#"<w:comment w:id="10" w:author="Bob" w:initials="BC"><w:p><w:r><w:t>Confirm net 45.</w:t></w:r></w:p></w:comment>"#;
    let bytes = make_docx_with_comments(body, Some(comments));
    assert_no_and_simple_markup(&bytes);
    assert_all_and_original_markup(&bytes);
}

#[test]
fn redline_identical_documents_returns_original_bytes_unchanged() {
    let v1 = make_docx(&format!(
        "{}{}",
        p("Clause 1: Net 30."),
        p("Clause 2: Delaware.")
    ));
    let track = TrackChanges::new("Reviewer".to_owned());
    let out = redline(&v1, &v1, &track, EditLimits::default())
        .unwrap()
        .value;
    assert_eq!(out.docx, v1);
    assert_eq!(open_mode(&out.docx, MarkupMode::NoMarkup).revisions(), []);
}

fn assert_redline_duality(v1: &[u8], v2: &[u8], track: &TrackChanges) -> Vec<u8> {
    let edited = redline(v1, v2, track, EditLimits::default()).unwrap().value;
    assert_package_valid(&edited.docx);

    let orig_styles = Package::open(v1, &Limits::default())
        .unwrap()
        .part("word/styles.xml")
        .unwrap()
        .to_vec();
    let redlined_styles = Package::open(&edited.docx, &Limits::default())
        .unwrap()
        .part("word/styles.xml")
        .unwrap()
        .to_vec();
    assert_eq!(redlined_styles, orig_styles);

    let accepted = apply_review(&edited.docx, Verb::Accept);
    let rejected = apply_review(&edited.docx, Verb::Reject);
    assert_package_valid(&accepted);
    assert_package_valid(&rejected);

    let expected_v1 = block_texts(&open_mode(v1, MarkupMode::NoMarkup));
    let expected_v2 = block_texts(&open_mode(v2, MarkupMode::NoMarkup));
    assert_eq!(
        block_texts(&open_mode(&accepted, MarkupMode::NoMarkup)),
        expected_v2
    );
    assert_eq!(
        block_texts(&open_mode(&rejected, MarkupMode::NoMarkup)),
        expected_v1
    );
    assert_eq!(
        block_texts(&open_mode(&edited.docx, MarkupMode::Original)),
        expected_v1
    );
    edited.docx
}

#[test]
fn redline_word_level_granularity_and_duality_on_legal_clauses() {
    let v1 = make_docx(&format!(
        "{}{}{}{}",
        p("MASTER SERVICES AGREEMENT"),
        p("Payment is due within 30 days of invoice receipt."),
        p("Repeat term: 30 days here and 30 days there."),
        p("Governing law is Delaware.")
    ));
    let v2 = make_docx(&format!(
        "{}{}{}{}{}",
        p("MASTER SERVICES AGREEMENT"),
        p("Payment is due within 45 business days of invoice receipt."),
        p("Repeat term: 60 days here and 30 days there."),
        p("New Confidentiality &amp; IP clause &lt;strict&gt;."),
        p("Governing law is New York.")
    ));
    let mut track = TrackChanges::new("Counsel".to_owned());
    track.date = Some("2026-12-07T12:00:00Z".to_owned());
    track.enable_in_settings = true;

    let redlined = assert_redline_duality(&v1, &v2, &track);
    let doc = open_mode(&redlined, MarkupMode::NoMarkup);
    // Word-level granularity: "30" -> "45 business", NOT rewriting the entire sentence.
    assert!(
        doc.revisions()
            .iter()
            .any(|r| r.kind == RevisionKind::Delete && r.text == "30")
    );
    assert!(
        doc.revisions()
            .iter()
            .any(|r| r.kind == RevisionKind::Insert && r.text == "45 business")
    );
}

#[test]
fn redline_handles_tables_deletions_start_inserts_and_full_replacement() {
    let tbl_v1 = concat!(
        r#"<w:tbl><w:tblPr/><w:tblGrid><w:gridCol w:w="3000"/><w:gridCol w:w="3000"/></w:tblGrid>"#,
        r#"<w:tr><w:tc><w:p><w:r><w:t>Fee</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>$10,000</w:t></w:r></w:p></w:tc></w:tr>"#,
        r#"<w:tr><w:tc><w:p><w:r><w:t>Term</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>12 months</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#,
    );
    let tbl_v2 = concat!(
        r#"<w:tbl><w:tblPr/><w:tblGrid><w:gridCol w:w="3000"/><w:gridCol w:w="3000"/></w:tblGrid>"#,
        r#"<w:tr><w:tc><w:p><w:r><w:t>Fee</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>$12,500</w:t></w:r></w:p></w:tc></w:tr>"#,
        r#"<w:tr><w:tc><w:p><w:r><w:t>Term</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>24 months</w:t></w:r></w:p></w:tc></w:tr>"#,
        r#"<w:tr><w:tc><w:p><w:r><w:t>Cap</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>$500,000</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#,
    );
    let v1 = make_docx(&format!("{}{tbl_v1}{}", p("Removed intro."), p("Keep me.")));
    let v2 = make_docx(&format!(
        "{}{tbl_v2}{}",
        p("Brand new preamble."),
        p("Keep me.")
    ));
    let track = TrackChanges::new("Alice".to_owned());
    assert_redline_duality(&v1, &v2, &track);

    // Completely unrelated single-paragraph document replacement (no overlap on anchor).
    let single_v1 = make_docx(&p("Alpha beta gamma."));
    let single_v2 = make_docx(&p("Zeta omega sigma."));
    assert_redline_duality(&single_v1, &single_v2, &track);
}

#[test]
#[ignore = "writes fixture DOCX files when F_OFFICE_REDLINE_OUT is set"]
fn export_redline_fixture() {
    let dir = std::path::PathBuf::from(std::env::var("F_OFFICE_REDLINE_OUT").unwrap());
    std::fs::create_dir_all(&dir).unwrap();
    let tbl_v1 = concat!(
        r#"<w:tbl><w:tblPr/><w:tblGrid><w:gridCol w:w="4500"/><w:gridCol w:w="4500"/></w:tblGrid>"#,
        r#"<w:tr><w:tc><w:p><w:r><w:t>Monthly Retainer</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>10000 USD</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#,
    );
    let tbl_v2 = concat!(
        r#"<w:tbl><w:tblPr/><w:tblGrid><w:gridCol w:w="4500"/><w:gridCol w:w="4500"/></w:tblGrid>"#,
        r#"<w:tr><w:tc><w:p><w:r><w:t>Monthly Retainer</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>12500 USD</w:t></w:r></w:p></w:tc></w:tr>"#,
        r#"<w:tr><w:tc><w:p><w:r><w:t>Liability Cap</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>250000 USD</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#,
    );
    let v1 = make_docx(&format!(
        "{}{}{tbl_v1}{}",
        p("MASTER SERVICES AGREEMENT"),
        p("Payment is due within 30 days of invoice receipt."),
        p("Governing law shall be the State of Delaware."),
    ));
    let v2 = make_docx(&format!(
        "{}{}{}{tbl_v2}{}",
        p("MASTER SERVICES AGREEMENT"),
        p("Payment is due within 45 business days of invoice receipt."),
        p("Late amounts accrue interest at 1.0% monthly."),
        p("Governing law shall be the State of New York."),
    ));
    let mut track = TrackChanges::new("Alice Counsel".to_owned());
    track.date = Some("2026-12-07T09:00:00Z".to_owned());
    track.enable_in_settings = true;
    let redlined = assert_redline_duality(&v1, &v2, &track);
    let accepted = apply_review(&redlined, Verb::Accept);
    let rejected = apply_review(&redlined, Verb::Reject);
    for (name, data) in [
        ("v1.docx", &v1),
        ("v2.docx", &v2),
        ("redlined.docx", &redlined),
        ("accepted.docx", &accepted),
        ("rejected.docx", &rejected),
    ] {
        std::fs::write(dir.join(name), data).unwrap();
    }
}

#[test]
fn redline_preserves_styles_tabs_breaks_fields_and_table_grid() {
    let styled_p = concat!(
        r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr>"#,
        r#"<w:r><w:rPr><w:b/></w:rPr><w:t>Section</w:t><w:tab/><w:t>One</w:t><w:br/><w:t>Page </w:t></w:r>"#,
        r#"<w:fldSimple w:instr=" PAGE "><w:r><w:t>1</w:t></w:r></w:fldSimple></w:p>"#,
    );
    let new_tbl = concat!(
        r#"<w:tbl><w:tblPr><w:tblW w:w="9000" w:type="dxa"/></w:tblPr>"#,
        r#"<w:tblGrid><w:gridCol w:w="4500"/><w:gridCol w:w="4500"/></w:tblGrid>"#,
        r#"<w:tr><w:tc><w:p><w:r><w:t>Item</w:t></w:r></w:p></w:tc>"#,
        r#"<w:tc><w:p><w:r><w:t>Amount</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#,
    );
    let v1 = make_docx(&format!("{}{}", p("Intro clause."), p("Closing clause.")));
    let v2 = make_docx(&format!(
        "{}{styled_p}{new_tbl}{}",
        p("Intro clause."),
        p("Closing clause.")
    ));

    let track = TrackChanges::new("Counsel".to_owned());
    let redlined = assert_redline_duality(&v1, &v2, &track);
    let accepted = apply_review(&redlined, Verb::Accept);
    let rejected = apply_review(&redlined, Verb::Reject);

    let acc_pkg = Package::open(&accepted, &Limits::default()).unwrap();
    let acc_xml = std::str::from_utf8(acc_pkg.part("word/document.xml").unwrap()).unwrap();
    for expected in [
        r#"<w:pStyle w:val="Heading1"/>"#,
        "<w:b/>",
        "<w:tab/>",
        "<w:br/>",
        r#"<w:fldSimple w:instr=" PAGE ">"#,
        r#"<w:tblGrid><w:gridCol w:w="4500"/><w:gridCol w:w="4500"/></w:tblGrid>"#,
    ] {
        assert!(acc_xml.contains(expected), "missing {expected}");
    }
    assert!(!acc_xml.contains("{PAGE}") && !acc_xml.contains("{PICTURE}"));

    let rej_pkg = Package::open(&rejected, &Limits::default()).unwrap();
    let rej_xml = std::str::from_utf8(rej_pkg.part("word/document.xml").unwrap()).unwrap();
    assert!(!rej_xml.contains("<w:tbl>") && !rej_xml.contains("Heading1"));
}

#[test]
fn redline_empty_paragraph_and_non_standard_prefix_boundaries() {
    // Empty old paragraph diffed against a new styled paragraph with tab & break.
    let v1 = make_docx("<w:p/>");
    let v2 = make_docx(concat!(
        r#"<w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr>"#,
        r#"<w:r><w:rPr><w:b/></w:rPr><w:t>Line A</w:t><w:tab/><w:t>Col B</w:t><w:br/><w:t>Line 2</w:t></w:r></w:p>"#,
    ));
    let track = TrackChanges::new("Counsel".to_owned());
    let redlined = assert_redline_duality(&v1, &v2, &track);
    let accepted = apply_review(&redlined, Verb::Accept);
    let acc_pkg = Package::open(&accepted, &Limits::default()).unwrap();
    let acc_xml = std::str::from_utf8(acc_pkg.part("word/document.xml").unwrap()).unwrap();
    assert!(acc_xml.contains("<w:tab/>") && acc_xml.contains("<w:br/>"));
    assert!(acc_xml.contains(r#"<w:pStyle w:val="Heading1"/>"#));

    // Non-standard WordprocessingML prefix (`word:` instead of `w:`) with a field boundary.
    let w_ns = super::W_NS;
    let doc_v1 = format!(
        r#"<word:document xmlns:word="{w_ns}"><word:body><word:p><word:r><word:t>See </word:t></word:r><word:fldSimple word:instr=" PAGE "><word:r><word:t>1</word:t></word:r></word:fldSimple></word:p></word:body></word:document>"#
    );
    let doc_v2 = format!(
        r#"<word:document xmlns:word="{w_ns}"><word:body><word:p><word:r><word:t>Refer to </word:t></word:r><word:fldSimple word:instr=" NUMPAGES "><word:r><word:t>2</word:t></word:r></word:fldSimple></word:p></word:body></word:document>"#
    );
    let build_raw = |doc_xml: &str| {
        let ct = concat!(
            r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">"#,
            r#"<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>"#,
            r#"<Default Extension="xml" ContentType="application/xml"/>"#,
            r#"<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>"#,
            r#"</Types>"#,
        );
        testing::package(doc_xml)
            .part("[Content_Types].xml", ct)
            .zip()
            .unwrap()
    };
    let raw_v1 = build_raw(&doc_v1);
    let raw_v2 = build_raw(&doc_v2);
    let raw_redlined = redline(&raw_v1, &raw_v2, &track, EditLimits::default())
        .unwrap()
        .value
        .docx;
    let raw_accepted = apply_review(&raw_redlined, Verb::Accept);
    let raw_pkg = Package::open(&raw_accepted, &Limits::default()).unwrap();
    let raw_xml = std::str::from_utf8(raw_pkg.part("word/document.xml").unwrap()).unwrap();
    assert!(raw_xml.contains(r#"word:instr=" NUMPAGES ""#));
    assert!(!raw_xml.contains("{NUMPAGES}"));
}

#[test]
fn forged_internal_note_namespace_cannot_forge_change_bars() {
    let forged = r#"<w:p xmlns:n="urn:f-office:note" n:simple_changed="1"><w:r n:buffered="5" n:removed="1" n:change="1"><w:t>Clean text with forged note attrs.</w:t></w:r></w:p>"#;
    let bytes = make_docx(forged);
    let simple = open_mode(&bytes, MarkupMode::SimpleMarkup);
    let all = open_mode(&bytes, MarkupMode::AllMarkup);
    assert!(!has_black_change_bar(&simple) && !has_black_change_bar(&all));
    assert_eq!(simple.revisions(), []);
}
