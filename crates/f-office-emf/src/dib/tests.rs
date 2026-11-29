//! Tests of the headers of DIBs: the core header and the info header with their color tables
//! and masks.

use super::{Header, blended, split};

/// The bytes of the little-endian 32-bit `values`.
fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

/// A `BitmapInfoHeader` of `size` bytes: `width` by `height` pixels at `bits` bits, with the
/// compression `compression` and `used` colors.
fn info(size: u32, (width, height): (i32, i32), bits: u16, compression: u32, used: u32) -> Vec<u8> {
    let mut header = words(&[size]);
    header.extend(width.to_le_bytes());
    header.extend(height.to_le_bytes());
    header.extend(1_u16.to_le_bytes());
    header.extend(bits.to_le_bytes());
    header.extend(words(&[compression, 0, 0, 0, used, 0]));
    header.resize(usize::try_from(size).unwrap(), 0);
    header
}

#[test]
fn reads_a_core_header_with_16_bit_sizes_and_colors_of_three_bytes() {
    let mut core = words(&[12]);
    for field in [300_u16, 200, 1, 4] {
        core.extend(field.to_le_bytes());
    }
    let header = Header::read(&core).unwrap();
    // 16 colors of 3 bytes after the 12 bytes of the header.
    let expected = Header {
        width: 300,
        height: 200,
        colors: 16,
        len: 12 + 48,
    };
    assert_eq!(header, expected);
    let dib = [core, vec![0; 48], vec![7; 4]].concat();
    let (head, bits) = split(&dib).unwrap();
    assert_eq!((head.len(), bits), (60, &[7; 4][..]));
}

#[test]
fn counts_the_color_table_as_the_info_header_says() {
    let read = |bytes: &[u8]| Header::read(bytes).map(|header| (header.colors, header.len));
    // 8 bits: 256 colors of 4 bytes, or the colors that the header counts.
    assert_eq!(read(&info(40, (2, -3), 8, 0, 0)), Some((256, 40 + 1024)));
    assert_eq!(read(&info(40, (2, -3), 8, 0, 5)), Some((5, 40 + 20)));
    // A bit count of 0, the bits of a JPEG or PNG file, and 24 bits have no table.
    assert_eq!(read(&info(40, (2, 3), 0, 4, 0)), Some((0, 40)));
    assert_eq!(read(&info(40, (2, 3), 24, 0, 0)), Some((0, 40)));
    let header = Header::read(&info(40, (2, -3), 24, 0, 0)).unwrap();
    assert_eq!((header.width, header.height), (2, -3));
}

#[test]
fn counts_the_masks_that_follow_an_info_header() {
    let read = |bytes: &[u8]| Header::read(bytes).map(|header| (header.colors, header.len));
    // Three masks follow an info header for BI_BITFIELDS, and four for BI_ALPHABITFIELDS; a
    // later header holds its masks.
    assert_eq!(read(&info(40, (2, 3), 16, 3, 0)), Some((0, 52)));
    assert_eq!(read(&info(40, (2, 3), 32, 6, 0)), Some((0, 56)));
    assert_eq!(read(&info(124, (2, 3), 32, 3, 0)), Some((0, 124)));
}

#[test]
fn reads_no_header_of_another_size_or_without_its_fields() {
    assert_eq!(Header::read(&info(16, (2, 3), 24, 0, 0)), None);
    assert_eq!(Header::read(&info(40, (2, 3), 24, 0, 0)[..32]), None);
    assert_eq!(Header::read(&words(&[12, 1])), None);
    assert_eq!(Header::read(&[]), None);
}

/// The pixels of a BMP file that [`blended`] wrote, after its file header and its header of
/// 108 bytes, with the header's compression and alpha mask.
fn blended_pixels(file: &[u8]) -> (u32, u32, &[u8]) {
    let header = &file[14..];
    let field = |at: usize| u32::from_le_bytes(header[at..at + 4].try_into().unwrap());
    (field(16), field(52), &file[14 + 108..])
}

#[test]
fn blends_premultiplied_pixels_into_straight_colors_and_their_alpha() {
    // Pixels in blue, green, red and alpha, premultiplied: half-covered white, a clear pixel
    // and a clear pixel that still holds a color.
    let mut header = info(40, (3, -1), 32, 3, 0);
    header.extend(words(&[0x00FF_0000, 0x0000_FF00, 0x0000_00FF]));
    let bits = [128, 128, 128, 128, 0, 0, 0, 0, 255, 0, 0, 0];
    let file = blended(&header, &bits).unwrap();
    let (compression, alpha_mask, pixels) = blended_pixels(&file);
    assert_eq!((compression, alpha_mask), (3, 0xFF00_0000));
    assert_eq!(pixels, &[255, 255, 255, 128, 0, 0, 0, 0, 0, 0, 0, 0]);
}

#[test]
fn blends_no_bitmap_of_other_bits_or_masks() {
    assert_eq!(blended(&info(40, (1, 1), 24, 0, 0), &[0; 4]), None);
    let mut swapped = info(40, (1, 1), 32, 3, 0);
    swapped.extend(words(&[0x0000_00FF, 0x0000_FF00, 0x00FF_0000]));
    assert_eq!(blended(&swapped, &[0; 4]), None);
    // Too few bits for the pixels.
    assert_eq!(blended(&info(40, (2, 1), 32, 0, 0), &[0; 4]), None);
}
