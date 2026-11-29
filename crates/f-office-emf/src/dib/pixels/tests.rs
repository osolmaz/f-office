use f_office_paint::Rgb;

use super::{Pixels, pixels};
use crate::geometry::Part;

const BLACK: Rgb = Rgb { r: 0, g: 0, b: 0 };
const WHITE: Rgb = Rgb {
    r: 255,
    g: 255,
    b: 255,
};

fn words(values: &[u32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

/// A `BitmapInfoHeader` of `width` by `height` pixels of `bits` bits with `compression`.
fn info(width: i32, height: i32, bits: u16, compression: u32) -> Vec<u8> {
    let mut header = words(&[40]);
    header.extend(width.to_le_bytes());
    header.extend(height.to_le_bytes());
    header.extend(1_u16.to_le_bytes());
    header.extend(bits.to_le_bytes());
    header.extend(words(&[compression, 0, 0, 0, 0, 0]));
    header
}

#[test]
fn reads_one_bit_pixels_through_the_color_table_from_the_bottom_row_up() {
    // Two rows of three pixels, bottom-up: the bottom row 1 0 1, the top row 0 1 1; each row
    // takes 4 bytes.
    let mut header = info(3, 2, 1, 0);
    header.extend(words(&[0x0000_0000, 0x00FF_FFFF]));
    let bits = [0b1010_0000, 0, 0, 0, 0b0110_0000, 0, 0, 0];
    let read = pixels(&header, &bits).unwrap();
    assert_eq!((read.width, read.height), (3, 2));
    assert_eq!(read.colors, [BLACK, WHITE, WHITE, WHITE, BLACK, WHITE]);
}

#[test]
fn reads_sixteen_bit_pixels_of_five_bits_a_color() {
    // One pixel, top-down: red at full, green at none, blue at full.
    let header = info(1, -1, 16, 0);
    let bits = 0x7C1F_u16.to_le_bytes();
    let read = pixels(&header, &[bits[0], bits[1], 0, 0]).unwrap();
    assert_eq!(
        read.colors,
        [Rgb {
            r: 255,
            g: 0,
            b: 255
        }]
    );
}

#[test]
fn reads_no_compressed_bitmap_and_no_bits_too_few() {
    assert_eq!(pixels(&info(1, 1, 8, 1), &[0; 4]), None);
    assert_eq!(pixels(&info(2, 2, 24, 0), &[0; 8]), None);
}

#[test]
fn keeps_a_part_and_samples_the_nearest_pixel() {
    let read = Pixels {
        width: 2,
        height: 2,
        colors: vec![BLACK, WHITE, WHITE, BLACK],
    };
    let part = read
        .part(Part {
            x: 1,
            y: 0,
            width: 1,
            height: 2,
        })
        .unwrap();
    assert_eq!(part.colors, [WHITE, BLACK]);
    assert_eq!(read.sample((3, 0), (4, 4)), WHITE);
    assert_eq!(read.sample((0, 3), (4, 4)), WHITE);
    assert_eq!(
        read.part(Part {
            x: 1,
            y: 1,
            width: 2,
            height: 1,
        }),
        None
    );
}
