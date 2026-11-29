//! A baseline sequential JPEG encoder (T.81 Annex F.1) with the tables of Annex K.
//!
//! A color image becomes Y, Cb and Cr, with Cb and Cr halved across and down (4:2:0). Each
//! plane is filled out to whole blocks by repeating its last column and row (T.81 A.2.4). Cb
//! and Cr are filled out at full size to twice the width of their blocks and to an even
//! height, and then each 2 by 2 group becomes its mean, rounded down in even columns and up
//! in odd ones, so that rounding does not drift one way. A Y block that an MCU holds past the
//! image's blocks has only a DC coefficient, that of the block before it in the MCU.
//!
//! The quantizer divides each coefficient by its table value and rounds half away from zero.

use crate::huffman::Writer;
use crate::tables::{self, AC_CHROMA, AC_LUMA, DC_CHROMA, DC_LUMA, Spec, ZIGZAG};
use crate::{Channels, EncodeError, Samples, color, dct};

/// A plane of samples.
struct Plane {
    data: Vec<u8>,
    width: usize,
    height: usize,
}

impl Plane {
    /// The plane filled out to `width` by `height` by repeating its last column and row.
    fn padded(&self, (width, height): (usize, usize)) -> Self {
        let mut data = Vec::with_capacity(width * height);
        for y in 0..height {
            let row = y.min(self.height - 1) * self.width;
            data.extend((0..width).map(|x| {
                self.data
                    .get(row + x.min(self.width - 1))
                    .copied()
                    .unwrap_or(0)
            }));
        }
        Self {
            data,
            width,
            height,
        }
    }

    /// The mean of each 2 by 2 group of a plane of even size, rounded down in even output
    /// columns and up in odd ones.
    fn halved(&self) -> Self {
        let (width, height) = (self.width / 2, self.height / 2);
        let at =
            |x: usize, y: usize| u32::from(self.data.get(y * self.width + x).copied().unwrap_or(0));
        let mut data = Vec::with_capacity(width * height);
        for y in 0..height {
            data.extend((0..width).map(|x| {
                let sum = at(2 * x, 2 * y)
                    + at(2 * x + 1, 2 * y)
                    + at(2 * x, 2 * y + 1)
                    + at(2 * x + 1, 2 * y + 1);
                let bias = if x % 2 == 0 { 1 } else { 2 };
                u8::try_from((sum + bias) >> 2).unwrap_or(u8::MAX)
            }));
        }
        Self {
            data,
            width,
            height,
        }
    }

    /// The quantized coefficients of the plane's blocks, row by row; the plane is a whole
    /// number of blocks across and down.
    fn blocks(&self, table: &[u16; 64]) -> Vec<[i32; 64]> {
        let (across, down) = (self.width / 8, self.height / 8);
        let mut out = Vec::with_capacity(across * down);
        for by in 0..down {
            for bx in 0..across {
                let mut samples = [0; 64];
                for (i, slot) in samples.iter_mut().enumerate() {
                    let at = (by * 8 + i / 8) * self.width + bx * 8 + i % 8;
                    *slot = i32::from(self.data.get(at).copied().unwrap_or(0)) - 128;
                }
                out.push(quantize(&dct::forward(&samples), table));
            }
        }
        out
    }
}

/// Coefficients of the forward DCT, which are 8 times those of T.81, divided by the table's
/// values and rounded half away from zero.
fn quantize(coefficients: &[i32; 64], table: &[u16; 64]) -> [i32; 64] {
    let mut out = [0; 64];
    for ((slot, &c), &q) in out.iter_mut().zip(coefficients).zip(table) {
        let divisor = i32::from(q) * 8;
        let magnitude = (c.abs() + divisor / 2) / divisor;
        *slot = if c < 0 { -magnitude } else { magnitude };
    }
    out
}

/// The size category of a value (T.81 F.1.2.1.1).
fn category(value: i32) -> u32 {
    value.unsigned_abs().bit_width()
}

/// The codes of one table.
type Codes = [(u16, u8); 256];

/// Writes the code of a symbol.
fn put_symbol(writer: &mut Writer, codes: &Codes, symbol: u32) {
    let (code, length) = codes
        .get(usize::try_from(symbol).unwrap_or(0))
        .copied()
        .unwrap_or((0, 0));
    writer.put(u32::from(code), u32::from(length));
}

/// Writes the low bits of a value of a size category: the value itself when positive, else
/// the value less 1 (T.81 F.1.2.1.1).
fn put_value(writer: &mut Writer, value: i32, size: u32) {
    let bits = if value < 0 { value - 1 } else { value };
    writer.put(bits.cast_unsigned() & ((1 << size) - 1), size);
}

/// Writes a block's DC difference and its AC coefficients (T.81 F.1.2).
fn put_block(
    writer: &mut Writer,
    block: &[i32; 64],
    prediction: &mut i32,
    (dc, ac): (&Codes, &Codes),
) {
    let difference = block[0] - *prediction;
    *prediction = block[0];
    let size = category(difference);
    put_symbol(writer, dc, size);
    put_value(writer, difference, size);
    let mut run = 0;
    for &natural in ZIGZAG.iter().skip(1) {
        let value = block.get(natural).copied().unwrap_or(0);
        if value == 0 {
            run += 1;
            continue;
        }
        while run > 15 {
            put_symbol(writer, ac, 0xF0);
            run -= 16;
        }
        let size = category(value);
        put_symbol(writer, ac, (run << 4) | size);
        put_value(writer, value, size);
        run = 0;
    }
    if run > 0 {
        put_symbol(writer, ac, 0);
    }
}

/// Appends a marker segment.
fn segment(out: &mut Vec<u8>, marker: u8, body: &[u8]) {
    out.extend([0xFF, marker]);
    out.extend(
        u16::try_from(body.len() + 2)
            .unwrap_or(u16::MAX)
            .to_be_bytes(),
    );
    out.extend(body);
}

/// Appends a DHT segment of one table.
fn huffman_segment(out: &mut Vec<u8>, class_and_id: u8, spec: &Spec) {
    let mut body = vec![class_and_id];
    body.extend(spec.counts);
    body.extend(spec.symbols);
    segment(out, 0xC4, &body);
}

/// A table's values in zigzag order, as a DQT segment holds them, after its identifier.
fn quantization_body(id: u8, table: &[u16; 64]) -> Vec<u8> {
    let mut body = vec![id];
    body.extend(ZIGZAG.iter().map(|&natural| {
        let value = table.get(natural).copied().unwrap_or(1);
        u8::try_from(value).unwrap_or(u8::MAX)
    }));
    body
}

/// The coded planes of an image: the Y blocks with their count across and down, and the Cb
/// and Cr blocks over whole MCUs.
struct Coded {
    luma: Vec<[i32; 64]>,
    luma_blocks: (usize, usize),
    chroma: Vec<Vec<[i32; 64]>>,
    mcus: (usize, usize),
}

/// The planes of an image coded at a quality.
fn coded(samples: &Samples, quality: u8) -> Coded {
    let (width, height) = (samples.width, samples.height);
    let color = samples.channels == Channels::Rgb;
    let count = samples.channels.count();
    let mut planes: Vec<Vec<u8>> = vec![Vec::with_capacity(width * height); count];
    for pixel in samples.data.chunks_exact(count) {
        let values = match *pixel {
            [r, g, b] => color::ycc([r, g, b]).to_vec(),
            _ => pixel.to_vec(),
        };
        for (plane, value) in planes.iter_mut().zip(values) {
            plane.push(value);
        }
    }
    let factor = if color { 2 } else { 1 };
    let mcus = (width.div_ceil(8 * factor), height.div_ceil(8 * factor));
    let luma_blocks = (width.div_ceil(8), height.div_ceil(8));
    let mut planes = planes.into_iter().map(|data| Plane {
        data,
        width,
        height,
    });
    let luma = planes.next().map_or_default(|p| {
        p.padded((luma_blocks.0 * 8, luma_blocks.1 * 8))
            .blocks(&tables::luma(quality))
    });
    let chroma_table = tables::chroma(quality);
    let chroma = planes
        .map(|p| {
            let half = p.padded((mcus.0 * 16, height.div_ceil(2) * 2)).halved();
            half.padded((mcus.0 * 8, mcus.1 * 8)).blocks(&chroma_table)
        })
        .collect();
    Coded {
        luma,
        luma_blocks,
        chroma,
        mcus,
    }
}

/// The header of the file up to the scan: SOI, JFIF, DQT, SOF0, DHT and SOS.
fn header(samples: &Samples, (width, height): (u16, u16), quality: u8) -> Vec<u8> {
    let color = samples.channels == Channels::Rgb;
    let mut out = vec![0xFF, 0xD8];
    segment(&mut out, 0xE0, b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0");
    let mut tables = quantization_body(0, &tables::luma(quality));
    if color {
        tables.extend(quantization_body(1, &tables::chroma(quality)));
    }
    segment(&mut out, 0xDB, &tables);
    let mut frame = vec![8];
    frame.extend(height.to_be_bytes());
    frame.extend(width.to_be_bytes());
    if color {
        frame.extend([3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1]);
    } else {
        frame.extend([1, 1, 0x11, 0]);
    }
    segment(&mut out, 0xC0, &frame);
    huffman_segment(&mut out, 0x00, &DC_LUMA);
    huffman_segment(&mut out, 0x10, &AC_LUMA);
    if color {
        huffman_segment(&mut out, 0x01, &DC_CHROMA);
        huffman_segment(&mut out, 0x11, &AC_CHROMA);
        segment(&mut out, 0xDA, &[3, 1, 0x00, 2, 0x11, 3, 0x11, 0, 63, 0]);
    } else {
        segment(&mut out, 0xDA, &[1, 1, 0x00, 0, 63, 0]);
    }
    out
}

/// Encodes 8-bit gray or RGB samples as a baseline JPEG file with the tables of T.81 Annex K,
/// the quantization tables scaled to `quality` (1 to 100), and Cb and Cr halved across and
/// down for color.
///
/// # Errors
///
/// Returns [`EncodeError::Size`] when a side is 0 or above 65,535 pixels, which a frame header
/// cannot hold, and [`EncodeError::Quality`] for a quality outside 1 to 100.
pub fn encode(samples: &Samples, quality: u8) -> Result<Vec<u8>, EncodeError> {
    let side = |pixels: usize| u16::try_from(pixels).ok().filter(|&side| side > 0);
    let (Some(width), Some(height)) = (side(samples.width), side(samples.height)) else {
        return Err(EncodeError::Size);
    };
    if !(1..=100).contains(&quality) {
        return Err(EncodeError::Quality);
    }
    let coded = coded(samples, quality);
    let luma_codes = (
        &tables::codes(&DC_LUMA.counts, DC_LUMA.symbols),
        &tables::codes(&AC_LUMA.counts, AC_LUMA.symbols),
    );
    let chroma_codes = (
        &tables::codes(&DC_CHROMA.counts, DC_CHROMA.symbols),
        &tables::codes(&AC_CHROMA.counts, AC_CHROMA.symbols),
    );
    let factor = if coded.chroma.is_empty() { 1 } else { 2 };
    let mut writer = Writer::default();
    let mut predictions = [0; 3];
    for my in 0..coded.mcus.1 {
        for mx in 0..coded.mcus.0 {
            let mut before = 0;
            for (bx, by) in (0..factor)
                .flat_map(|y| (0..factor).map(move |x| (mx * factor + x, my * factor + y)))
            {
                let (across, down) = coded.luma_blocks;
                let block = if bx < across && by < down {
                    coded.luma.get(by * across + bx).copied().unwrap_or([0; 64])
                } else {
                    let mut dummy = [0; 64];
                    dummy[0] = before;
                    dummy
                };
                before = block[0];
                put_block(&mut writer, &block, &mut predictions[0], luma_codes);
            }
            for (plane, prediction) in coded.chroma.iter().zip(predictions.iter_mut().skip(1)) {
                let block = plane
                    .get(my * coded.mcus.0 + mx)
                    .copied()
                    .unwrap_or([0; 64]);
                put_block(&mut writer, &block, prediction, chroma_codes);
            }
        }
    }
    let mut out = header(samples, (width, height), quality);
    out.extend(writer.finish());
    out.extend([0xFF, 0xD9]);
    Ok(out)
}

#[cfg(test)]
mod tests;
