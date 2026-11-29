use super::{Plane, category, encode, quantize};
use crate::tests::LIMIT;
use crate::{Samples, coefficients, decode};

#[test]
fn rounds_the_halved_chroma_down_and_up_in_turn() {
    // Each 2 by 2 group sums to 6, a mean of 1.5: 1 in even columns, 2 in odd ones.
    let plane = Plane {
        data: vec![1, 2, 1, 2, 1, 2, 1, 2, 2, 1, 2, 1, 2, 1, 2, 1],
        width: 8,
        height: 2,
    };
    assert_eq!(plane.halved().data, [1, 2, 1, 2]);
}

#[test]
fn pads_by_repeating_the_last_column_and_row() {
    let plane = Plane {
        data: vec![1, 2, 3, 4],
        width: 2,
        height: 2,
    };
    assert_eq!(plane.padded((3, 3)).data, [1, 2, 2, 3, 4, 4, 3, 4, 4]);
}

#[test]
fn quantizes_half_away_from_zero() {
    let mut block = [0; 64];
    block[0] = 8 * 10 * 3 / 2;
    block[1] = -(8 * 10 * 3 / 2);
    block[2] = 8 * 10 - 1;
    let out = quantize(&block, &[10; 64]);
    assert_eq!(&out[..3], &[2, -2, 1]);
    assert_eq!(category(0), 0);
    assert_eq!(category(-1), 1);
    assert_eq!(category(255), 8);
}

/// RGB samples of a smooth pattern.
fn pattern((width, height): (usize, usize)) -> Samples {
    let data = (0..width * height)
        .flat_map(|i| {
            let (x, y) = (i % width, i / width);
            [x * 7 % 256, y * 5 % 256, (x + y) * 3 % 256].map(|v| u8::try_from(v).unwrap())
        })
        .collect();
    Samples::rgb((width, height), data).unwrap()
}

#[test]
fn decodes_its_own_files_close_to_the_samples() {
    for size in [(17, 9), (16, 16), (33, 31), (1, 1)] {
        let samples = pattern(size);
        let back = decode(&encode(&samples, 95).unwrap(), LIMIT).unwrap();
        assert_eq!(
            (back.width, back.height, back.channels),
            (size.0, size.1, crate::Channels::Rgb)
        );
        let total: u32 = back
            .data
            .iter()
            .zip(&samples.data)
            .map(|(a, b)| u32::from(a.abs_diff(*b)))
            .sum();
        let mean = f64::from(total) / f64::from(u32::try_from(samples.data.len()).unwrap());
        assert!(mean < 4.0, "{size:?}: mean difference {mean}");
    }
    let gray = Samples::gray((9, 5), vec![77; 45]).unwrap();
    assert_eq!(decode(&encode(&gray, 75).unwrap(), LIMIT).unwrap(), gray);
}

/// The Y blocks, four across, of 24 by 8 pixels: three Y blocks across in two MCUs of 2 by 2
/// blocks, so the second MCU holds a block past the image on its right and both MCUs hold a
/// row of them below.
fn blocks_of_24_by_8() -> Vec<[i32; 64]> {
    let file = encode(&pattern((24, 8)), 75).unwrap();
    let components = coefficients(&file, LIMIT).unwrap();
    assert_eq!(components[0].sampling, (2, 2));
    assert_eq!(components[1].sampling, (1, 1));
    assert_eq!((components[0].table[0], components[1].table[0]), (8, 9));
    components[0].blocks.clone()
}

#[test]
fn writes_the_dc_of_the_block_before_into_blocks_past_the_image() {
    let blocks = blocks_of_24_by_8();
    assert_eq!(blocks.len(), 8);
    let dc = |x: usize, y: usize| blocks[y * 4 + x][0];
    assert_eq!(dc(3, 0), dc(2, 0));
    assert_eq!((dc(0, 1), dc(1, 1)), (dc(1, 0), dc(1, 0)));
    assert_eq!((dc(2, 1), dc(3, 1)), (dc(2, 0), dc(2, 0)));
}

#[test]
fn writes_no_ac_coefficients_into_blocks_past_the_image() {
    let blocks = blocks_of_24_by_8();
    for (x, y) in [(3, 0), (0, 1), (1, 1), (2, 1), (3, 1)] {
        assert!(blocks[y * 4 + x][1..].iter().all(|&c| c == 0));
    }
}
