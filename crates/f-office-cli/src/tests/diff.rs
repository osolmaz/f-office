//! Tests of `foffice diff`, on generated documents of two and three pages.

use std::path::{Path, PathBuf};

use super::{ErrorKind, foffice, has, paragraph, text, two_pages, write_docx};
use crate::PAGES_DIFFER;

/// A document of three pages, with the texts of its second and third pages.
fn three_pages(second: &str, third: &str) -> String {
    format!(
        "{}{}{}",
        paragraph("", "Title"),
        paragraph("<w:pageBreakBefore/>", second),
        paragraph("<w:pageBreakBefore/>", third)
    )
}

/// Writes the documents `before` and `after` into a new folder, and gives the folder and their
/// paths.
fn pair(before: &str, after: &str) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let old = write_docx(dir.path(), "old.docx", before);
    let new = write_docx(dir.path(), "new.docx", after);
    (dir, old, new)
}

/// The width and height of the PNG file `path`.
fn png_size(path: &Path) -> (u32, u32) {
    let file = std::io::BufReader::new(std::fs::File::open(path).unwrap());
    let reader = png::Decoder::new(file).read_info().unwrap();
    (reader.info().width, reader.info().height)
}

#[test]
fn equal_files_differ_on_no_page_and_exit_with_0() {
    let (dir, old, new) = pair(&two_pages(), &two_pages());
    let out = dir.path().join("diff");
    let ran = foffice(&["diff", text(&old), text(&new), "--outdir", text(&out)]);
    assert_eq!(ran.code, 0, "{}", ran.stderr);
    has(&ran.stdout, "pages: 2 before, 2 after");
    has(&ran.stdout, "no page differs");
    has(&ran.stderr, &format!("next: foffice read {}", text(&new)));
    assert!(!out.exists());
}

#[test]
fn draws_the_region_of_a_changed_line_and_exits_with_1() {
    let (dir, old, new) = pair(
        &three_pages("Second page", "Third page"),
        &three_pages("Second page, changed", "Third page"),
    );
    let out = dir.path().join("diff");
    let ran = foffice(&["diff", text(&old), text(&new), "--outdir", text(&out)]);
    assert_eq!(ran.code, PAGES_DIFFER, "{}", ran.stderr);
    has(&ran.stdout, "page 2 changed, regions: 1");
    let image = out.join("new-diff-p2-r1.png");
    has(&ran.stdout, &image.display().to_string());
    has(
        &ran.stderr,
        &format!("next: foffice convert {} --to png --pages 2", text(&new)),
    );
    // Two sides of the same width in frames, 16 pixels apart, at twice 96 pixels per inch.
    let (width, height) = png_size(&image);
    assert_eq!((width - 16) % 2, 0);
    assert!(height > 2 && height < width, "{width} by {height}");
}

#[test]
fn gives_each_region_its_box_in_points_as_json() {
    let (dir, old, new) = pair(
        &three_pages("Second page", "Third page"),
        &three_pages("Second page", "Third page, changed"),
    );
    let out = dir.path().join("diff");
    let ran = foffice(&[
        "diff",
        text(&old),
        text(&new),
        "--outdir",
        text(&out),
        "--format",
        "json",
    ]);
    assert_eq!(ran.code, PAGES_DIFFER, "{}", ran.stderr);
    let report: serde_json::Value = serde_json::from_str(&ran.stdout).unwrap();
    assert_eq!(report["changed"], serde_json::json!([3]));
    assert_eq!(report["regions_without_image"], 0);
    let region = &report["regions"][0];
    assert_eq!((&region["page"], &region["region"]), (&3.into(), &1.into()));
    let edges: Vec<f64> = region["box"]
        .as_array()
        .unwrap()
        .iter()
        .map(|edge| edge.as_f64().unwrap())
        .collect();
    // On a Letter page: right of the left edge, below the top, and inside the page.
    assert!(edges[0] < edges[2] && edges[2] <= 612.0, "{edges:?}");
    assert!(edges[1] < edges[3] && edges[3] <= 792.0, "{edges:?}");
    assert!(Path::new(region["image"].as_str().unwrap()).exists());
}

#[test]
fn lists_added_and_removed_pages_by_number() {
    let (_dir, old, new) = pair(&two_pages(), &three_pages("Second page", "Third page"));
    let added = foffice(&[
        "diff",
        text(&old),
        text(&new),
        "--format",
        "agent",
        "--max-regions",
        "0",
    ]);
    assert_eq!(added.code, PAGES_DIFFER, "{}", added.stderr);
    has(
        &added.stdout,
        "page\tstate\tregion\tx0\ty0\tx1\ty1\timage\n",
    );
    has(&added.stdout, "\n3\tadded\t\t\t\t\t\t\n");
    let removed = foffice(&["diff", text(&new), text(&old), "--max-regions", "0"]);
    assert_eq!(removed.code, PAGES_DIFFER, "{}", removed.stderr);
    has(&removed.stdout, "page 3 removed");
}

#[test]
fn draws_at_most_max_regions_and_gives_the_command_for_the_rest() {
    let (dir, old, new) = pair(
        &three_pages("Second page", "Third page"),
        &three_pages("Second page, changed", "Third page, changed"),
    );
    let out = dir.path().join("diff");
    let ran = foffice(&[
        "diff",
        text(&old),
        text(&new),
        "--outdir",
        text(&out),
        "--max-regions",
        "1",
    ]);
    assert_eq!(ran.code, PAGES_DIFFER, "{}", ran.stderr);
    has(&ran.stdout, "no image: past --max-regions 1");
    assert!(out.join("new-diff-p2-r1.png").exists());
    assert!(!out.join("new-diff-p3-r1.png").exists());
    has(
        &ran.stderr,
        &format!(
            "next: foffice diff {} {} --pages 3 --outdir {} --dpi 96 --max-regions 1\n",
            text(&old),
            text(&new),
            text(&out)
        ),
    );
    let none = foffice(&[
        "diff",
        text(&old),
        text(&new),
        "--max-regions",
        "0",
        "--format",
        "quiet",
    ]);
    assert_eq!((none.code, none.stdout.as_str()), (PAGES_DIFFER, ""));
}

#[test]
fn refuses_images_that_exist_and_pages_past_both_files() {
    let (dir, old, new) = pair(
        &three_pages("Second page", "Third page"),
        &three_pages("Second page, changed", "Third page"),
    );
    let out = dir.path().join("diff");
    let args = ["diff", text(&old), text(&new), "--outdir", text(&out)];
    assert_eq!(foffice(&args).code, PAGES_DIFFER);
    let again = foffice(&args);
    assert_eq!(
        again.code,
        ErrorKind::OutputExists.code(),
        "{}",
        again.stderr
    );
    has(&again.stderr, "pass --overwrite");
    let overwritten: Vec<&str> = args.iter().copied().chain(["--overwrite"]).collect();
    assert_eq!(foffice(&overwritten).code, PAGES_DIFFER);
    let past = foffice(&["diff", text(&old), text(&new), "--pages", "4"]);
    assert_eq!(
        past.code,
        ErrorKind::PageOutOfRange.code(),
        "{}",
        past.stderr
    );
    let only_first = foffice(&["diff", text(&old), text(&new), "--pages", "1"]);
    assert_eq!(only_first.code, 0, "{}", only_first.stderr);
}
