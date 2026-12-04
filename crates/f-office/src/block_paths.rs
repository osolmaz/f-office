//! The path of each text block (**Path**): where the element of the block lies in the main
//! document part, in the form that a patch operation and `foffice read --part` take.

use f_office_docx::patch::ElementPaths;
use f_office_opc::{Limits, Package};
use f_office_xml::Document as Xml;

use crate::{Error, TextBlock};

/// The path of the element of each block of `blocks` in the main document part of the DOCX
/// file `docx`, in the order of the blocks, such as `w:document/w:body/w:p[12]` or
/// `w:document/w:body/w:sdt/w:sdtContent/w:p`: the steps from the part's root element, each with
/// a prefix that the root element declares for the element's namespace, and with `[N]`, from 1
/// among the siblings of the same name, only where the parent holds more than one element of
/// that name.
/// `None` for a block without a source span, and for an element whose namespace the root
/// element declares no prefix for.
///
/// # Errors
///
/// When the package does not read or breaks a limit of `limits`, names no main document part,
/// or its main document part is not XML.
pub fn text_block_paths(
    docx: &[u8],
    blocks: &[TextBlock],
    limits: &Limits,
) -> Result<Vec<Option<String>>, Error> {
    if blocks.iter().all(|block| block.source.is_none()) {
        return Ok(vec![None; blocks.len()]);
    }
    let package = Package::open(docx, limits).map_err(Error::Package)?;
    let name = package.main_document().map_err(Error::Package)?;
    let part = package
        .read_part(&name)
        .map_err(Error::Package)?
        .ok_or_else(|| Error::Docx(f_office_docx::Error::MissingPart(name.clone())))?;
    let not_xml = |error| Error::Docx(f_office_docx::Error::Xml(error));
    let xml = Xml::parse(&part, &limits.xml).map_err(not_xml)?;
    let root = xml.root().map_err(not_xml)?;
    let mut paths = ElementPaths::new(&xml, root);
    Ok(blocks
        .iter()
        .map(|block| paths.path(&xml.steps_to(block.source.as_ref()?.start)?))
        .collect())
}

#[cfg(test)]
mod tests {
    use f_office_docx::testing::{self, WordParts as _};

    use super::text_block_paths;
    use crate::test_fonts::{CARLITO_RUN, carlito};
    use crate::{Document, Limits, Options};

    /// A paragraph of Carlito text.
    fn paragraph(text: &str) -> String {
        format!("<w:p><w:r>{CARLITO_RUN}<w:t>{text}</w:t></w:r></w:p>")
    }

    /// The address and the path of each text block of the DOCX file `docx`.
    fn paths(docx: &[u8]) -> Vec<(String, Option<String>)> {
        let document = Document::open(docx, &carlito(), &Options::base())
            .unwrap()
            .value;
        let blocks = document.text_blocks();
        let paths = text_block_paths(docx, blocks, &Limits::default()).unwrap();
        blocks
            .iter()
            .map(|block| block.address.to_string())
            .zip(paths)
            .collect()
    }

    #[test]
    fn gives_the_path_of_each_paragraph_and_table_of_the_body() {
        let cell = |text: &str| format!("<w:tc>{}</w:tc>", paragraph(text));
        let body = format!(
            r#"{}<w:sdt><w:sdtContent>{}</w:sdtContent></w:sdt><w:tbl><w:tblGrid><w:gridCol w:w="2000"/></w:tblGrid><w:tr>{}</w:tr><w:tr>{}</w:tr></w:tbl>{}"#,
            paragraph("first"),
            paragraph("in a content control"),
            cell("a"),
            cell("b"),
            paragraph("last"),
        );
        let docx = testing::docx(&body).plain_styles().zip().unwrap();
        let path = |text: &str| Some(text.to_owned());
        assert_eq!(
            paths(&docx),
            [
                ("p1".to_owned(), path("w:document/w:body/w:p[1]")),
                (
                    "p2".to_owned(),
                    path("w:document/w:body/w:sdt/w:sdtContent/w:p")
                ),
                ("t1".to_owned(), path("w:document/w:body/w:tbl")),
                (
                    "t1/r1/c1/p1".to_owned(),
                    path("w:document/w:body/w:tbl/w:tr[1]/w:tc/w:p")
                ),
                (
                    "t1/r2/c1/p1".to_owned(),
                    path("w:document/w:body/w:tbl/w:tr[2]/w:tc/w:p")
                ),
                ("p3".to_owned(), path("w:document/w:body/w:p[2]")),
            ]
        );
    }

    #[test]
    fn names_the_steps_with_the_prefixes_of_the_root_element() {
        // The root binds the default namespace, and the last paragraph names the same
        // namespace by a prefix of its own, which a path below the root cannot use.
        let document = format!(
            r#"<document xmlns="{0}"><body><p><r><t>default namespace</t></r></p><p/><x:p xmlns:x="{0}"/></body></document>"#,
            testing::MAIN,
        );
        let docx = testing::package(document).plain_styles().zip().unwrap();
        let got: Vec<Option<String>> = paths(&docx).into_iter().map(|(_, path)| path).collect();
        let path = |text: &str| Some(text.to_owned());
        assert_eq!(
            got,
            [
                path("document/body/p[1]"),
                path("document/body/p[2]"),
                path("document/body/p[3]")
            ]
        );
    }
}
