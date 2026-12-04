//! Tests of run-on paragraphs: a paragraph that shows something and whose mark is hidden, and
//! the paragraph after it, lay out as one paragraph.

use f_office_units::Length;

use crate::layout::testing::{NORMAL, find, find_all, lay_out, p};

/// A run-on lead of the text `text` with the paragraph properties `props`, whose mark a style
/// separator hides.
fn lead(props: &str, text: &str) -> String {
    format!(
        r"<w:p><w:pPr>{props}<w:rPr><w:vanish/><w:specVanish/></w:rPr></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>"
    )
}

#[test]
fn the_paragraph_after_a_hidden_mark_goes_on_on_the_line_of_the_lead() {
    let both = r"<w:p><w:r><w:t>A</w:t></w:r><w:r><w:t>B</w:t></w:r></w:p>";
    for mode in [11, 14, 15] {
        let b = |body: &str| find(&lay_out(body, NORMAL, Some(mode)), 'B');
        assert_eq!(b(&[lead("", "A"), p("B")].concat()), b(both), "mode {mode}");
        // A mark that shows ends the paragraph, and the next one starts a line of its own.
        let shown = lay_out(&[p("A"), p("B")].concat(), NORMAL, Some(mode));
        assert!(find(&shown, 'B').2 > find(&shown, 'A').2, "mode {mode}");
        // Intermediate empty or hidden-only paragraphs with hidden marks do not break the run-on.
        let mid_empty = r"<w:p><w:pPr><w:rPr><w:vanish/></w:rPr></w:pPr></w:p>";
        let mid_hidden = r"<w:p><w:pPr><w:rPr><w:vanish/></w:rPr></w:pPr><w:r><w:rPr><w:vanish/></w:rPr><w:t>H</w:t></w:r></w:p>";
        assert_eq!(
            b(&[lead("", "A"), mid_empty.into(), mid_hidden.into(), p("B")].concat()),
            b(both),
            "mode {mode} across empty hidden marks"
        );
    }
}

#[test]
fn a_run_on_paragraph_takes_the_space_before_of_its_lead_and_its_own_line_spacing_and_space_after()
{
    let lead = lead(r#"<w:spacing w:before="200" w:after="400"/>"#, "A");
    let own = r#"<w:p><w:pPr><w:spacing w:before="600" w:after="100" w:line="480" w:lineRule="auto"/></w:pPr><w:r><w:t>B</w:t></w:r></w:p>"#;
    let whole = r#"<w:p><w:pPr><w:spacing w:before="200" w:after="100" w:line="480" w:lineRule="auto"/></w:pPr><w:r><w:t>A</w:t></w:r><w:r><w:t>B</w:t></w:r></w:p>"#;
    for mode in [14, 15] {
        let places = |body: &str| {
            let list = lay_out(body, NORMAL, Some(mode));
            (find(&list, 'B'), find(&list, 'C'))
        };
        assert_eq!(
            places(&[p("P"), lead.clone(), own.into(), p("C")].concat()),
            places(&[p("P"), whole.into(), p("C")].concat()),
            "mode {mode}"
        );
    }
}

#[test]
fn every_line_of_a_run_on_paragraph_takes_the_indent_of_its_lead_from_mode_15_and_only_the_first_before()
 {
    // The lead has a left indent of 720 twips, and the paragraph after it, with none, wraps.
    let words = "b ".repeat(200);
    let body = [
        lead(r#"<w:ind w:left="720"/>"#, "A"),
        format!(r#"<w:p><w:r><w:t xml:space="preserve"> {words}</w:t></w:r></w:p>"#),
    ]
    .concat();
    let starts = |mode: u32| {
        let list = lay_out(&body, NORMAL, Some(mode));
        let lead = find(&list, 'A');
        let later = find_all(&list, 'b')
            .into_iter()
            .filter(|glyph| glyph.0 == lead.0 && glyph.2 > lead.2)
            .map(|glyph| glyph.1)
            .min()
            .expect("a second line");
        (lead.1, later)
    };
    let indent = 720 * Length::UNITS_PER_TWIP;
    let (first, later) = starts(15);
    assert_eq!(later, first);
    for mode in [11, 14] {
        let (first, later) = starts(mode);
        assert_eq!(later, first - indent, "mode {mode}");
    }
}

#[test]
fn the_runs_of_a_run_on_lead_keep_the_run_properties_of_its_paragraph_style() {
    let styles = format!(
        r#"{NORMAL}<w:style w:type="paragraph" w:styleId="Big"><w:rPr><w:sz w:val="48"/></w:rPr></w:style>"#
    );
    let joined = [lead(r#"<w:pStyle w:val="Big"/>"#, "A"), p("B")].concat();
    let direct = r#"<w:p><w:r><w:rPr><w:sz w:val="48"/></w:rPr><w:t>A</w:t></w:r><w:r><w:t>B</w:t></w:r></w:p>"#;
    let b = |body: &str| find(&lay_out(body, &styles, Some(15)), 'B').1;
    assert_eq!(b(&joined), b(direct));
}

#[test]
fn paragraph_marks_inside_field_codes_collapse_code_only_paragraphs() {
    let single = [
        p("A"),
        r#"<w:p><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText> IF 1 = 1 "B" </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>B</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#.into(),
        p("C"),
    ]
    .concat();
    let multi = [
        p("A"),
        r#"<w:p><w:pPr><w:spacing w:before="200" w:after="240"/></w:pPr><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText> IF 1 = 1 "</w:instrText></w:r></w:p>"#.into(),
        r#"<w:p><w:r><w:br/></w:r><w:r><w:instrText>B" </w:instrText></w:r></w:p>"#.into(),
        r#"<w:p><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>B</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#.into(),
        p("C"),
    ]
    .concat();
    for mode in [12, 14, 15] {
        let single_out = lay_out(&single, NORMAL, Some(mode));
        let multi_out = lay_out(&multi, NORMAL, Some(mode));
        assert_eq!(find(&multi_out, 'B'), find(&single_out, 'B'), "mode {mode}");
        assert_eq!(find(&multi_out, 'C'), find(&single_out, 'C'), "mode {mode}");
    }
}

#[test]
fn visible_text_before_a_multiline_field_code_joins_with_following_indent() {
    let body = [
        p("A"),
        r#"<w:p><w:pPr><w:spacing w:before="300"/><w:ind w:left="720"/></w:pPr><w:r><w:t>H</w:t></w:r><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText> IF 1 = 1 "</w:instrText></w:r></w:p>"#.into(),
        r"<w:p><w:r><w:instrText>mid</w:instrText></w:r></w:p>".into(),
        r#"<w:p><w:pPr><w:ind w:left="0"/></w:pPr><w:r><w:instrText>W" </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>W</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#.into(),
    ]
    .concat();
    let expected = [
        p("A"),
        r#"<w:p><w:pPr><w:spacing w:before="300"/><w:ind w:left="0"/></w:pPr><w:r><w:t>H</w:t></w:r><w:r><w:t>W</w:t></w:r></w:p>"#.into(),
    ]
    .concat();
    let got = lay_out(&body, NORMAL, Some(15));
    let want = lay_out(&expected, NORMAL, Some(15));
    assert_eq!(find(&got, 'H'), find(&want, 'H'));
    assert_eq!(find(&got, 'W'), find(&want, 'W'));
}
