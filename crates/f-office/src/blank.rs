//! The blank document (**Blank document**): a new DOCX file of the parts that the DOCX crate
//! writes, zipped by the package writer.

pub use f_office_docx::blank::{BlankDocument, BlankError, PageSize};
use f_office_opc::{Limits, write_new_package};

/// A new DOCX file of the blank document `options`: one empty paragraph in one section of its
/// page and margins, with styles of 11 pt Arial text (`Normal`, `Title`, `Heading1` to
/// `Heading3`, `Caption`, `ListParagraph` and `TableGrid`), compatibility mode 15, a font table,
/// and a bullet list (`w:numId` 1) and a numbered list (`w:numId` 2). The same options always
/// give the same bytes.
///
/// # Errors
///
/// Returns [`BlankError::Margins`] when the margins are below zero or leave no room for text,
/// and [`BlankError::Write`] when the package cannot be written.
pub fn blank_document(options: &BlankDocument) -> Result<Vec<u8>, BlankError> {
    let parts = options.parts()?;
    let parts: Vec<(&str, &[u8])> = parts
        .iter()
        .map(|(name, text)| (*name, text.as_bytes()))
        .collect();
    write_new_package(&parts, &Limits::default()).map_err(BlankError::Write)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use f_office_opc::{Package, PartChange, write_package};
    use f_office_xml::Document as Xml;

    use super::{BlankDocument, BlankError, Limits, PageSize, blank_document};
    use crate::test_fonts::{CARLITO_RUN, carlito};
    use crate::{Document, Length, Options, TextBlockKind, TextStory, XmlLimits};

    /// The blank document of `options`, opened and laid out.
    fn opened(options: &BlankDocument) -> Document {
        let docx = blank_document(options).unwrap();
        Document::open(&docx, &carlito(), &Options::base())
            .unwrap()
            .value
    }

    /// Checks that the first page is `width` by `height` twips, to within the rounding of the
    /// target's PDF writer.
    #[track_caller]
    fn has_page(document: &Document, (width, height): (i64, i64)) {
        let size = document.page_size(0).unwrap();
        let near = |length: Length, twips: i64| {
            (length.units() - twips * Length::UNITS_PER_TWIP).abs() < Length::UNITS_PER_POINT
        };
        assert!(near(size.0, width) && near(size.1, height), "{size:?}");
    }

    #[test]
    fn opens_with_one_page_and_one_empty_paragraph() {
        let options = BlankDocument::default();
        let document = opened(&options);
        assert_eq!(document.page_count(), 1);
        has_page(&document, (11_906, 16_838));
        let blocks = document.text_blocks();
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].address.to_string(), "p1");
        assert_eq!(
            blocks[0].kind,
            TextBlockKind::Paragraph {
                style: None,
                text: String::new()
            }
        );
        assert_eq!(blank_document(&options), blank_document(&options));
    }

    #[test]
    fn has_no_finding_of_the_package_check_on_any_page() {
        for page in [PageSize::A4, PageSize::Letter] {
            for landscape in [false, true] {
                let mut options = BlankDocument::default();
                options.page = page;
                options.landscape = landscape;
                let docx = blank_document(&options).unwrap();
                for target in crate::Target::all() {
                    let limits = crate::Limits::default();
                    let findings = crate::package_check::check(&docx, target, &limits);
                    assert_eq!(findings.unwrap(), [], "{options:?} {target}");
                }
            }
        }
    }

    #[test]
    fn takes_the_page_its_side_and_its_margins() {
        let mut options = BlankDocument::default();
        options.page = PageSize::Letter;
        has_page(&opened(&options), (12_240, 15_840));
        options.landscape = true;
        has_page(&opened(&options), (15_840, 12_240));
        options.margins = "2.5cm".parse().unwrap();
        let docx = blank_document(&options).unwrap();
        let package = Package::open(&docx, &Limits::default()).unwrap();
        let document = String::from_utf8(package.part("word/document.xml").unwrap().to_vec());
        let document = document.unwrap();
        assert!(
            document.contains(r#"<w:pgSz w:w="15840" w:h="12240" w:orient="landscape"/>"#),
            "{document}"
        );
        assert!(
            document
                .contains(r#"<w:pgMar w:top="1417" w:right="1417" w:bottom="1417" w:left="1417""#),
            "{document}"
        );
        // The landscape Letter page is 8.5 in tall.
        for margins in ["-1in", "4.25in", "6in"] {
            options.margins = margins.parse().unwrap();
            assert_eq!(
                blank_document(&options),
                Err(BlankError::Margins),
                "{margins}"
            );
        }
        options.margins = "4.2in".parse().unwrap();
        assert!(blank_document(&options).is_ok());
    }

    #[test]
    fn has_the_styles_and_the_two_lists() {
        let docx = blank_document(&BlankDocument::default()).unwrap();
        let package = Package::open(&docx, &Limits::default()).unwrap();
        let styles = Xml::parse(
            package.part("word/styles.xml").unwrap(),
            &XmlLimits::default(),
        );
        let styles = styles.unwrap();
        let root = styles.root().unwrap();
        let ids: BTreeSet<&str> = styles
            .child_elements(root)
            .filter_map(|style| {
                styles.attribute(style, Some(f_office_docx::testing::MAIN), "styleId")
            })
            .collect();
        let expected = [
            "Caption",
            "DefaultParagraphFont",
            "Heading1",
            "Heading2",
            "Heading3",
            "ListParagraph",
            "NoList",
            "Normal",
            "TableGrid",
            "TableNormal",
            "Title",
        ];
        assert_eq!(ids, expected.into_iter().collect());
        // The test fonts hold Carlito alone, so the list items and their marks are in Carlito.
        let item = |list: u8, text: &str| {
            format!(
                r#"<w:p><w:pPr><w:pStyle w:val="ListParagraph"/><w:numPr><w:ilvl w:val="0"/><w:numId w:val="{list}"/></w:numPr>{CARLITO_RUN}</w:pPr><w:r>{CARLITO_RUN}<w:t>{text}</w:t></w:r></w:p>"#
            )
        };
        let lists = format!("{}{}", item(1, "Bullet"), item(2, "Number"));
        let body = String::from_utf8(package.part("word/document.xml").unwrap().to_vec());
        let body = body
            .unwrap()
            .replace("<w:body><w:p/>", &format!("<w:body>{lists}"));
        let changed = [PartChange::Replace {
            name: "word/document.xml",
            data: body.as_bytes(),
        }];
        let docx = write_package(&docx, &changed, &Limits::default()).unwrap();
        let document = Document::open(&docx, &carlito(), &Options::base())
            .unwrap()
            .value;
        let texts: Vec<String> = document
            .story_text(TextStory::Body)
            .into_iter()
            .map(|paragraph| paragraph.text)
            .collect();
        assert_eq!(texts, ["\u{2022}\tBullet", "1.\tNumber"]);
    }
}
