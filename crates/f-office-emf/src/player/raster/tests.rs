use f_office_paint::Rgb;

use super::{Operand, Run};
use crate::RecordType;
use crate::command::Raster;
use crate::dib::Pixels;
use crate::geometry::{Point, Rectangle, Size};

const BLACK: Rgb = Rgb { r: 0, g: 0, b: 0 };
const WHITE: Rgb = Rgb {
    r: 255,
    g: 255,
    b: 255,
};
const BLUE: Rgb = Rgb { r: 0, g: 0, b: 255 };

fn run() -> Run {
    Run::new(Rectangle::at(Point::new(0.0, 0.0), Size::new(2.0, 1.0)))
}

/// Two pixels side by side.
fn pair(left: Rgb, right: Rgb) -> Operand {
    Operand::Pixels(Pixels {
        width: 2,
        height: 1,
        colors: vec![left, right],
    })
}

const RECORD: RecordType = RecordType::Emf(81);

#[test]
fn draws_a_bitmap_where_its_mask_is_white_and_keeps_the_rest() {
    // The mask ORs white into the shape, and the bitmap, white around the shape, ANDs its
    // colors into it.
    let mut run = run();
    run.push(Raster::SourceOr, pair(WHITE, BLACK), RECORD);
    run.push(Raster::SourceAnd, pair(BLUE, WHITE), RECORD);
    let composed = run.composed();
    assert_eq!((composed.width, composed.height), (2, 1));
    assert_eq!(composed.pixels, [255, 0, 0, 255, 0, 0, 0, 0]);
}

#[test]
fn leaves_a_picture_clear_where_its_mask_is_black_whatever_its_color() {
    let gray = Rgb {
        r: 128,
        g: 128,
        b: 128,
    };
    let mut run = run();
    run.push(Raster::SourceOr, pair(WHITE, BLACK), RECORD);
    run.push(Raster::SourceAnd, pair(BLUE, gray), RECORD);
    assert_eq!(run.composed().pixels, [255, 0, 0, 255, 0, 0, 0, 0]);
}

#[test]
fn leaves_a_picture_clear_where_its_mask_is_gray() {
    let gray = Rgb {
        r: 128,
        g: 128,
        b: 128,
    };
    let mut run = run();
    run.push(Raster::SourceOr, pair(WHITE, gray), RECORD);
    run.push(Raster::SourceAnd, pair(BLUE, BLUE), RECORD);
    assert_eq!(run.composed().pixels, [255, 0, 0, 255, 0, 0, 0, 0]);
}

#[test]
fn lets_a_picture_show_where_its_mask_is_above_half_bright() {
    let gray = |level| Rgb {
        r: level,
        g: level,
        b: level,
    };
    let mut run = run();
    run.push(Raster::SourceOr, pair(gray(129), gray(128)), RECORD);
    run.push(Raster::SourceAnd, pair(BLUE, BLUE), RECORD);
    assert_eq!(run.composed().pixels, [255, 0, 0, 255, 0, 0, 0, 0]);
}

#[test]
fn reads_only_the_blue_of_a_mask() {
    let yellow = Rgb {
        r: 255,
        g: 255,
        b: 0,
    };
    let mut run = run();
    run.push(Raster::SourceOr, pair(BLUE, yellow), RECORD);
    run.push(Raster::SourceAnd, pair(BLUE, BLUE), RECORD);
    assert_eq!(run.composed().pixels, [255, 0, 0, 255, 0, 0, 0, 0]);
}

#[test]
fn draws_nothing_for_a_run_without_a_source_bitmap() {
    let mut run = run();
    run.push(Raster::Invert, Operand::Nothing, RECORD);
    run.push(Raster::BrushAnd, Operand::Brush(BLACK), RECORD);
    assert!(run.composed().clear());
}

#[test]
fn inverts_around_a_mask_into_white_where_the_mask_is_black() {
    let mut run = run();
    run.push(Raster::Invert, Operand::Nothing, RECORD);
    run.push(Raster::SourceAnd, pair(WHITE, BLACK), RECORD);
    run.push(Raster::Invert, Operand::Nothing, RECORD);
    assert_eq!(run.composed().pixels, [0, 0, 0, 0, 255, 255, 255, 255]);
}

#[test]
fn draws_nothing_for_a_brush_twice_inverted() {
    let mut run = run();
    run.push(Raster::BrushXor, Operand::Brush(BLUE), RECORD);
    run.push(Raster::BrushXor, Operand::Brush(BLUE), RECORD);
    let composed = run.composed();
    assert_eq!((composed.width, composed.height), (1, 1));
    assert!(composed.clear());
}

#[test]
fn plays_a_pixel_that_depends_on_what_lies_under_it_over_the_key_color() {
    // XOR with blue turns the key color (13, 11, 12) into (13, 11, 243), and XOR with black
    // keeps it.
    let mut run = run();
    run.push(Raster::SourceXor, pair(BLUE, BLACK), RECORD);
    assert_eq!(run.composed().pixels, [243, 11, 13, 255, 0, 0, 0, 0]);
}

#[test]
fn copies_the_source_where_the_brush_is_black_between_two_inversions() {
    let mut run = run();
    run.push(Raster::SourceXor, pair(BLUE, WHITE), RECORD);
    run.push(Raster::BrushAnd, Operand::Brush(BLACK), RECORD);
    run.push(Raster::SourceXor, pair(BLUE, WHITE), RECORD);
    assert_eq!(run.composed().pixels, [255, 0, 0, 255, 255, 255, 255, 255]);
}
