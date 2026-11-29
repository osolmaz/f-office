//! Tests of the clip of an EMF file's records.

use crate::codes;
use f_office_paint::{FillRule, GroupClip, Item, PathCommand, Point};
use f_office_units::Length;

use super::MAX_CLIP_OUTLINES;
use crate::tests::{file, font, frame, le, record};
use crate::{Clipped, Drawing, RecordType, Warning};

const SETMETARGN: u32 = 28;
const EXCLUDECLIPRECT: u32 = 29;
const INTERSECTCLIPRECT: u32 = 30;
const SAVEDC: u32 = 33;
const RESTOREDC: u32 = 34;
const RECTANGLE: u32 = 43;
const BEGINPATH: u32 = 59;
const ENDPATH: u32 = 60;
const SELECTCLIPPATH: u32 = 67;
const EXTSELECTCLIPRGN: u32 = 75;
const RGN_AND: i32 = 1;
const RGN_COPY: i32 = 5;

fn play(records: &[Vec<u8>]) -> Vec<Drawing> {
    crate::play(&file(records), frame()).unwrap().value
}

fn pt(points: i64) -> Length {
    Length::from_points(points).unwrap()
}

/// A rectangle record of logical units, which in the tests' frame and the default mapping are
/// device pixels: 1 pt across and 2 pt down, from the frame's corner at (10 pt, 20 pt).
fn rectangle(left: i32, top: i32, right: i32, bottom: i32) -> Vec<u8> {
    record(RECTANGLE, &le(&[left, top, right, bottom]))
}

/// The clip of a rectangle of device pixels, as [`rectangle`] places it on the page.
fn clip(left: i64, top: i64, right: i64, bottom: i64) -> GroupClip {
    GroupClip::rect(
        pt(10 + left),
        pt(20 + 2 * top),
        pt(right - left),
        pt(2 * (bottom - top)),
    )
}

/// The fill and the stroke that a rectangle record draws without a clip.
fn drawn(left: i32, top: i32, right: i32, bottom: i32) -> Vec<Drawing> {
    play(&[rectangle(left, top, right, bottom)])
}

fn clipped(clip: GroupClip, drawings: Vec<Drawing>) -> Drawing {
    Drawing::Clipped(Clipped { clip, drawings })
}

/// The box of the points of a clip, its top left and bottom right corners.
fn bounds(clip: &GroupClip) -> (Point, Point) {
    let points: Vec<Point> = clip.commands.iter().flat_map(PathCommand::points).collect();
    let min = |of: fn(&Point) -> Length| points.iter().map(of).min().unwrap();
    let max = |of: fn(&Point) -> Length| points.iter().map(of).max().unwrap();
    (
        Point {
            x: min(|p| p.x),
            y: min(|p| p.y),
        },
        Point {
            x: max(|p| p.x),
            y: max(|p| p.y),
        },
    )
}

/// A clip rectangle cuts what the records draw after it, and not what they drew before it.
#[test]
fn a_clip_rectangle_cuts_what_follows_it() {
    let drawings = play(&[
        rectangle(0, 0, 10, 10),
        record(INTERSECTCLIPRECT, &le(&[20, 10, 60, 40])),
        rectangle(0, 0, 80, 80),
        rectangle(5, 5, 70, 70),
    ]);
    let mut expected = drawn(0, 0, 10, 10);
    let mut inside = drawn(0, 0, 80, 80);
    inside.extend(drawn(5, 5, 70, 70));
    expected.push(clipped(clip(20, 10, 60, 40), inside));
    assert_eq!(drawings, expected);
}

/// A clip path takes the path of its bracket, so that what follows draws again, and a clip
/// path with the mode and cuts inside the clip before it, which stays outermost.
#[test]
fn a_clip_path_takes_its_bracket_and_and_cuts_inside_the_clip() {
    let path = |left, top, right, bottom| {
        [
            record(BEGINPATH, &[]),
            rectangle(left, top, right, bottom),
            record(ENDPATH, &[]),
        ]
    };
    let mut records = Vec::new();
    records.extend(path(0, 0, 80, 80));
    records.push(record(SELECTCLIPPATH, &le(&[RGN_COPY])));
    records.extend(path(20, 20, 60, 60));
    records.push(record(SELECTCLIPPATH, &le(&[RGN_AND])));
    records.push(rectangle(0, 0, 100, 100));
    let drawings = play(&records);
    let [Drawing::Clipped(outer)] = drawings.as_slice() else {
        panic!("{drawings:?}");
    };
    let [Drawing::Clipped(inner)] = outer.drawings.as_slice() else {
        panic!("{drawings:?}");
    };
    let corner = |x, y| Point { x: pt(x), y: pt(y) };
    assert_eq!(bounds(&outer.clip), (corner(10, 20), corner(90, 180)));
    assert_eq!(bounds(&inner.clip), (corner(30, 60), corner(70, 140)));
    // A clip path fills by the fill mode of the device context, alternate by default.
    assert_eq!(inner.clip.fill_rule, FillRule::EvenOdd);
    assert_eq!(inner.drawings, drawn(0, 0, 100, 100));
}

/// A region record without a region gives back the default clip, which cuts nothing, and a
/// region's rectangles are device pixels, which a change of the mapping does not touch.
#[test]
fn a_region_is_in_device_pixels_and_an_empty_one_is_the_default_clip() {
    let empty = record(EXTSELECTCLIPRGN, &le(&[0, RGN_COPY]));
    let drawings = play(&[
        record(INTERSECTCLIPRECT, &le(&[20, 10, 60, 40])),
        empty,
        rectangle(0, 0, 5, 5),
    ]);
    assert_eq!(drawings, drawn(0, 0, 5, 5));
    // MM_ANISOTROPIC with a window of 10 logical units on a viewport of 100 device pixels.
    let mapping = [
        record(17, &le(&[8])),
        record(9, &le(&[10, 10])),
        record(11, &le(&[100, 100])),
    ];
    // The data size, the mode, then the region's header (its size, type, number and size of
    // the rectangles, and their bounds) and its one rectangle.
    let region = record(
        EXTSELECTCLIPRGN,
        &le(&[48, RGN_COPY, 32, 1, 1, 16, 20, 10, 60, 30, 20, 10, 60, 30]),
    );
    let mut records = mapping.to_vec();
    records.push(region);
    records.push(rectangle(0, 0, 5, 5));
    let drawings = play(&records);
    let [Drawing::Clipped(only)] = drawings.as_slice() else {
        panic!("{drawings:?}");
    };
    assert_eq!(only.clip, clip(20, 10, 60, 30));
    let mut unclipped = mapping.to_vec();
    unclipped.push(rectangle(0, 0, 5, 5));
    assert_eq!(only.drawings, play(&unclipped));
}

/// A region that counts more rectangles than its data size holds is a skipped record, and it
/// cuts nothing that follows it.
#[test]
fn a_region_that_counts_more_rectangles_than_its_data_holds_is_skipped() {
    // A data size for one rectangle, a header that counts two, and two rectangles.
    let region = record(
        EXTSELECTCLIPRGN,
        &le(&[
            48, RGN_COPY, 32, 1, 2, 32, 20, 10, 60, 40, 20, 10, 60, 30, 20, 30, 60, 40,
        ]),
    );
    let played = crate::play(&file(&[region, rectangle(0, 0, 5, 5)]), frame()).unwrap();
    assert_eq!(played.value, drawn(0, 0, 5, 5));
    let warned: Vec<(Warning, u32)> = played
        .warnings
        .iter()
        .map(|(warning, count)| (warning.clone(), count))
        .collect();
    let record = RecordType::Emf(EXTSELECTCLIPRGN);
    assert_eq!(warned, [(Warning::RecordSkipped { record }, 1)]);
}

/// A saved state keeps the clip, and its restore brings the clip back.
#[test]
fn a_saved_state_keeps_the_clip() {
    let restore = record(RESTOREDC, &le(&[-1]));
    let drawings = play(&[
        record(SAVEDC, &[]),
        record(INTERSECTCLIPRECT, &le(&[20, 10, 60, 40])),
        restore.clone(),
        rectangle(0, 0, 5, 5),
    ]);
    assert_eq!(drawings, drawn(0, 0, 5, 5));
    let drawings = play(&[
        record(INTERSECTCLIPRECT, &le(&[20, 10, 60, 40])),
        record(SAVEDC, &[]),
        record(EXTSELECTCLIPRGN, &le(&[0, RGN_COPY])),
        restore,
        rectangle(0, 0, 5, 5),
    ]);
    assert_eq!(drawings, [clipped(clip(20, 10, 60, 40), drawn(0, 0, 5, 5))]);
}

/// `EMR_SETMETARGN` moves the clip into the meta region, which a later default clip region
/// does not change.
#[test]
fn the_meta_region_stays_when_the_clip_region_goes() {
    let drawings = play(&[
        record(INTERSECTCLIPRECT, &le(&[20, 10, 60, 40])),
        record(SETMETARGN, &[]),
        record(INTERSECTCLIPRECT, &le(&[30, 20, 50, 30])),
        record(EXTSELECTCLIPRGN, &le(&[0, RGN_COPY])),
        rectangle(0, 0, 5, 5),
    ]);
    assert_eq!(drawings, [clipped(clip(20, 10, 60, 40), drawn(0, 0, 5, 5))]);
}

/// A text record with `ETO_CLIPPED` shows only inside its rectangle; without it, the same text
/// is not cut.
#[test]
fn a_clipped_text_shows_inside_its_rectangle() {
    let text = |options: i32| {
        let units: Vec<u16> = "Hi".encode_utf16().collect();
        // Bounds, graphics mode and scales, then the reference point, the count, the offset of
        // the string, the options, the rectangle and the offset of the advances.
        let mut fields = le(&[0, 0, 0, 0, 1, 0, 0]);
        fields.extend(le(&[20, 30, 2, 76, options, 10, 20, 40, 35, 0]));
        fields.extend(units.iter().flat_map(|unit| unit.to_le_bytes()));
        play(&[
            record(82, &font("Arial", -12, 400)),
            record(37, &le(&[2])),
            record(84, &fields),
        ])
    };
    let free = text(0);
    assert!(matches!(free.as_slice(), [Drawing::Text(_)]), "{free:?}");
    assert_eq!(text(4), [clipped(clip(10, 20, 40, 35), free)]);
}

/// The clip records that the player does not apply stay left out with a warning, and those
/// that it applies give none.
#[test]
fn warns_only_of_the_clip_records_that_it_leaves_out() {
    let played = crate::play(
        &file(&[
            record(EXCLUDECLIPRECT, &le(&[20, 10, 60, 40])),
            record(INTERSECTCLIPRECT, &le(&[20, 10, 60, 40])),
            record(SELECTCLIPPATH, &le(&[RGN_COPY])),
            record(EXTSELECTCLIPRGN, &le(&[0, RGN_AND])),
            record(SETMETARGN, &[]),
        ]),
        frame(),
    )
    .unwrap();
    let warned: Vec<(Warning, u32)> = played
        .warnings
        .iter()
        .map(|(warning, count)| (warning.clone(), count))
        .collect();
    let skipped = |kind| {
        let record = RecordType::Emf(kind);
        (Warning::RecordSkipped { record }, 1)
    };
    assert_eq!(
        warned,
        [
            skipped(EXCLUDECLIPRECT),
            skipped(SELECTCLIPPATH),
            skipped(EXTSELECTCLIPRGN),
        ]
    );
    assert_eq!(played.value, []);
}

/// A file of 10,000 clip rectangles with a drawing after each keeps a clip of at most
/// [`MAX_CLIP_OUTLINES`] outlines: the clip records past it are left out with one warning, and
/// the last drawings nest no deeper.
#[test]
fn keeps_at_most_the_most_clip_outlines_and_warns_of_the_records_past_them() {
    let count = 10_000;
    let mut records = Vec::new();
    for _ in 0..count {
        records.push(record(INTERSECTCLIPRECT, &le(&[20, 10, 60, 40])));
        records.push(rectangle(0, 0, 80, 80));
    }
    let played = crate::play(&file(&records), frame()).unwrap();
    // The depth of the groups around the last drawing, and their runs: one for each new clip.
    let mut depth = 0;
    let mut last = played.value.last();
    while let Some(Drawing::Clipped(clipped)) = last {
        depth += 1;
        last = clipped.drawings.last();
    }
    assert_eq!(depth, MAX_CLIP_OUTLINES);
    assert_eq!(played.value.len(), MAX_CLIP_OUTLINES);
    let warned: Vec<(Warning, u32)> = played
        .warnings
        .iter()
        .map(|(warning, count)| (warning.clone(), count))
        .collect();
    let skipped = u32::try_from(count - MAX_CLIP_OUTLINES).unwrap();
    let record = RecordType::Emf(INTERSECTCLIPRECT);
    assert_eq!(warned, [(Warning::RecordSkipped { record }, skipped)]);
}

/// Under a world transform that is not the identity, a clip rectangle and the rectangle of a
/// clipped text cut nothing, each with a warning; a clip rectangle set before the transform
/// still cuts.
#[test]
fn a_rectangle_under_a_world_transform_cuts_nothing() {
    const SETWORLDTRANSFORM: u32 = 35;
    let world: Vec<u8> = [0.5_f32, 0.0, 0.0, 0.5, 10.0, 10.0]
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    let units: Vec<u16> = "Hi".encode_utf16().collect();
    let mut text = le(&[0, 0, 0, 0, 1, 0, 0]);
    text.extend(le(&[20, 30, 2, 76, 4, 10, 20, 40, 35, 0]));
    text.extend(units.iter().flat_map(|unit| unit.to_le_bytes()));
    let played = crate::play(
        &file(&[
            record(INTERSECTCLIPRECT, &le(&[20, 10, 60, 40])),
            record(SETWORLDTRANSFORM, &world),
            record(INTERSECTCLIPRECT, &le(&[30, 20, 50, 30])),
            rectangle(0, 0, 5, 5),
            record(82, &font("Arial", -12, 400)),
            record(37, &le(&[2])),
            record(84, &text),
        ]),
        frame(),
    )
    .unwrap();
    let warned: Vec<(Warning, u32)> = played
        .warnings
        .iter()
        .map(|(warning, count)| (warning.clone(), count))
        .collect();
    assert_eq!(
        warned,
        [
            (
                Warning::RecordSkipped {
                    record: RecordType::Emf(INTERSECTCLIPRECT)
                },
                1
            ),
            (
                Warning::OptionNotHonoured {
                    record: RecordType::Emf(codes::EMR_EXTTEXTOUTW),
                    option: 4
                },
                1
            ),
        ]
    );
    let [Drawing::Clipped(only)] = played.value.as_slice() else {
        panic!("{:?}", played.value);
    };
    assert_eq!(only.clip, clip(20, 10, 60, 40));
    assert_eq!(only.drawings.len(), 3, "{:?}", only.drawings);
    assert!(
        !only
            .drawings
            .iter()
            .any(|drawing| matches!(drawing, Drawing::Clipped(_))),
        "{:?}",
        only.drawings
    );
}

/// What a file draws without a clip record stays as it was: no group, in the same order.
#[test]
fn a_file_without_clip_records_gives_no_clipped_drawing() {
    let drawings = play(&[rectangle(0, 0, 10, 10), rectangle(5, 5, 70, 70)]);
    assert_eq!(drawings.len(), 4);
    assert!(
        drawings
            .iter()
            .all(|drawing| matches!(drawing, Drawing::Item(Item::Path(_)))),
        "{drawings:?}"
    );
}
