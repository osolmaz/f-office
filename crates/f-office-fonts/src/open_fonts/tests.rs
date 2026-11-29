//! Tests with Carlito, an open font with the metrics of Calibri, in the place of an open font.

use super::{FontFile, OpenFont, add_missing_of};
use crate::{FaceOrigin, FontDb};

const CARLITO: &[u8] = include_bytes!(concat!(
    env!(
        "F_OFFICE_UNIT_TEST_FONTS",
        "set F_OFFICE_UNIT_TEST_FONTS to the folder of the test fonts, which holds Carlito-Regular.ttf"
    ),
    "/Carlito-Regular.ttf"
));

/// A SHA-256 that the tests' description and file share; nothing checks it against the bytes.
const ZEROS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

const DESCRIPTION: &str = "format = 1\nfamily_name = \"Carlito\"\nversion = \"1.103\"\n\n\
    [[fonts]]\nfilename = \"Carlito-Regular.ttf\"\nsubfamily_name = \"Regular\"\n\
    full_name = \"Carlito\"\npost_script_name = \"Carlito\"\nweight = 400\n\
    style = \"normal\"\n\
    sha256 = \"0000000000000000000000000000000000000000000000000000000000000000\"\n\n\
    [[compatible_with]]\n\
    family_name = \"Calibri\"\nbasis = \"maker\"\nreference = \"test\"\n\
    subfamilies = { Regular = \"Regular\" }\n\n\
    [compatible_with.items]\n\"hmtx.advanceWidth\" = \"equal\"\n";

fn carlito() -> OpenFont {
    let file = FontFile::new("Carlito-Regular.ttf", CARLITO, ZEROS);
    OpenFont::new(DESCRIPTION, "1.103", vec![file])
}

#[test]
fn adds_an_open_font_that_the_database_lacks_as_built_in_faces() {
    let mut db = FontDb::new();
    let font = carlito();
    let added = add_missing_of(&mut db, vec![font.clone()]).unwrap();
    assert_eq!(added, [font]);
    let faces: Vec<_> = db.faces().map(|(id, _)| db.origin(id)).collect();
    assert_eq!(faces, [Some(FaceOrigin::BuiltIn)]);
    let described: Vec<_> = db.descriptions().iter().map(|d| &d.family_name).collect();
    assert_eq!(described, ["Carlito"]);
}

#[test]
fn leaves_out_an_open_font_whose_family_the_callers_fonts_hold() {
    let mut db = FontDb::new();
    db.add_font(CARLITO).unwrap();
    assert_eq!(add_missing_of(&mut db, vec![carlito()]).unwrap(), []);
    let described: Vec<_> = db.descriptions().iter().map(|d| &d.family_name).collect();
    assert_eq!(described, [] as [&String; 0]);
    let faces: Vec<_> = db.faces().map(|(id, _)| db.origin(id)).collect();
    assert_eq!(faces, [Some(FaceOrigin::Caller)]);
}

#[test]
fn stops_at_a_description_that_does_not_read() {
    let mut db = FontDb::new();
    let broken = OpenFont::new("format = ", "1.103", Vec::new());
    let error = add_missing_of(&mut db, vec![broken]).unwrap_err();
    assert!(
        error
            .to_string()
            .starts_with("an open font's description does not read")
    );
}

#[cfg(feature = "arimo-cf")]
#[test]
fn adds_the_four_faces_of_arimo_cf_to_a_database_without_them() {
    use crate::FamilyName;
    let mut db = FontDb::new();
    let added = super::add_missing(&mut db).unwrap();
    assert_ne!(added.len(), 0);
    let arimo_cf = FamilyName::new("Arimo CF");
    for (bold, italic) in [(false, false), (true, false), (false, true), (true, true)] {
        let id = db.query(&arimo_cf, bold, italic).unwrap();
        assert_eq!(db.origin(id), Some(FaceOrigin::BuiltIn));
    }
}
