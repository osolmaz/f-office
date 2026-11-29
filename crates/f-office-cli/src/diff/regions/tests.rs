//! Tests of the changed regions and the region images, on images made in the tests at 96 pixels
//! per inch, where 1/6 in is 16 pixels and 1/12 in is 8.

use f_office_raster::{Pixmap, luma};

use super::{AFTER_ONLY, BEFORE_ONLY, FRAME, PixelBox, SIDE_GAP, WHITE, changed_regions};
use super::{marked, region_image};

const DPI: u32 = 96;
const BLACK: [u8; 4] = [0, 0, 0, 255];

/// A white image of `width` by `height` pixels with black boxes `ink`.
fn image(width: u32, height: u32, ink: &[PixelBox]) -> Pixmap {
    let mut data = WHITE.repeat((width * height) as usize);
    for at in ink {
        for y in at.y0..at.y1 {
            for x in at.x0..at.x1 {
                let index = ((y * width + x) * 4) as usize;
                data[index..index + 4].copy_from_slice(&BLACK);
            }
        }
    }
    Pixmap::new(width, height, data).unwrap()
}

const fn at(x0: u32, y0: u32, x1: u32, y1: u32) -> PixelBox {
    PixelBox { x0, y0, x1, y1 }
}

/// The color of the pixel at `x`, `y` of `image`.
fn pixel(image: &Pixmap, x: u32, y: u32) -> [u8; 4] {
    let index = ((y * image.width() + x) * 4) as usize;
    image.data()[index..index + 4].try_into().unwrap()
}

#[test]
fn equal_pages_have_no_region() {
    let page = image(200, 300, &[at(20, 20, 60, 30)]);
    assert_eq!(changed_regions(&page, &page.clone(), DPI), []);
}

#[test]
fn changes_less_than_a_sixth_of_an_inch_apart_form_one_region_with_its_margin() {
    let before = image(400, 400, &[]);
    let after = image(400, 400, &[at(100, 100, 120, 110), at(135, 100, 150, 110)]);
    assert_eq!(
        changed_regions(&before, &after, DPI),
        [at(92, 92, 158, 118)]
    );
}

#[test]
fn changes_a_sixth_of_an_inch_apart_form_two_regions_in_reading_order() {
    let before = image(400, 400, &[at(100, 200, 110, 210)]);
    let after = image(400, 400, &[at(100, 100, 110, 110)]);
    assert_eq!(
        changed_regions(&before, &after, DPI),
        [at(92, 92, 118, 118), at(92, 192, 118, 218)]
    );
    // 33 pixels apart: two groups, whose margins of 8 pixels leave them apart.
    let apart = image(400, 400, &[at(100, 100, 110, 110), at(143, 100, 150, 110)]);
    assert_eq!(changed_regions(&image(400, 400, &[]), &apart, DPI).len(), 2);
    // 15 pixels apart: one group.
    let near = image(400, 400, &[at(100, 100, 110, 110), at(125, 100, 130, 110)]);
    assert_eq!(changed_regions(&image(400, 400, &[]), &near, DPI).len(), 1);
}

#[test]
fn a_region_stops_at_the_page_edge_and_regions_that_overlap_join() {
    let corner = image(100, 100, &[at(0, 0, 3, 3)]);
    assert_eq!(
        changed_regions(&image(100, 100, &[]), &corner, DPI),
        [at(0, 0, 11, 11)]
    );
    // Two changes 16 pixels apart: two groups, whose margins of 8 pixels make them touch.
    let close = image(400, 400, &[at(100, 100, 110, 110), at(126, 100, 136, 110)]);
    assert_eq!(
        changed_regions(&image(400, 400, &[]), &close, DPI),
        [at(92, 92, 144, 118)]
    );
}

#[test]
fn a_larger_page_compares_with_white_past_the_smaller() {
    let small = image(100, 100, &[]);
    let large = image(100, 140, &[]);
    assert_eq!(changed_regions(&small, &large, DPI), []);
    let inked = image(100, 140, &[at(10, 120, 20, 130)]);
    assert_eq!(changed_regions(&small, &inked, DPI), [at(2, 112, 28, 138)]);
}

/// The region image of a box of 10 by 5 pixels, drawn at twice the resolution, of a page with
/// a line that only the first file draws and a line that only the second draws: 20 by 10
/// pixels on each side.
fn two_lines() -> Pixmap {
    let before = image(200, 200, &[at(20, 20, 30, 22)]);
    let after = image(200, 200, &[at(20, 26, 30, 28)]);
    region_image(&before, &after, at(10, 10, 20, 15), 2).unwrap()
}

/// The width of one side of [`two_lines`], with its frame.
const SIDE: u32 = 20 + 2;

#[test]
fn a_region_image_shows_both_sides_in_frames_apart() {
    let drawn = two_lines();
    assert_eq!((drawn.width(), drawn.height()), (SIDE * 2 + SIDE_GAP, 12));
    assert_eq!(pixel(&drawn, 0, 0), FRAME);
    assert_eq!(pixel(&drawn, SIDE + SIDE_GAP, 11), FRAME);
    assert_eq!(pixel(&drawn, SIDE, 5), WHITE);
}

#[test]
fn a_region_image_marks_the_ink_of_each_side_only() {
    let drawn = two_lines();
    let red = [BEFORE_ONLY[0], BEFORE_ONLY[1], BEFORE_ONLY[2], 255];
    let green = [AFTER_ONLY[0], AFTER_ONLY[1], AFTER_ONLY[2], 255];
    // The ink of the first file only: red on the left, and white on the right.
    assert_eq!(pixel(&drawn, 1, 1), red);
    assert_eq!(pixel(&drawn, SIDE + SIDE_GAP + 1, 1), WHITE);
    // The ink of the second file only: green on the right, and white on the left.
    assert_eq!(pixel(&drawn, SIDE + SIDE_GAP + 1, 7), green);
    assert_eq!(pixel(&drawn, 1, 7), WHITE);
}

#[test]
fn a_fill_keeps_its_color_under_and_beside_the_other_sides_text() {
    let fill = [200, 220, 240, 255];
    assert_eq!(marked(BLACK, fill), (marked(BLACK, WHITE).0, fill));
    assert_eq!(marked(WHITE, fill), (WHITE, fill));
    assert_eq!(marked(fill, BLACK).0, fill);
}

#[test]
fn a_pixel_of_another_color_as_dark_is_marked_on_both_sides() {
    let (old, new) = ([100, 100, 100, 255], [200, 49, 100, 255]);
    assert_eq!(luma(100, 100, 100), luma(200, 49, 100));
    let (left, right) = marked(old, new);
    assert_ne!(left, old);
    assert_ne!(right, new);
    assert_eq!(marked(BLACK, BLACK), (BLACK, BLACK));
}
