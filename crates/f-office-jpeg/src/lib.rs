//! JPEG files for F-Office: a decoder of sequential and progressive Huffman files with 8-bit
//! samples, and a baseline encoder, both written from ITU-T T.81 with the integer DCT of
//! Loeffler, Ligtenberg and Moschytz. A target's PDF writer that writes pictures again as JPEG
//! files uses them, so the decoder's samples and the encoder's coefficients follow that
//! writer's arithmetic. The picture decode takes its conversion from YCbCr to RGB ([`rgb`])
//! for the YCCK files that other decoders give it as stored.

mod color;
mod dct;
mod decode;
mod encode;
mod huffman;
mod pixels;
mod tables;

pub use color::rgb;
pub use encode::encode;

use std::fmt;

/// The values of each pixel of [`Samples`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channels {
    /// One gray value.
    Gray,
    /// Three values: R, G and B.
    Rgb,
}

impl Channels {
    /// The number of values of a pixel: 1 or 3.
    #[must_use]
    pub const fn count(self) -> usize {
        match self {
            Self::Gray => 1,
            Self::Rgb => 3,
        }
    }
}

/// The samples of an image, row by row from the top: one gray value or three values R, G and
/// B per pixel. The data always holds every pixel of the size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Samples {
    width: usize,
    height: usize,
    channels: Channels,
    data: Vec<u8>,
}

impl Samples {
    /// Samples of `width` by `height` pixels with `channels`.
    ///
    /// # Errors
    ///
    /// Returns [`SamplesError::Length`] when `data` does not hold that many pixels of that many
    /// values each.
    pub fn new(
        (width, height): (usize, usize),
        channels: Channels,
        data: Vec<u8>,
    ) -> Result<Self, SamplesError> {
        let length = width
            .checked_mul(height)
            .and_then(|pixels| pixels.checked_mul(channels.count()));
        if length != Some(data.len()) {
            return Err(SamplesError::Length);
        }
        Ok(Self {
            width,
            height,
            channels,
            data,
        })
    }

    /// Gray samples of `width` by `height` pixels.
    ///
    /// # Errors
    ///
    /// As [`Samples::new`].
    pub fn gray(size: (usize, usize), data: Vec<u8>) -> Result<Self, SamplesError> {
        Self::new(size, Channels::Gray, data)
    }

    /// RGB samples of `width` by `height` pixels.
    ///
    /// # Errors
    ///
    /// As [`Samples::new`].
    pub fn rgb(size: (usize, usize), data: Vec<u8>) -> Result<Self, SamplesError> {
        Self::new(size, Channels::Rgb, data)
    }

    /// The width in pixels.
    #[must_use]
    pub const fn width(&self) -> usize {
        self.width
    }

    /// The height in pixels.
    #[must_use]
    pub const fn height(&self) -> usize {
        self.height
    }

    /// The values of each pixel.
    #[must_use]
    pub const fn channels(&self) -> Channels {
        self.channels
    }

    /// The values, row by row from the top.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// The values, given up.
    #[must_use]
    pub fn into_data(self) -> Vec<u8> {
        self.data
    }
}

/// Why samples cannot be made ([`Samples::new`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SamplesError {
    /// The data does not hold every pixel of the size.
    Length,
}

impl fmt::Display for SamplesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length => write!(f, "the samples do not hold every pixel of their size"),
        }
    }
}

impl std::error::Error for SamplesError {}

/// Why samples cannot be written as a JPEG file ([`encode()`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncodeError {
    /// A side is 0 or above 65,535 pixels, which a frame header cannot hold (T.81 B.2.2;
    /// a height of 0 asks for a DNL segment, which the encoder does not write).
    Size,
    /// The quality is outside 1 to 100.
    Quality,
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Size => write!(f, "a side of the picture is 0 or above 65,535 pixels"),
            Self::Quality => write!(f, "the JPEG quality is outside 1 to 100"),
        }
    }
}

impl std::error::Error for EncodeError {}

/// Why a JPEG file does not decode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The file does not start as a JPEG file does.
    NotJpeg,
    /// The file ends inside a segment or before its frame, or its scans run out of data for
    /// more blocks than the frame holds.
    Truncated,
    /// A segment or the coded data breaks a rule of T.81.
    Invalid(&'static str),
    /// The file uses a part of T.81 that this decoder leaves out, such as arithmetic coding,
    /// 12-bit samples, four components or other sampling factors.
    Unsupported(&'static str),
    /// The coefficient blocks of the frame need more bytes than the caller's limit.
    Limit,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotJpeg => write!(f, "not a JPEG file"),
            Self::Truncated => write!(f, "the JPEG file is cut short"),
            Self::Invalid(what) => write!(f, "invalid JPEG {what}"),
            Self::Unsupported(what) => write!(f, "unsupported JPEG {what}"),
            Self::Limit => write!(f, "the JPEG frame needs more memory than the limit"),
        }
    }
}

impl std::error::Error for Error {}

/// Decodes a JPEG file to gray samples for one component or RGB samples for three. The
/// coefficient blocks of its frame, the decoder's largest allocation, may take at most
/// `max_bytes`.
///
/// # Errors
///
/// Returns an error when the file is not a JPEG file that this decoder reads, or when its
/// frame needs more than `max_bytes`.
pub fn decode(data: &[u8], max_bytes: u64) -> Result<Samples, Error> {
    pixels::pixels(&decode::read(data, max_bytes)?)
}

/// The quantized DCT coefficients of each component of a JPEG file, block by block over whole
/// MCUs, in natural order, with each component's sampling factors and quantization table in
/// natural order. Two files with equal coefficients and tables decode to equal samples. The
/// blocks may take at most `max_bytes`.
///
/// # Errors
///
/// Returns an error when the file is not a JPEG file that this decoder reads, or when its
/// frame needs more than `max_bytes`.
pub fn coefficients(data: &[u8], max_bytes: u64) -> Result<Vec<Coefficients>, Error> {
    let frame = decode::read(data, max_bytes)?;
    let tables: Vec<[u16; 64]> = frame.components.iter().map(|c| frame.table(c)).collect();
    Ok(frame
        .components
        .into_iter()
        .zip(tables)
        .map(|(c, table)| Coefficients {
            sampling: c.sampling,
            table,
            blocks: c.blocks,
        })
        .collect())
}

/// The coefficients of one component.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Coefficients {
    /// The horizontal and vertical sampling factors.
    pub sampling: (usize, usize),
    /// The quantization table in natural order.
    pub table: [u16; 64],
    /// The quantized coefficients of each block in natural order.
    pub blocks: Vec<[i32; 64]>,
}

#[cfg(test)]
mod tests;
