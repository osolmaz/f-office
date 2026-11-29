//! Fixed-point arithmetic of the interpreter: coordinates and distances in 26.6 (1/64 pixel),
//! vectors in 2.14 (1/16384), as the TrueType instruction set defines them.

/// One pixel in 26.6.
pub(crate) const ONE: i32 = 64;

/// One in 2.14, the length of a unit vector.
pub(crate) const UNIT: i32 = 0x4000;

/// `a * b / c`, rounded to the nearest, with a half away from zero. `c` must not be zero.
pub(crate) fn mul_div(a: i32, b: i32, c: i32) -> i32 {
    let product = i64::from(a) * i64::from(b);
    let c = i64::from(c);
    let half = c.abs() / 2;
    let quotient = if (product < 0) == (c < 0) {
        (product.abs() + half) / c.abs()
    } else {
        -((product.abs() + half) / c.abs())
    };
    saturate(quotient)
}

/// `a * b / c`, truncated toward zero. `c` must not be zero.
pub(crate) fn mul_div_trunc(a: i32, b: i32, c: i32) -> i32 {
    saturate(i64::from(a) * i64::from(b) / i64::from(c))
}

/// A 26.6 or 2.14 value times a 2.14 value, rounded to the nearest.
pub(crate) fn mul14(a: i32, b: i32) -> i32 {
    mul_div(a, b, UNIT)
}

/// The dot product of two vectors, one of them in 2.14, rounded to the nearest.
pub(crate) fn dot14((ax, ay): (i32, i32), (bx, by): (i32, i32)) -> i32 {
    let sum = i64::from(ax) * i64::from(bx) + i64::from(ay) * i64::from(by);
    saturate((sum + 0x2000).div_euclid(0x4000))
}

/// The unit vector in 2.14 along `(x, y)`, or `None` for the null vector.
pub(crate) fn normalize(x: i32, y: i32) -> Option<(i32, i32)> {
    if x == 0 && y == 0 {
        return None;
    }
    // The length in 1/16384 units, so that a short vector keeps its direction.
    let (x, y) = (i128::from(x), i128::from(y));
    let squared = (x * x + y * y).unsigned_abs() << 28;
    let length = i128::try_from(squared.isqrt()).ok()?;
    let scale = |v: i128| {
        let scaled = v << 28;
        let half = length / 2;
        let part = if v < 0 {
            -((-scaled + half) / length)
        } else {
            (scaled + half) / length
        };
        i32::try_from(part).unwrap_or(0)
    };
    Some((scale(x), scale(y)))
}

/// `v` clamped into an `i32`.
pub(crate) fn saturate(v: i64) -> i32 {
    i32::try_from(v).unwrap_or(if v < 0 { i32::MIN } else { i32::MAX })
}
