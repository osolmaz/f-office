use super::{ACROSS, BOTH, Plane, across, factors, pixels, upsample};
use crate::Error;
use crate::decode::{Component, Frame, TableIndex};

/// A baseline frame of three components, `width` by 8 pixels, whose blocks are all zero, with
/// the sampling factors across of each component and a factor of 1 down.
fn frame(width: usize, across: [usize; 3]) -> Frame {
    let most = across.iter().copied().max().unwrap_or(1);
    let components = (1..)
        .zip(across)
        .map(|(id, h)| {
            let blocks = (width * h).div_ceil(most * 8);
            Component {
                id,
                sampling: (h, 1),
                table: TableIndex::Zero,
                own: (blocks, 1),
                full: (blocks, 1),
                blocks: vec![[0; 64]; blocks],
            }
        })
        .collect();
    Frame {
        width,
        height: 8,
        progressive: false,
        components,
        tables: [[1; 64]; 4],
        ycc: true,
    }
}

#[test]
fn refuses_sampling_ratios_that_are_not_whole() {
    assert_eq!(factors((2, 2), (1, 1)), Ok((2, 2)));
    assert_eq!(factors((2, 1), (2, 1)), Ok((1, 1)));
    assert_eq!(factors((4, 1), (2, 1)), Ok((2, 1)));
    for (most, sampling) in [((3, 1), (2, 1)), ((2, 3), (2, 2)), ((4, 1), (3, 1))] {
        assert_eq!(
            factors(most, sampling),
            Err(Error::Unsupported("sampling")),
            "{most:?} {sampling:?}"
        );
    }
    // Chroma factors of 2 beside a luma factor of 3: T.81 allows them, and the chroma would
    // be taken at full size if 3 / 2 rounded down to 1.
    assert_eq!(
        pixels(&frame(24, [3, 2, 2])).map(|_| ()),
        Err(Error::Unsupported("sampling"))
    );
    let halved = pixels(&frame(16, [2, 1, 1])).unwrap();
    assert_eq!((halved.width(), halved.height()), (16, 8));
}

#[test]
fn weighs_the_nearer_sample_three_times() {
    let row = [0, 40, 80];
    let value = |i: usize| row[i];
    // Halved across only: (3 this + other + 1 or 2) / 4, the edges repeated.
    let out: Vec<i32> = (0..6).map(|x| across(value, x, 3, ACROSS)).collect();
    assert_eq!(out, [0, 10, 30, 50, 70, 80]);
    // Column values of 4 parts: (3 this + other + 8 or 7) / 16.
    let sums = |i: usize| row[i] * 4;
    let out: Vec<i32> = (0..6).map(|x| across(sums, x, 3, BOTH)).collect();
    assert_eq!(out, [0, 10, 30, 50, 70, 80]);
}

#[test]
fn upsamples_rows_and_refuses_other_factors() {
    let samples = [10, 20, 30, 40];
    let plane = Plane {
        samples: &samples,
        stride: 2,
        width: 2,
        height: 2,
    };
    assert_eq!(upsample(&plane, (1, 1), (2, 2)).unwrap(), [10, 20, 30, 40]);
    // Across only, the left output of a pair rounds down and the right one up: (60 + 10 + 1)
    // / 4 = 17 and (30 + 20 + 2) / 4 = 13.
    assert_eq!(
        upsample(&plane, (2, 1), (4, 2)).unwrap(),
        [10, 13, 17, 20, 30, 33, 37, 40]
    );
    // Across and down, the other way round: (120 + 80 + 7) / 16 = 12 and (240 + 40 + 8) / 16
    // = 18 in the first row, whose column values repeat the top edge.
    let both = upsample(&plane, (2, 2), (4, 4)).unwrap();
    assert_eq!(both[..4], [10, 12, 18, 20]);
    assert_eq!(both[4..8], [15, 17, 23, 25]);
    assert_eq!(both[12..], [30, 32, 38, 40]);
    assert_eq!(
        upsample(&plane, (1, 2), (2, 4)),
        Err(Error::Unsupported("sampling"))
    );
}
