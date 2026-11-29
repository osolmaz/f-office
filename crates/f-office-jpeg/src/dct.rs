//! The 8 by 8 discrete cosine transform of T.81 (A.3.3) in integers, by the factorization of
//! Loeffler, Ligtenberg and Moschytz ("Practical fast 1-D DCT algorithms with 11
//! multiplications", ICASSP 1989): each 8-point transform is an even part of a 4-point
//! transform and a rotation of 2 multiplications, and an odd part of 4 rotations that share 12
//! multiplications by constants.
//!
//! The constants are the factorization's products of sqrt(2) and the cosines
//! c(k) = cos(k pi / 16), in 13 fraction bits. Rows and columns are transformed in turn, the
//! first pass keeping 2 more fraction bits, and every shift rounds half up. The forward
//! transform gives 8 times the coefficients of A.3.3, so that the quantizer divides by 8 times
//! the table value; the inverse transform takes the coefficients as they are.
//!
//! The forward transform computes in `i32`, on the samples of an image that F-Office encodes.
//! The inverse transform computes in `i64`, because its coefficients come from a file: each
//! pass makes the largest magnitude at most 178,219 times larger (the sum of the magnitudes of
//! the constants on the longest path of `inverse_8`, in 2^13 units), so a coefficient of any
//! `i32` value stays below 2^49 after the first pass and below 2^55 after the second. For a
//! block whose sums stay inside `i32`, both widths give the same samples.

use std::ops::{Add, Mul, Neg, Shl, Shr, Sub};

/// The integer types that the transform computes in: `i32` for the forward transform and
/// `i64` for the inverse transform.
trait Lane:
    Copy
    + Default
    + From<i32>
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Neg<Output = Self>
    + Shl<i32, Output = Self>
    + Shr<i32, Output = Self>
{
}

impl Lane for i32 {}
impl Lane for i64 {}

/// The fraction bits of the constants.
const BITS: i32 = 13;
/// The extra fraction bits that the first pass keeps.
const PASS: i32 = 2;

/// sqrt(2) (-c1 + c3 + c5 - c7), times 2^13.
const C_0_298: i32 = 2446;
/// sqrt(2) (c3 - c5), times 2^13.
const C_0_390: i32 = 3196;
/// sqrt(2) c6, times 2^13.
const C_0_541: i32 = 4433;
/// sqrt(2) (c2 - c6), times 2^13.
const C_0_765: i32 = 6270;
/// sqrt(2) (c3 - c7), times 2^13.
const C_0_899: i32 = 7373;
/// sqrt(2) c3, times 2^13.
const C_1_175: i32 = 9633;
/// sqrt(2) (c1 + c3 - c5 - c7), times 2^13.
const C_1_501: i32 = 12299;
/// sqrt(2) (c2 + c6), times 2^13.
const C_1_847: i32 = 15137;
/// sqrt(2) (c3 + c5), times 2^13.
const C_1_961: i32 = 16069;
/// sqrt(2) (c1 + c3 - c5 + c7), times 2^13.
const C_2_053: i32 = 16819;
/// sqrt(2) (c1 + c3), times 2^13.
const C_2_562: i32 = 20995;
/// sqrt(2) (c1 + c3 + c5 - c7), times 2^13.
const C_3_072: i32 = 25172;

/// `x` divided by 2^n, rounded half up.
fn shift_round<T: Lane>(x: T, n: i32) -> T {
    (x + (T::from(1) << (n - 1))) >> n
}

/// The rotations of the odd part, shared by both directions: from the four odd inputs
/// (`a`, `b`, `c`, `d` for the differences of samples 3 and 4, 2 and 5, 1 and 6, 0 and 7, or
/// for coefficients 7, 5, 3 and 1), the four odd outputs in 2^13 units.
fn odd<T: Lane>([a, b, c, d]: [T; 4]) -> [T; 4] {
    let constant = <T as From<i32>>::from;
    let z5 = (a + b + c + d) * constant(C_1_175);
    let z1 = -(a + d) * constant(C_0_899);
    let z2 = -(b + c) * constant(C_2_562);
    let z3 = -(a + c) * constant(C_1_961) + z5;
    let z4 = -(b + d) * constant(C_0_390) + z5;
    [
        a * constant(C_0_298) + z1 + z3,
        b * constant(C_2_053) + z2 + z4,
        c * constant(C_3_072) + z2 + z3,
        d * constant(C_1_501) + z1 + z4,
    ]
}

/// One forward 8-point transform: coefficients 0 and 4 as plain sums, the others in 2^13
/// units, in natural order.
fn forward_8([s0, s1, s2, s3, s4, s5, s6, s7]: [i32; 8]) -> [i32; 8] {
    let (t0, t1, t2, t3) = (s0 + s7, s1 + s6, s2 + s5, s3 + s4);
    let (t10, t13, t11, t12) = (t0 + t3, t0 - t3, t1 + t2, t1 - t2);
    let z1 = (t12 + t13) * C_0_541;
    let [o7, o5, o3, o1] = odd([s3 - s4, s2 - s5, s1 - s6, s0 - s7]);
    [
        t10 + t11,
        o1,
        z1 + t13 * C_0_765,
        o3,
        t10 - t11,
        o5,
        z1 - t12 * C_1_847,
        o7,
    ]
}

/// One inverse 8-point transform: the eight samples in 2^13 units, from coefficients in
/// natural order.
fn inverse_8([i0, i1, i2, i3, i4, i5, i6, i7]: [i64; 8]) -> [i64; 8] {
    let constant = i64::from;
    let z1 = (i2 + i6) * constant(C_0_541);
    let t2 = z1 - i6 * constant(C_1_847);
    let t3 = z1 + i2 * constant(C_0_765);
    let t0 = (i0 + i4) << BITS;
    let t1 = (i0 - i4) << BITS;
    let (t10, t13, t11, t12) = (t0 + t3, t0 - t3, t1 + t2, t1 - t2);
    let [o0, o1, o2, o3] = odd([i7, i5, i3, i1]);
    [
        t10 + o3,
        t11 + o2,
        t12 + o1,
        t13 + o0,
        t13 - o0,
        t12 - o1,
        t11 - o2,
        t10 - o3,
    ]
}

/// Row `index` of a block.
fn row<T: Lane>(block: &[T; 64], index: usize) -> [T; 8] {
    let mut out = [T::default(); 8];
    for (o, v) in out.iter_mut().zip(block.iter().skip(index * 8)) {
        *o = *v;
    }
    out
}

/// Column `index` of a block.
fn column<T: Lane>(block: &[T; 64], index: usize) -> [T; 8] {
    let mut out = [T::default(); 8];
    for (o, v) in out.iter_mut().zip(block.iter().skip(index).step_by(8)) {
        *o = *v;
    }
    out
}

/// Writes `values` into row `index` of a block.
fn set_row<T: Lane>(block: &mut [T; 64], index: usize, values: [T; 8]) {
    for (slot, v) in block.iter_mut().skip(index * 8).zip(values) {
        *slot = v;
    }
}

/// Writes `values` into column `index` of a block.
fn set_column<T: Lane>(block: &mut [T; 64], index: usize, values: [T; 8]) {
    for (slot, v) in block.iter_mut().skip(index).step_by(8).zip(values) {
        *slot = v;
    }
}

/// The forward transform of a block of samples less 128, in natural order, as 8 times the
/// coefficients.
#[must_use]
pub fn forward(samples: &[i32; 64]) -> [i32; 64] {
    let mut block = *samples;
    for index in 0..8 {
        let [c0, c1, c2, c3, c4, c5, c6, c7] = forward_8(row(&block, index));
        let s = |v: i32| shift_round(v, BITS - PASS);
        let values = [
            c0 << PASS,
            s(c1),
            s(c2),
            s(c3),
            c4 << PASS,
            s(c5),
            s(c6),
            s(c7),
        ];
        set_row(&mut block, index, values);
    }
    for index in 0..8 {
        let [c0, c1, c2, c3, c4, c5, c6, c7] = forward_8(column(&block, index));
        let s = |v: i32| shift_round(v, BITS + PASS);
        let e = |v: i32| shift_round(v, PASS);
        let values = [e(c0), s(c1), s(c2), s(c3), e(c4), s(c5), s(c6), s(c7)];
        set_column(&mut block, index, values);
    }
    block
}

/// The inverse transform of a block of dequantized coefficients in natural order, as samples
/// from 0 to 255.
#[must_use]
pub fn inverse(coefficients: &[i32; 64]) -> [u8; 64] {
    let wide = coefficients.map(i64::from);
    let mut work = [0; 64];
    for index in 0..8 {
        let samples = inverse_8(column(&wide, index));
        set_column(
            &mut work,
            index,
            samples.map(|v| shift_round(v, BITS - PASS)),
        );
    }
    let mut out = [0; 64];
    for index in 0..8 {
        let samples = inverse_8(row(&work, index));
        for (slot, v) in out.iter_mut().skip(index * 8).zip(samples) {
            *slot = clamp_sample(shift_round(v, BITS + PASS + 3) + 128);
        }
    }
    out
}

/// A value kept in 0 to 255.
#[must_use]
pub fn clamp_sample<T>(value: T) -> u8
where
    T: Ord + From<u8>,
    u8: TryFrom<T>,
{
    u8::try_from(value.clamp(T::from(0), T::from(u8::MAX))).unwrap_or(u8::MAX)
}

#[cfg(test)]
mod tests;
