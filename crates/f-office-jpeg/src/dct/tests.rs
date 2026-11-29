use super::{clamp_sample, forward, inverse};

#[test]
fn a_flat_block_has_only_a_dc_coefficient() {
    // T.81 A.3.3 gives a DC coefficient of 8 times the level-shifted value; the forward
    // transform gives 8 times that.
    let block = forward(&[-28; 64]);
    assert_eq!(block[0], -28 * 8 * 8);
    assert!(block.iter().skip(1).all(|&c| c == 0), "{block:?}");
    let mut coefficients = [0; 64];
    coefficients[0] = -28 * 8;
    assert_eq!(inverse(&coefficients), [100; 64]);
}

#[test]
fn the_inverse_transform_undoes_the_forward_one() {
    let samples: [i32; 64] = std::array::from_fn(|i| {
        let (x, y) = (i32::try_from(i % 8).unwrap(), i32::try_from(i / 8).unwrap());
        (x * 23 + y * 11 + x * y * 3) % 200 - 100
    });
    let coefficients = forward(&samples).map(|c| (c + 4).div_euclid(8));
    let back = inverse(&coefficients);
    for (b, s) in back.iter().zip(samples) {
        assert!(
            (i32::from(*b) - (s + 128)).abs() <= 1,
            "{b} against {}",
            s + 128
        );
    }
}

#[test]
fn a_cosine_lands_on_its_coefficient() {
    // A horizontal cosine of frequency 1, 100 cos((2x + 1) pi / 16) rounded, gives coefficient
    // 1 of the first row; the rounding leaves at most 2 (16 at the scale of the forward
    // transform) in the others.
    const COSINE: [i32; 8] = [98, 83, 56, 20, -20, -56, -83, -98];
    let samples: [i32; 64] = std::array::from_fn(|i| COSINE[i % 8]);
    let block = forward(&samples);
    assert!(block[1] > 3000, "{block:?}");
    let others = block.iter().enumerate().filter(|&(i, _)| i != 1);
    assert!(others.clone().all(|(_, c)| c.abs() <= 16), "{block:?}");
}

#[test]
fn samples_stay_in_range() {
    assert_eq!(clamp_sample(-5), 0);
    assert_eq!(clamp_sample(300), 255);
    assert_eq!(clamp_sample(77), 77);
    let mut coefficients = [0; 64];
    coefficients[0] = 4000;
    assert_eq!(inverse(&coefficients), [255; 64]);
}

#[test]
fn takes_any_coefficient_of_i32() {
    // Coefficients come from a file and can hold any i32 value; the inverse transform
    // computes in i64, so that none of its sums overflows.
    let mut dc = [0; 64];
    dc[0] = i32::MAX;
    assert_eq!(inverse(&dc), [255; 64]);
    dc[0] = i32::MIN;
    assert_eq!(inverse(&dc), [0; 64]);
    let alternating = std::array::from_fn(|i| if i % 2 == 0 { i32::MAX } else { i32::MIN });
    let diagonal = std::array::from_fn(|i| {
        if (i / 8 + i % 8) % 3 == 0 {
            i32::MIN
        } else {
            i32::MAX
        }
    });
    let blocks = [[i32::MAX; 64], [i32::MIN; 64], alternating, diagonal];
    let samples: Vec<u8> = blocks.iter().flat_map(inverse).collect();
    assert_eq!(samples.len(), 4 * 64);
}
