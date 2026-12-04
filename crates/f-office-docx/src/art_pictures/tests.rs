use f_office_paint::{FillRule, Rgb};

use super::PieceKey;
use super::{
    ART_PICTURES_BYTE_LIMIT, ART_PICTURES_CLIP_DEPTH_LIMIT, ART_PICTURES_COMMAND_LIMIT,
    ART_PICTURES_REACH_LIMIT, ART_PICTURES_SIZE_LIMIT, ArtClip, ArtItem, ArtPictures,
    ArtPicturesError, ArtPicturesFault, ArtRect, ArtShape, UnitCommand, UnitPoint,
};
use crate::props::{ArtStyle, PieceStyle};

/// A file of one picture of `apples` at `size` points: a square on the top side, a triangle in
/// the top left corner and a long bar along the left side.
fn apples(size: u32) -> String {
    format!(
        "f-office art pictures 3\n\
         style apples {size}\n\
         part top repeat\n\
         shape 0 0 0 evenodd\n\
         ring 0 0 L 1000000 0 L 1000000 1000000 L 0 1000000\n\
         part top-left corner\n\
         shape 255 0 0 nonzero\n\
         ring 0 0 Q 500000 0 1000000 1000000 C 0 1000000 0 500000 0 250000\n\
         part left span\n\
         shape 0 0 0 nonzero\n\
         ring 0 0 L 1000000 0 L 1000000 1000000\n"
    )
}

fn style(name: &str) -> ArtStyle {
    ArtStyle::of_name(name).unwrap()
}

fn fault(text: &str) -> ArtPicturesError {
    ArtPictures::new().add(text.as_bytes()).unwrap_err()
}

#[test]
fn names_the_164_art_styles_after_the_line_styles() {
    let names: Vec<&str> = crate::props::BORDER_NAMES
        .iter()
        .copied()
        .filter(|name| ArtStyle::of_name(name).is_some())
        .collect();
    assert_eq!(names.len(), 164);
    assert_eq!(names.first(), Some(&"apples"));
    assert_eq!(names.last(), Some(&"zigZagStitch"));
    for name in names {
        assert_eq!(ArtStyle::of_name(name).map(ArtStyle::name), Some(name));
    }
    for line in ["single", "inset", "nil", "Apples", ""] {
        assert_eq!(ArtStyle::of_name(line), None, "{line}");
    }
}

/// The set of the one picture of `apples` at 16 points.
fn apples_16() -> ArtPictures {
    let mut pictures = ArtPictures::new();
    assert_eq!(pictures.add(apples(16).as_bytes()), Ok(1));
    pictures
}

fn point(x: i32, y: i32) -> UnitPoint {
    UnitPoint { x, y }
}

/// The shape of `item`, which must be one.
fn shape(item: Option<&ArtItem>) -> &ArtShape {
    match item {
        Some(ArtItem::Shape(shape)) => shape,
        other => panic!("not a shape: {other:?}"),
    }
}

#[test]
fn reads_the_shapes_that_each_square_of_a_side_repeats() {
    let pictures = apples_16();
    assert_eq!(pictures.len(), 1);
    assert!(pictures.picture(style("apples"), 8).is_none());
    assert!(pictures.picture(style("holly"), 16).is_none());
    let picture = pictures.picture(style("apples"), 16).unwrap();
    let top = shape(picture.sides.top.repeat.first());
    assert_eq!((top.color, top.fill_rule), (Rgb::BLACK, FillRule::EvenOdd));
    assert_eq!(
        top.commands,
        [
            UnitCommand::Move(point(0, 0)),
            UnitCommand::Line(point(1_000_000, 0)),
            UnitCommand::Line(point(1_000_000, 1_000_000)),
            UnitCommand::Line(point(0, 1_000_000)),
            UnitCommand::Close,
        ]
    );
}

#[test]
fn reads_the_curves_of_a_corner_and_the_run_of_a_side() {
    let pictures = apples_16();
    let picture = pictures.picture(style("apples"), 16).unwrap();
    let corner = shape(picture.corners.top_left.first());
    assert_eq!(corner.color, Rgb { r: 255, g: 0, b: 0 });
    assert_eq!(
        corner.commands.get(1..3),
        Some(
            [
                UnitCommand::Quad(point(500_000, 0), point(1_000_000, 1_000_000)),
                UnitCommand::Cubic(point(0, 1_000_000), point(0, 500_000), point(0, 250_000)),
            ]
            .as_slice()
        )
    );
    assert_eq!(
        [
            picture.sides.left.span.len(),
            picture.sides.left.repeat.len(),
            picture.sides.bottom.repeat.len(),
            picture.corners.bottom_right.len(),
        ],
        [1, 0, 0, 0]
    );
}

#[test]
fn takes_a_later_picture_of_a_style_and_size_in_place_of_the_earlier_one() {
    let mut pictures = ArtPictures::new();
    pictures.add(apples(16).as_bytes()).unwrap();
    pictures.add(apples(8).as_bytes()).unwrap();
    let red = apples(16).replace("shape 0 0 0 evenodd", "shape 9 9 9 evenodd");
    pictures.add(red.as_bytes()).unwrap();
    assert_eq!(pictures.len(), 2);
    let top = |size| {
        shape(
            pictures
                .picture(style("apples"), size)
                .unwrap()
                .sides
                .top
                .repeat
                .first(),
        )
        .color
    };
    assert_eq!(top(16), Rgb { r: 9, g: 9, b: 9 });
    assert_eq!(top(8), Rgb::BLACK);
}

#[test]
fn refuses_a_file_that_does_not_read_and_names_the_line() {
    let header = "f-office art pictures 3\n";
    let after = |rest: &str| format!("{header}{rest}");
    let cases = [
        (
            "f-office art pictures 1\n".to_owned(),
            1,
            ArtPicturesFault::Header,
        ),
        (
            "f-office art pictures 2\n".to_owned(),
            1,
            ArtPicturesFault::Header,
        ),
        (after("style inset 16\n"), 2, ArtPicturesFault::Style),
        (after("style apples 0\n"), 2, ArtPicturesFault::Style),
        (after("style apples 256\n"), 2, ArtPicturesFault::Style),
        (after("part top repeat\n"), 2, ArtPicturesFault::Part),
        (
            after("style apples 1\npart top corner\n"),
            3,
            ArtPicturesFault::Part,
        ),
        (
            after("style apples 1\npart top-left repeat\n"),
            3,
            ArtPicturesFault::Part,
        ),
        (
            after("style apples 1\nshape 0 0 0 evenodd\n"),
            3,
            ArtPicturesFault::Shape,
        ),
        (
            after("style apples 1\npart top span\nshape 0 0 256 evenodd\n"),
            4,
            ArtPicturesFault::Shape,
        ),
        (
            after("style apples 1\npart top span\nshape 0 0 0 even\n"),
            4,
            ArtPicturesFault::Shape,
        ),
        (
            after("style apples 1\npart top span\nring 0 0\n"),
            4,
            ArtPicturesFault::Ring,
        ),
        (
            after("style apples 1\npart top span\nshape 0 0 0 nonzero\nring 0 0 Z 1 1\n"),
            5,
            ArtPicturesFault::Ring,
        ),
        (
            after("style apples 1\npart top span\nshape 0 0 0 nonzero\nring 0 0 L 1\n"),
            5,
            ArtPicturesFault::Ring,
        ),
        (
            after(&format!(
                "style apples 1\npart top span\nshape 0 0 0 nonzero\nring 0 {}\n",
                ART_PICTURES_REACH_LIMIT + 1
            )),
            5,
            ArtPicturesFault::Ring,
        ),
        (after("dots 1 2\n"), 2, ArtPicturesFault::Unknown),
    ];
    check_faults(&cases);
    assert_eq!(
        ArtPictures::new().add(&[0xFF, 0xFE]).unwrap_err().fault,
        ArtPicturesFault::NotText
    );
}

#[test]
fn refuses_a_rect_line_that_does_not_read_and_names_the_line() {
    let after = |rest: &str| format!("f-office art pictures 3\n{rest}");
    let cases = [
        (
            after("style apples 1\nrect 0 0 0 0 0 1 1 140\n"),
            3,
            ArtPicturesFault::Rect,
        ),
        (
            after("style apples 1\npart top span\nrect 0 0 0 0 0 1 1\n"),
            4,
            ArtPicturesFault::Rect,
        ),
        (
            after("style apples 1\npart top span\nrect 0 0 0 0 0 1 1 140 2\n"),
            4,
            ArtPicturesFault::Rect,
        ),
        (
            after("style apples 1\npart top span\nrect 0 0 256 0 0 1 1 140\n"),
            4,
            ArtPicturesFault::Rect,
        ),
        (
            after("style apples 1\npart top span\nrect 0 0 0 5 0 4 1 140\n"),
            4,
            ArtPicturesFault::Rect,
        ),
        (
            after("style apples 1\npart top span\nrect 0 0 0 0 5 1 4 140\n"),
            4,
            ArtPicturesFault::Rect,
        ),
        (
            after("style apples 1\npart top span\nrect 0 0 0 0 0 1 1 -1\n"),
            4,
            ArtPicturesFault::Rect,
        ),
        (
            after(&format!(
                "style apples 1\npart top span\nrect 0 0 0 0 0 1 1 {}\n",
                ART_PICTURES_SIZE_LIMIT * 1_000 + 1
            )),
            4,
            ArtPicturesFault::Rect,
        ),
        (
            after(&format!(
                "style apples 1\npart top span\nrect 0 0 0 0 0 {} 1 140\n",
                ART_PICTURES_REACH_LIMIT + 1
            )),
            4,
            ArtPicturesFault::Rect,
        ),
    ];
    check_faults(&cases);
}

/// Checks that each file of `cases` fails on its line with its fault.
fn check_faults(cases: &[(String, usize, ArtPicturesFault)]) {
    for (text, line, expected) in cases {
        assert_eq!(
            fault(text),
            ArtPicturesError {
                line: *line,
                fault: *expected
            },
            "{text}"
        );
    }
}

#[test]
fn reads_a_stroked_rectangle_with_its_corners_and_its_stroke_width() {
    let text = "f-office art pictures 3\n\
                style twistedLines1 1\n\
                part top repeat\n\
                rect 0 0 0 125000 0 250000 1000000 140\n\
                rect 255 0 0 0 0 0 0 0\n";
    let mut pictures = ArtPictures::new();
    assert_eq!(pictures.add(text.as_bytes()), Ok(1));
    let picture = pictures.picture(style("twistedLines1"), 1).unwrap();
    assert_eq!(
        picture.sides.top.repeat,
        [
            ArtItem::Rect(ArtRect {
                color: Rgb::BLACK,
                top_left: point(125_000, 0),
                bottom_right: point(250_000, 1_000_000),
                stroke: 140,
            }),
            ArtItem::Rect(ArtRect {
                color: Rgb { r: 255, g: 0, b: 0 },
                top_left: point(0, 0),
                bottom_right: point(0, 0),
                stroke: 0,
            }),
        ]
    );
}

#[test]
fn reads_a_clip_with_its_rings_and_the_items_up_to_its_end() {
    let text = "f-office art pictures 3\n\
                style holly 8\n\
                part top repeat\n\
                clip evenodd\n\
                ring 0 0 L 10 0 L 10 10\n\
                ring 2 2 L 4 2 L 4 4\n\
                shape 0 0 0 nonzero\n\
                ring 0 0 L 1 1 L 0 1\n\
                end\n";
    let mut pictures = ArtPictures::new();
    assert_eq!(pictures.add(text.as_bytes()), Ok(1));
    let picture = pictures.picture(style("holly"), 8).unwrap();
    let items = &picture.sides.top.repeat;
    assert_eq!(items.len(), 3);
    let Some(ArtItem::Clip(ArtClip {
        fill_rule,
        commands,
    })) = items.first()
    else {
        panic!("a clip first: {items:?}");
    };
    assert_eq!((*fill_rule, commands.len()), (FillRule::EvenOdd, 8));
    assert_eq!(shape(items.get(1)).commands.len(), 4);
    assert_eq!(items.get(2), Some(&ArtItem::End));
}

#[test]
fn refuses_a_clip_that_does_not_read_or_does_not_end_in_its_part() {
    let header = "f-office art pictures 3\nstyle apples 1\npart top span\n";
    let after = |rest: &str| format!("{header}{rest}");
    let deep = "clip nonzero\n".repeat(ART_PICTURES_CLIP_DEPTH_LIMIT + 1);
    let cases = [
        (
            "f-office art pictures 3\nstyle apples 1\nclip nonzero\n".to_owned(),
            3,
            ArtPicturesFault::Clip,
        ),
        (after("clip even\n"), 4, ArtPicturesFault::Clip),
        (after("end\n"), 4, ArtPicturesFault::End),
        (after("clip nonzero\nend 1\n"), 5, ArtPicturesFault::End),
        (
            after("clip nonzero\npart top repeat\n"),
            5,
            ArtPicturesFault::End,
        ),
        (
            after("clip nonzero\nstyle apples 2\n"),
            5,
            ArtPicturesFault::End,
        ),
        (
            after("clip nonzero\nend\nring 0 0\n"),
            6,
            ArtPicturesFault::Ring,
        ),
        (after("clip nonzero\n"), 0, ArtPicturesFault::End),
        (
            after(&deep),
            4 + ART_PICTURES_CLIP_DEPTH_LIMIT,
            ArtPicturesFault::TooDeep,
        ),
    ];
    check_faults(&cases);
}

#[test]
fn refuses_a_file_beyond_its_limits_and_adds_nothing_of_it() {
    let mut pictures = ArtPictures::new();
    let large = vec![b' '; ART_PICTURES_BYTE_LIMIT + 1];
    assert_eq!(
        pictures.add(&large).unwrap_err().fault,
        ArtPicturesFault::TooLarge
    );
    let ring = "L 1 1 ".repeat(ART_PICTURES_COMMAND_LIMIT);
    let long = format!("{}ring 0 0 {ring}\n", apples(4));
    assert_eq!(
        pictures.add(long.as_bytes()).unwrap_err(),
        ArtPicturesError {
            line: 12,
            fault: ArtPicturesFault::TooManyCommands
        }
    );
    assert!(pictures.is_empty());
}

/// A file of border pieces of `doubleWave` with two masks: a piece across at start 5 of 9 dots,
/// 3 × 2 pixels, and a piece down at start 0 of 43 dots, 1 × 14 pixels.
const DOUBLE_WAVE_PIECES: &str = "f-office border pieces 1\n\
     style doubleWave 43\n\
     mask across 5 9 3 2 a4\n\
     \n\
     mask down 0 43 1 14 fffc\n";

#[test]
fn reads_the_masks_of_border_pieces_by_their_keys() {
    let mut pictures = ArtPictures::new();
    assert_eq!(pictures.add(DOUBLE_WAVE_PIECES.as_bytes()), Ok(2));
    assert_eq!(pictures.len(), 2);
    let key = PieceKey {
        style: PieceStyle::DoubleWave,
        band: 43,
        across: true,
        start: 5,
        length: 9,
    };
    let mask = pictures.piece_mask(&key).unwrap();
    assert_eq!(mask.size(), (3, 2));
    assert_eq!(mask.inked(), [true, false, true, false, false, true]);
    let down = PieceKey {
        across: false,
        start: 0,
        length: 43,
        ..key
    };
    assert_eq!(pictures.piece_mask(&down).unwrap().inked(), [true; 14]);
    assert!(pictures.piece_mask(&PieceKey { start: 6, ..key }).is_none());
}

#[test]
fn refuses_a_file_of_border_pieces_that_does_not_read_and_names_the_line() {
    let file = |lines: &str| format!("f-office border pieces 1\n{lines}");
    check_faults(&[
        (file("mask across 0 9 3 2 a4\n"), 2, ArtPicturesFault::Mask),
        (file("style apples 43\n"), 2, ArtPicturesFault::Style),
        (file("style wave 0\n"), 2, ArtPicturesFault::Style),
        (
            file("style wave 25\nmask sideways 0 9 3 2 a4\n"),
            3,
            ArtPicturesFault::Mask,
        ),
        (
            file("style wave 25\nmask across 0 0 3 2 a4\n"),
            3,
            ArtPicturesFault::Mask,
        ),
        (
            file("style wave 25\nmask across 0 9 3 2 a\n"),
            3,
            ArtPicturesFault::Mask,
        ),
        (
            file("style wave 25\nmask across 0 9 3 3 a4\n"),
            3,
            ArtPicturesFault::Mask,
        ),
        (
            file("style wave 25\nmask across 0 9 0 2 \n"),
            3,
            ArtPicturesFault::Mask,
        ),
        (
            file("style wave 25\nmask across 0 9 3 2 +4\n"),
            3,
            ArtPicturesFault::Mask,
        ),
        (
            file("style wave 25\nmask across 0 9 3 2 a4 more\n"),
            3,
            ArtPicturesFault::Mask,
        ),
        (
            file("style wave 25\nshape 0 0 0 nonzero\n"),
            3,
            ArtPicturesFault::Unknown,
        ),
    ]);
}
