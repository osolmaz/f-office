use crate::tables::{AC_CHROMA, AC_LUMA, chroma, luma};
use crate::{Error, Samples, decode, encode};

/// A limit of the decoder's blocks that every test file stays far below.
pub(crate) const LIMIT: u64 = 16 << 20;

#[test]
fn the_ac_tables_code_every_run_and_size() {
    // Each AC table holds the end of block, the run of 16 zeros, and every run of 0 to 15 with
    // every size of 1 to 10.
    for spec in [&AC_LUMA, &AC_CHROMA] {
        let mut symbols = spec.symbols.to_vec();
        symbols.sort_unstable();
        let mut expected = vec![0x00, 0xf0];
        expected.extend((0..16u8).flat_map(|run| (1..=10u8).map(move |size| run << 4 | size)));
        expected.sort_unstable();
        assert_eq!(symbols, expected);
        let total: usize = spec.counts.iter().map(|&c| usize::from(c)).sum();
        assert_eq!(total, 162);
    }
}

#[test]
fn scales_the_tables_of_annex_k() {
    assert_eq!(luma(50)[..4], [16, 11, 10, 16]);
    assert_eq!(luma(75)[..4], [8, 6, 5, 8]);
    assert_eq!(chroma(75)[..4], [9, 9, 12, 24]);
    assert_eq!(luma(100), [1; 64]);
    assert_eq!(luma(1)[0], 255);
    assert_eq!(luma(25)[0], 32);
}

#[test]
fn refuses_what_it_does_not_read() {
    assert_eq!(decode(b"GIF89a", LIMIT), Err(Error::NotJpeg));
    let file = encode(&Samples::gray((8, 8), vec![0; 64]).unwrap(), 75).unwrap();
    assert_eq!(decode(&file[..30], LIMIT), Err(Error::Truncated));
    // The same file as a lossless one (SOF3) or with 12-bit samples.
    let sof = file.windows(2).position(|w| w == [0xFF, 0xC0]).unwrap();
    let mut lossless = file.clone();
    lossless[sof + 1] = 0xC3;
    assert_eq!(decode(&lossless, LIMIT), Err(Error::Unsupported("process")));
    let mut deep = file.clone();
    deep[sof + 4] = 12;
    assert_eq!(
        decode(&deep, LIMIT),
        Err(Error::Unsupported("sample precision"))
    );
}

#[test]
fn refuses_a_frame_whose_blocks_need_more_than_the_limit() {
    // 64 by 64 gray pixels are 64 blocks of 64 coefficients of 4 bytes: 16,384 bytes.
    let file = encode(&Samples::gray((64, 64), vec![128; 64 * 64]).unwrap(), 75).unwrap();
    assert!(decode(&file, 16_384).is_ok());
    assert_eq!(decode(&file, 16_383), Err(Error::Limit));
    // The largest frame that the header can give, 65,535 by 65,535 pixels, would need 16 GiB.
    let sof = file.windows(2).position(|w| w == [0xFF, 0xC0]).unwrap();
    let mut huge = file.clone();
    huge[sof + 5..sof + 9].copy_from_slice(&[0xFF; 4]);
    assert_eq!(decode(&huge, LIMIT), Err(Error::Limit));
}

#[test]
fn names_each_error() {
    assert_eq!(Error::Invalid("frame").to_string(), "invalid JPEG frame");
    assert_eq!(Error::NotJpeg.to_string(), "not a JPEG file");
    assert_eq!(Error::Truncated.to_string(), "the JPEG file is cut short");
    assert_eq!(Error::Unsupported("x").to_string(), "unsupported JPEG x");
    assert_eq!(
        Error::Limit.to_string(),
        "the JPEG frame needs more memory than the limit"
    );
}

#[test]
fn makes_samples_only_of_data_that_holds_every_pixel() {
    use crate::{Channels, SamplesError};
    assert_eq!(Samples::gray((2, 2), vec![0; 3]), Err(SamplesError::Length));
    assert_eq!(Samples::rgb((2, 2), vec![0; 4]), Err(SamplesError::Length));
    assert_eq!(
        Samples::gray((usize::MAX, 2), Vec::new()),
        Err(SamplesError::Length)
    );
    let samples = Samples::new((2, 1), Channels::Rgb, vec![1, 2, 3, 4, 5, 6]).unwrap();
    assert_eq!(
        (samples.width(), samples.height(), samples.channels()),
        (2, 1, Channels::Rgb)
    );
    assert_eq!(samples.data(), [1, 2, 3, 4, 5, 6]);
    assert_eq!(samples.into_data(), vec![1, 2, 3, 4, 5, 6]);
}

#[test]
fn refuses_to_write_a_side_or_a_quality_that_a_file_cannot_hold() {
    use crate::EncodeError;
    let empty = Samples::gray((0, 8), Vec::new()).unwrap();
    assert_eq!(encode(&empty, 75), Err(EncodeError::Size));
    let wide = Samples::gray((65_536, 1), vec![0; 65_536]).unwrap();
    assert_eq!(encode(&wide, 75), Err(EncodeError::Size));
    let pixel = Samples::gray((1, 1), vec![0]).unwrap();
    assert_eq!(encode(&pixel, 0), Err(EncodeError::Quality));
    assert_eq!(encode(&pixel, 101), Err(EncodeError::Quality));
    assert!(encode(&pixel, 1).is_ok());
    assert!(encode(&pixel, 100).is_ok());
}
