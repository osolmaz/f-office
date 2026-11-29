//! The color conversion of JFIF (ITU-T T.871, clause 7) between RGB and YCbCr, in 16 fraction
//! bits. The forward conversion rounds Y half up and Cb and Cr half down, so that no value
//! rounds past 255; the inverse rounds each term half up and keeps the result in 0 to 255.

use crate::dct::clamp_sample;

/// The fraction bits.
const BITS: i32 = 16;
/// One half in those bits.
const HALF: i32 = 1 << (BITS - 1);
/// 128, the center of Cb and Cr, in those bits.
const CENTER: i32 = 128 << BITS;

// The coefficients of T.871 in 16 fraction bits, each rounded to the nearest unit.
/// 0.299.
const Y_R: i32 = 19595;
/// 0.587.
const Y_G: i32 = 38470;
/// 0.114.
const Y_B: i32 = 7471;
/// 0.16874.
const CB_R: i32 = 11059;
/// 0.33126.
const CB_G: i32 = 21709;
/// 0.5.
const HALF_ONE: i32 = 32768;
/// 0.41869.
const CR_G: i32 = 27439;
/// 0.08131.
const CR_B: i32 = 5329;
/// 1.402.
const R_CR: i32 = 91881;
/// 0.34414.
const G_CB: i32 = 22554;
/// 0.71414.
const G_CR: i32 = 46802;
/// 1.772.
const B_CB: i32 = 116_130;

/// The Y, Cb and Cr of a pixel.
#[must_use]
pub fn ycc([r, g, b]: [u8; 3]) -> [u8; 3] {
    let (r, g, b) = (i32::from(r), i32::from(g), i32::from(b));
    let y = (Y_R * r + Y_G * g + Y_B * b + HALF) >> BITS;
    let cb = (-CB_R * r - CB_G * g + HALF_ONE * b + CENTER + HALF - 1) >> BITS;
    let cr = (HALF_ONE * r - CR_G * g - CR_B * b + CENTER + HALF - 1) >> BITS;
    [clamp_sample(y), clamp_sample(cb), clamp_sample(cr)]
}

/// The R, G and B of a pixel from its Y, Cb and Cr, by the inverse conversion of JFIF
/// (ITU-T T.871, clause 7) in 16 fraction bits, each term rounded half up and the result kept
/// in 0 to 255.
#[must_use]
pub fn rgb([y, cb, cr]: [u8; 3]) -> [u8; 3] {
    let y = i32::from(y);
    let cb = i32::from(cb) - 128;
    let cr = i32::from(cr) - 128;
    let r = y + ((R_CR * cr + HALF) >> BITS);
    let g = y + ((-G_CB * cb - G_CR * cr + HALF) >> BITS);
    let b = y + ((B_CB * cb + HALF) >> BITS);
    [clamp_sample(r), clamp_sample(g), clamp_sample(b)]
}

#[cfg(test)]
mod tests;
