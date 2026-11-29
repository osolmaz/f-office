//! Carlito and small DOCX files for the tests.

use f_office_raster::Pixmap;

pub(crate) const CARLITO: &[u8] = include_bytes!(concat!(
    env!(
        "F_OFFICE_UNIT_TEST_FONTS",
        "set F_OFFICE_UNIT_TEST_FONTS to the folder of the test fonts, which holds Carlito-Regular.ttf"
    ),
    "/Carlito-Regular.ttf"
));

/// Two pages of 200 by 300 points, with a word in 24-point Calibri (drawn by Carlito) on each.
pub(crate) const TWO_PAGES: &str = r#"<w:p><w:pPr><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/><w:sz w:val="48"/></w:rPr></w:pPr><w:r><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri"/><w:sz w:val="48"/></w:rPr><w:t>One</w:t><w:br w:type="page"/><w:t>Two</w:t></w:r></w:p><w:sectPr><w:pgSz w:w="4000" w:h="6000"/><w:pgMar w:top="720" w:right="720" w:bottom="720" w:left="720"/></w:sectPr>"#;

/// Builds a DOCX package whose main document has `body` inside `w:body`.
pub(crate) fn docx(body: &str) -> Vec<u8> {
    f_office_docx::testing::docx(body).zip().unwrap()
}

/// Returns the number of pixels that are darker than middle gray in red.
pub(crate) fn ink(pixmap: &Pixmap) -> usize {
    let pixels = pixmap.data().as_chunks::<4>().0;
    pixels.iter().filter(|[red, ..]| *red < 128).count()
}
