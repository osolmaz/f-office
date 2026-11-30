//! Decoding the images of a display list into pixels.

use f_office_paint::{Image, ImageFault};
use image::RgbaImage;
use image::imageops::{self, FilterType};
use vello_cpu::peniko::ImageAlphaType;
use vello_cpu::{PixelMetadata, Pixmap};

/// Decodes an image into straight RGBA pixels with the picture decode
/// ([`f_office_paint::decode`]), and applies its picture opacity to their alpha.
pub(crate) fn decode(image: &Image) -> Result<RgbaImage, ImageFault> {
    let mut pixels = f_office_paint::decode(image)?;
    let whole = f_office_units::scale::DRAWING_WHOLE;
    let opacity = image.opacity.share();
    if opacity != whole {
        for pixel in pixels.pixels_mut() {
            let alpha = (i64::from(pixel[3]) * opacity + whole / 2) / whole;
            pixel[3] = u8::try_from(alpha).map_err(|_| ImageFault::Data)?;
        }
    }
    Ok(pixels)
}

/// Scales decoded pixels down to at most `width` by `height` pixels, and returns them as a
/// pixmap for `vello_cpu`.
///
/// A side that is not longer than its target keeps its length, and the rasterizer's bilinear
/// sampling stretches it. A longer side is scaled down first, because bilinear sampling reads
/// only the pixels next to each sample point and would skip most pixels of a much larger image.
/// The linear filter of [`imageops::resize`] widens with the scale, so every pixel counts.
///
/// The pixels are premultiplied by their alpha before they are scaled, so that the color of a
/// transparent pixel, which does not show, does not bleed into its neighbors. Two copies of
/// one picture that differ only there, such as a PNG file that keeps white under its
/// transparent pixels and the same picture in a PDF that keeps black there, then draw the
/// same.
///
/// Returns [`ImageFault::Limit`] when a side of the result is longer than 65,535 pixels, which
/// `vello_cpu` cannot hold.
pub(crate) fn pixmap(
    mut pixels: RgbaImage,
    (width, height): (u32, u32),
) -> Result<Pixmap, ImageFault> {
    premultiply(&mut pixels);
    let (own_width, own_height) = pixels.dimensions();
    let size = (own_width.min(width.max(1)), own_height.min(height.max(1)));
    let (Ok(width), Ok(height)) = (u16::try_from(size.0), u16::try_from(size.1)) else {
        return Err(ImageFault::Limit);
    };
    let scaled = if size == (own_width, own_height) {
        pixels
    } else {
        imageops::resize(&pixels, size.0, size.1, FilterType::Triangle)
    };
    let metadata = PixelMetadata::new(ImageAlphaType::AlphaPremultiplied, true);
    Ok(Pixmap::from_parts(
        scaled.into_raw(),
        width,
        height,
        metadata,
    ))
}

/// Multiplies the color channels of each pixel by its alpha, rounded to the nearest value.
fn premultiply(pixels: &mut RgbaImage) {
    for pixel in pixels.pixels_mut() {
        let alpha = u16::from(pixel[3]);
        for channel in &mut pixel.0[..3] {
            let value = (u16::from(*channel) * alpha + 127) / 255;
            *channel = u8::try_from(value).unwrap_or(u8::MAX);
        }
    }
}

#[cfg(test)]
mod tests {
    use f_office_paint::{
        Image, ImageFault, ImageFormat, InkConversion, converts_inks, decode_file,
    };
    use image::{GrayImage, ImageFormat as Encoding, Rgba, RgbaImage};

    use super::{decode, pixmap};
    use f_office_paint::testing::{cmyk_jpeg, cmyk_profile, encoded, palette_tiff};

    #[test]
    fn grayscale_preserves_source_alpha_and_each_uses_color() {
        let source = RgbaImage::from_fn(4, 1, |x, _| {
            Rgba([19, 67, 139, [0, 32, 96, 224][x as usize]])
        });
        let original = encoded(source.clone(), Encoding::Png).unwrap();
        let mut gray = original.clone();
        gray.color = f_office_paint::ImageColor::Gray709;
        assert_eq!(decode(&original).unwrap(), source);
        let decoded = decode(&gray).unwrap();
        for (pixel, alpha) in decoded.pixels().zip([0, 32, 96, 224]) {
            assert_eq!(pixel.0, [61, 61, 61, alpha]);
        }
        gray.opacity = f_office_paint::Opacity::clamped(50_000);
        assert_eq!(decode(&gray).unwrap().get_pixel(2, 0).0, [61, 61, 61, 48]);
        let mut again = encoded(decoded.clone(), Encoding::Png).unwrap();
        again.color = gray.color.clone();
        assert_eq!(decode(&again).unwrap(), decoded);
        let mut jpeg = encoded(source, Encoding::Jpeg).unwrap();
        jpeg.color = gray.color;
        assert!(
            decode(&jpeg)
                .unwrap()
                .pixels()
                .all(|p| { p[0] == p[1] && p[1] == p[2] && p[3] == 255 })
        );
    }

    #[test]
    fn decodes_pictures_but_not_metafiles() {
        let pixels = RgbaImage::from_pixel(4, 2, Rgba([0, 0, 0, 255]));
        let encodings = [
            Encoding::Png,
            Encoding::Jpeg,
            Encoding::Gif,
            Encoding::Bmp,
            Encoding::Tiff,
        ];
        for encoding in encodings {
            let image = encoded(pixels.clone(), encoding).unwrap();
            let decoded = decode(&image).unwrap();
            assert_eq!(decoded.dimensions(), (4, 2), "{encoding:?}");
            assert!(decoded.pixels().all(|p| p.0[0] < 16 && p.0[3] == 255));
        }
        // Data that is not of its format does not decode.
        let gif = Image {
            format: ImageFormat::Gif,
            ..encoded(pixels.clone(), Encoding::Png).unwrap()
        };
        assert_eq!(decode(&gif), Err(ImageFault::Data));
        let emf = Image {
            format: ImageFormat::Emf,
            ..encoded(pixels.clone(), Encoding::Png).unwrap()
        };
        assert_eq!(decode(&emf), Err(ImageFault::Format));
        let broken = Image::new(b"\x89PNG\r\n\x1a\nbroken".to_vec());
        assert_eq!(decode(&broken), Err(ImageFault::Data));
    }

    #[test]
    fn decodes_tiff_files_of_8_bit_palette_pixels_through_their_color_map() {
        // Two by two pixels with the indices 0, 1, 2 and 255. Index 1 is full red, index 2
        // half green, which rounds to 128 (32,768 × 255 / 65,535 = 127.502), and index 255
        // blue at 200 × 257.
        let mut color_map = vec![0_u16; 768];
        color_map[1] = 65_535;
        color_map[256 + 2] = 32_768;
        color_map[512 + 255] = 200 * 257;
        let indices = [0, 1, 2, 255];
        let tiff = palette_tiff((2, 2), 8, &indices, Some(&color_map)).unwrap();
        let image = Image::new(tiff);
        assert_eq!(image.format, ImageFormat::Tiff);
        let pixels = decode(&image).unwrap();
        assert_eq!(pixels.dimensions(), (2, 2));
        assert_eq!(
            pixels.into_raw(),
            [0, 0, 0, 255, 255, 0, 0, 255, 0, 128, 0, 255, 0, 0, 200, 255]
        );
        // Indices of 4 bits, a ColorMap of another length, or none, stay data that does not
        // decode.
        let four_bits = palette_tiff((2, 2), 4, &[0x01, 0x2F], Some(&[0; 48])).unwrap();
        let short = palette_tiff((2, 2), 8, &indices, Some(&color_map[..767])).unwrap();
        let without = palette_tiff((2, 2), 8, &indices, None).unwrap();
        for file in [four_bits, short, without] {
            assert_eq!(decode(&Image::new(file)), Err(ImageFault::Data));
        }
    }

    #[test]
    fn the_limit_counts_the_rgba_pixels_that_the_decode_keeps() {
        // A gray picture of 512 by 512 pixels: its decoder keeps 1 byte a pixel, and the
        // picture decode 4, so a limit between the two refuses it as over the limit.
        let gray = encoded(GrayImage::new(512, 512), Encoding::Png).unwrap();
        let gray_bytes = gray.load_bytes().unwrap();
        let rgba_bytes = 512 * 512 * 4;
        let decoded = decode_file(&gray_bytes, ImageFormat::Png, rgba_bytes).unwrap();
        assert_eq!(decoded.as_bytes().len(), 512 * 512);
        assert_eq!(
            decode_file(&gray_bytes, ImageFormat::Png, rgba_bytes - 1).err(),
            Some(ImageFault::Limit)
        );
        assert_eq!(
            ImageFault::Limit.to_string(),
            "it is larger than the output's limits"
        );
    }

    #[test]
    fn scales_only_the_sides_that_are_too_long() {
        let pixels = RgbaImage::from_pixel(8, 4, Rgba([10, 20, 30, 255]));
        let same = pixmap(pixels.clone(), (100, 100)).unwrap();
        assert_eq!((same.width(), same.height()), (8, 4));
        let narrow = pixmap(pixels.clone(), (2, 100)).unwrap();
        assert_eq!((narrow.width(), narrow.height()), (2, 4));
        let point = pixmap(pixels, (0, 0)).unwrap();
        assert_eq!((point.width(), point.height()), (1, 1));
        let long = RgbaImage::new(65_536, 1);
        assert!(matches!(
            pixmap(long, (u32::MAX, 1)),
            Err(ImageFault::Limit)
        ));
    }

    #[test]
    fn scales_without_the_colors_of_transparent_pixels() {
        // A blue picture whose right half is transparent, once with white and once with black
        // under the transparent pixels, scaled to half its width.
        let picture = |hidden: u8| {
            RgbaImage::from_fn(8, 2, |x, _| {
                if x < 4 {
                    Rgba([27, 66, 151, 255])
                } else {
                    Rgba([hidden, hidden, hidden, 0])
                }
            })
        };
        let white = pixmap(picture(255), (4, 2)).unwrap();
        let black = pixmap(picture(0), (4, 2)).unwrap();
        assert_eq!(white.data_as_u8_slice(), black.data_as_u8_slice());
    }

    /// A CMYK profile in which each ink changes the color: L falls with each ink and most with
    /// black, and a and b move with cyan, magenta and yellow.
    fn inks_profile() -> Vec<u8> {
        cmyk_profile(|full| {
            let [c, m, y, k] = full.map(u8::from);
            [
                255 - 30 * (c + m + y) - 128 * k,
                128 + 40 * m - 40 * c,
                128 + 50 * y - 20 * (c + m),
            ]
        })
        .unwrap()
    }

    /// The R, G and B of the middle pixel of a JPEG file.
    fn middle(file: Vec<u8>) -> [u8; 3] {
        let [r, g, b, _] = decode(&Image::new(file)).unwrap().get_pixel(3, 3).0;
        [r, g, b]
    }

    #[test]
    fn a_cmyk_jpeg_file_decodes_through_its_profile() {
        let profile = inks_profile();
        // No ink is the profile's white, L 100.
        let paper = middle(cmyk_jpeg([255; 4], 0, Some(&profile)).unwrap());
        assert!(paper.iter().all(|&value| value >= 253), "{paper:?}");
        // Full black alone is L 49.8 with no color, 118 in sRGB.
        let black = middle(cmyk_jpeg([255, 255, 255, 0], 0, Some(&profile)).unwrap());
        assert!(black.iter().all(|&v| v.abs_diff(118) <= 2), "{black:?}");
        // The plain conversion makes it black: without a profile, with a profile that does not
        // read, and with a profile of another color space.
        let plain = middle(cmyk_jpeg([255, 255, 255, 0], 0, None).unwrap());
        assert!(plain.iter().all(|&value| value <= 2), "{plain:?}");
        let broken = cmyk_jpeg([255, 255, 255, 0], 0, Some(b"no profile")).unwrap();
        assert_eq!(middle(broken), plain);
        let mut gray = profile;
        gray.splice(16..20, *b"GRAY");
        let other = cmyk_jpeg([255, 255, 255, 0], 0, Some(&gray)).unwrap();
        assert_eq!(middle(other), plain);
    }

    #[test]
    fn a_ycck_jpeg_file_decodes_as_the_cmyk_file_of_its_inks() {
        let profile = inks_profile();
        // The inks 60, 100, 140 and 20: their complements as CMYK, and as YCCK the YCbCr of
        // R, G and B 60, 100 and 140 (ITU-T T.871, clause 7) with black's complement.
        let cmyk = middle(cmyk_jpeg([195, 155, 115, 235], 0, Some(&profile)).unwrap());
        let ycck = middle(cmyk_jpeg([93, 155, 105, 235], 2, Some(&profile)).unwrap());
        for (one, other) in cmyk.iter().zip(ycck) {
            assert!(one.abs_diff(other) <= 2, "{cmyk:?} {ycck:?}");
        }
        let plain = middle(cmyk_jpeg([93, 155, 105, 235], 2, None).unwrap());
        assert!(
            plain
                .iter()
                .zip(ycck)
                .any(|(one, other)| one.abs_diff(other) > 10)
        );
    }

    /// The image of a file whose inks convert through the ink table.
    fn through_table(file: Vec<u8>) -> Image {
        Image {
            inks: InkConversion::InkTable,
            ..Image::new(file)
        }
    }

    /// The R, G and B of the middle pixel of a JPEG file whose inks convert through the ink
    /// table.
    fn middle_through_table(file: Vec<u8>) -> [u8; 3] {
        let [r, g, b, _] = decode(&through_table(file)).unwrap().get_pixel(3, 3).0;
        [r, g, b]
    }

    #[test]
    fn the_ink_table_converts_each_file_of_four_components_whatever_its_profile() {
        let profile = inks_profile();
        // No ink, full black alone and full cyan alone, stored as their complements: the
        // table's colors of those amounts, with the profile and without it.
        let colors = [
            ([255; 4], [255, 255, 253]),
            ([255, 255, 255, 0], [23, 23, 23]),
            ([0, 255, 255, 255], [0, 158, 214]),
        ];
        for (stored, expected) in colors {
            for embedded in [None, Some(profile.as_slice())] {
                let file = cmyk_jpeg(stored, 0, embedded).unwrap();
                assert_eq!(middle_through_table(file), expected, "{stored:?}");
            }
        }
        // A YCCK file converts as the CMYK file of its inks.
        let cmyk = middle_through_table(cmyk_jpeg([195, 155, 115, 235], 0, None).unwrap());
        let ycck = middle_through_table(cmyk_jpeg([93, 155, 105, 235], 2, Some(&profile)).unwrap());
        for (one, other) in cmyk.iter().zip(ycck) {
            assert!(one.abs_diff(other) <= 2, "{cmyk:?} {ycck:?}");
        }
    }

    #[test]
    fn the_ink_table_leaves_other_files_as_they_are() {
        let pixels = RgbaImage::from_fn(8, 8, |x, y| {
            let x = u8::try_from(x * 30).unwrap();
            let y = u8::try_from(y * 30).unwrap();
            Rgba([x, y, 200, 255])
        });
        for encoding in [Encoding::Jpeg, Encoding::Png] {
            let file = encoded(pixels.clone(), encoding).unwrap();
            let table = through_table(file.load_bytes().unwrap().to_vec());
            assert_eq!(decode(&table).unwrap(), decode(&file).unwrap());
            assert!(!converts_inks(&table));
        }
        let cmyk = cmyk_jpeg([255; 4], 0, None).unwrap();
        assert!(converts_inks(&through_table(cmyk.clone())));
        assert!(converts_inks(&Image::new(cmyk)));
    }
}
