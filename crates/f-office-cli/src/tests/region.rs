//! Tests of `foffice convert --region`: the image of a part of one page.

use super::{ErrorKind, foffice, has, text, two_pages, write_docx};

#[test]
fn writes_the_image_of_a_region_of_one_page() {
    let dir = tempfile::tempdir().unwrap();
    let file = write_docx(dir.path(), "doc.docx", &two_pages());
    let outdir = dir.path().join("out");
    let ran = foffice(&[
        "convert",
        text(&file),
        "--to",
        "png",
        "--pages",
        "1",
        "--region",
        "72,72,144,36",
        "--dpi",
        "144",
        "--outdir",
        text(&outdir),
        "--format",
        "agent",
    ]);
    assert_eq!(ran.code, 0, "{}", ran.stderr);
    let image = outdir.join("doc-1.png");
    assert_eq!(ran.stdout, format!("path\tpage\n{}\t1\n", image.display()));
    let png = std::fs::read(&image).unwrap();
    let decoder = png::Decoder::new(std::io::Cursor::new(png));
    let info = decoder.read_info().unwrap();
    assert_eq!((info.info().width, info.info().height), (288, 72));
}

#[test]
fn refuses_a_region_of_several_files_or_without_four_numbers() {
    let dir = tempfile::tempdir().unwrap();
    let file = write_docx(dir.path(), "doc.docx", &two_pages());
    let other = write_docx(dir.path(), "other.docx", &two_pages());
    let outdir = dir.path().join("out");
    let two = foffice(&[
        "convert",
        text(&file),
        text(&other),
        "--to",
        "png",
        "--pages",
        "1",
        "--region",
        "0,0,10,10",
        "--outdir",
        text(&outdir),
    ]);
    assert_eq!(two.code, ErrorKind::Usage.code());
    has(&two.stderr, "--region is a part of one page of one file");
    let three = foffice(&[
        "convert",
        text(&file),
        "--to",
        "png",
        "--pages",
        "1",
        "--region",
        "1,2,3",
    ]);
    assert_eq!(three.code, ErrorKind::Usage.code());
    has(&three.stderr, "`1,2,3` is not a region");
    assert!(!outdir.exists());
}
