//! Rendered images.

use std::fmt;

use vello_cpu::peniko::ImageAlphaType;

/// An image in 8-bit RGBA, row by row from the top left corner. Its data holds four bytes for
/// each pixel of its size, no more and no fewer ([`Pixmap::new`]).
///
/// Every pixel is opaque, because pages are drawn on a white background with opaque colors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pixmap {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

/// An image in 8-bit gray, row by row from the top left corner. 0 is black and 255 is white.
/// Its data holds one byte for each pixel of its size, no more and no fewer
/// ([`GrayPixmap::new`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrayPixmap {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

/// Why pixel data does not make an image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PixmapError {
    /// The data does not hold the bytes of every pixel of the size, or holds more.
    Length,
}

impl fmt::Display for PixmapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length => f.write_str("the pixel data does not hold the pixels of its size"),
        }
    }
}

impl std::error::Error for PixmapError {}

/// Whether `data` holds `per_pixel` bytes for each pixel of a `width` by `height` image.
fn fits(width: u32, height: u32, per_pixel: usize, data: &[u8]) -> Result<(), PixmapError> {
    let pixels = usize::try_from(width)
        .ok()
        .zip(usize::try_from(height).ok())
        .and_then(|(width, height)| width.checked_mul(height)?.checked_mul(per_pixel));
    if pixels == Some(data.len()) {
        Ok(())
    } else {
        Err(PixmapError::Length)
    }
}

impl Pixmap {
    /// An image of `width` by `height` pixels whose `data` holds four bytes for each pixel, in
    /// the order red, green, blue, alpha.
    ///
    /// # Errors
    ///
    /// Returns [`PixmapError::Length`] when `data` holds more or fewer bytes.
    pub fn new(width: u32, height: u32, data: Vec<u8>) -> Result<Self, PixmapError> {
        fits(width, height, 4, &data)?;
        Ok(Self {
            width,
            height,
            data,
        })
    }

    /// The page image that the renderer drew into `target`, with its alpha not multiplied
    /// into its colors. It cannot fail: every pixmap of the renderer holds one pixel for each
    /// pixel of its width and height, however it was made, so its four bytes per pixel fill the
    /// size.
    pub(crate) fn drawn(target: vello_cpu::Pixmap) -> Self {
        Self {
            width: target.width().into(),
            height: target.height().into(),
            data: target.take_rgba8(ImageAlphaType::Alpha),
        }
    }

    /// Width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Four bytes per pixel, in the order red, green, blue, alpha.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Converts the image to gray with the luma weights of ITU-R BT.601, which are 0.299 for
    /// red, 0.587 for green and 0.114 for blue, rounded to the nearest value. Alpha is ignored.
    /// The data holds whole pixels only, so each pixel gives one gray byte.
    #[must_use]
    pub fn to_gray(&self) -> GrayPixmap {
        GrayPixmap {
            width: self.width,
            height: self.height,
            data: self
                .data
                .as_chunks::<4>()
                .0
                .iter()
                .map(|&[r, g, b, _]| luma(r, g, b))
                .collect(),
        }
    }
}

impl GrayPixmap {
    /// An image of `width` by `height` pixels whose `data` holds one byte for each pixel.
    ///
    /// # Errors
    ///
    /// Returns [`PixmapError::Length`] when `data` holds more or fewer bytes.
    pub fn new(width: u32, height: u32, data: Vec<u8>) -> Result<Self, PixmapError> {
        fits(width, height, 1, &data)?;
        Ok(Self {
            width,
            height,
            data,
        })
    }

    /// Width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// One byte per pixel.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// The bytes of the pixels, one per pixel, without the image's size.
    #[must_use]
    pub fn into_data(self) -> Vec<u8> {
        self.data
    }
}

/// The gray of a color with the luma weights of ITU-R BT.601, 0.299 for red, 0.587 for green
/// and 0.114 for blue, rounded to the nearest value: the one gray of every page image.
#[must_use]
pub fn luma(r: u8, g: u8, b: u8) -> u8 {
    let weighted = 299 * u32::from(r) + 587 * u32::from(g) + 114 * u32::from(b);
    u8::try_from((weighted + 500) / 1000).unwrap_or(u8::MAX)
}

#[cfg(test)]
mod tests {
    use super::{GrayPixmap, Pixmap, PixmapError, luma};

    #[test]
    fn converts_colors_to_gray() {
        assert_eq!(luma(0, 0, 0), 0);
        assert_eq!(luma(255, 255, 255), 255);
        assert_eq!(luma(255, 0, 0), 76);
        assert_eq!(luma(0, 255, 0), 150);
        assert_eq!(luma(0, 0, 255), 29);
    }

    #[test]
    fn converts_to_gray_with_rounded_luma() {
        let data = [
            [255, 255, 255, 255],
            [0, 0, 0, 255],
            [255, 0, 0, 255],
            [0, 255, 0, 255],
            [0, 0, 255, 255],
            [128, 128, 128, 255],
        ]
        .concat();
        let pixmap = Pixmap::new(3, 2, data).unwrap();
        let expected = GrayPixmap::new(3, 2, vec![255, 0, 76, 150, 29, 128]).unwrap();
        assert_eq!(pixmap.to_gray(), expected);
    }

    #[test]
    fn makes_images_of_data_that_holds_every_pixel_once() {
        assert!(Pixmap::new(2, 1, vec![0; 8]).is_ok());
        assert!(GrayPixmap::new(2, 1, vec![0; 2]).is_ok());
        assert!(Pixmap::new(0, 0, Vec::new()).is_ok());
    }

    #[test]
    fn refuses_a_tail_a_missing_pixel_an_extra_pixel_and_an_overflow() {
        for length in [9, 7, 4, 12] {
            assert_eq!(Pixmap::new(2, 1, vec![0; length]), Err(PixmapError::Length));
        }
        for length in [1, 3] {
            assert_eq!(
                GrayPixmap::new(2, 1, vec![0; length]),
                Err(PixmapError::Length)
            );
        }
        let overflow = Pixmap::new(u32::MAX, u32::MAX, Vec::new());
        assert_eq!(overflow, Err(PixmapError::Length));
    }
}
