use super::scaled;
use crate::huffman::Writer;
use crate::tests::LIMIT;
use crate::{Error, Samples, coefficients, decode, encode};

/// Appends a marker segment.
fn segment(out: &mut Vec<u8>, marker: u8, body: &[u8]) {
    out.extend([0xFF, marker]);
    out.extend(u16::try_from(body.len() + 2).unwrap().to_be_bytes());
    out.extend(body);
}

/// The place of the first segment of a marker.
fn find(file: &[u8], marker: u8) -> usize {
    file.windows(2).position(|w| w == [0xFF, marker]).unwrap()
}

/// The entropy-coded data of a file of one scan.
fn scan_data(file: &[u8]) -> &[u8] {
    let sos = find(file, 0xDA);
    let length = usize::from(u16::from_be_bytes([file[sos + 2], file[sos + 3]]));
    &file[sos + 2 + length..file.len() - 2]
}

#[test]
fn restarts_the_predictions_at_each_restart_marker() {
    // Two gray files of one block each, joined into one file two blocks wide with a restart
    // interval of one MCU: each part's data starts from a prediction of 0, as after a restart.
    let left = encode(&Samples::gray((8, 8), vec![50; 64]).unwrap(), 75).unwrap();
    let right = encode(&Samples::gray((8, 8), vec![200; 64]).unwrap(), 75).unwrap();
    let sos = find(&left, 0xDA);
    let mut file = left[..sos].to_vec();
    let sof = find(&file, 0xC0);
    file[sof + 7..sof + 9].copy_from_slice(&16u16.to_be_bytes());
    segment(&mut file, 0xDD, &[0, 1]);
    let sos_length = usize::from(u16::from_be_bytes([left[sos + 2], left[sos + 3]]));
    file.extend(&left[sos..sos + 2 + sos_length]);
    file.extend(scan_data(&left));
    file.extend([0xFF, 0xD0]);
    file.extend(scan_data(&right));
    file.extend([0xFF, 0xD9]);
    let samples = decode(&file, LIMIT).unwrap();
    assert_eq!((samples.width, samples.height), (16, 8));
    for row in samples.data.as_chunks::<16>().0 {
        assert_eq!(row[..8], [50; 8]);
        assert_eq!(row[8..], [200; 8]);
    }
}

/// The scan header of one gray component with the first DC and AC tables.
fn progressive_scan(
    file: &mut Vec<u8>,
    (start, end, approximation): (u8, u8, u8),
    bits: &[(u32, u32)],
) {
    segment(file, 0xDA, &[1, 1, 0x00, start, end, approximation]);
    let mut writer = Writer::default();
    for &(code, length) in bits {
        writer.put(code, length);
    }
    file.extend(writer.finish());
}

#[test]
fn reads_the_four_kinds_of_progressive_scans() {
    // One gray block whose coefficients are DC 10, AC 3 at zigzag place 1 and AC 1 at place 2,
    // sent at half precision first and then refined. The DC table codes each size in 4 bits;
    // the AC table codes the end of block as 00, (run 0, size 1) as 01, and (run 0, size 2) as
    // 10.
    let mut file = vec![0xFF, 0xD8];
    let mut tables = vec![0];
    tables.extend([1; 64]);
    segment(&mut file, 0xDB, &tables);
    segment(&mut file, 0xC2, &[8, 0, 8, 0, 8, 1, 1, 0x11, 0]);
    let mut dc = vec![0x00, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    dc.extend(0..12);
    segment(&mut file, 0xC4, &dc);
    let mut ac = vec![0x10, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    ac.extend([0x00, 0x01, 0x02]);
    segment(&mut file, 0xC4, &ac);
    // DC first at half precision: 10 >> 1 = 5, size 3, bits 101.
    progressive_scan(&mut file, (0, 0, 0x01), &[(0b0011, 4), (0b101, 3)]);
    // AC first at half precision: 1 at place 1, then the end of block.
    progressive_scan(&mut file, (1, 63, 0x01), &[(0b01, 2), (1, 1), (0b00, 2)]);
    // DC refinement: the low bit of 10.
    progressive_scan(&mut file, (0, 0, 0x10), &[(0, 1)]);
    // AC refinement: a new 1 at place 2 (run 0, size 1, positive), the correction bit of
    // place 1 that it passes, and the end of block.
    progressive_scan(
        &mut file,
        (1, 63, 0x10),
        &[(0b01, 2), (1, 1), (1, 1), (0b00, 2)],
    );
    file.extend([0xFF, 0xD9]);
    let components = coefficients(&file, LIMIT).unwrap();
    let mut expected = [0; 64];
    expected[0] = 10;
    expected[1] = 3;
    expected[8] = 1;
    assert_eq!(components[0].blocks, [expected]);
    let samples = decode(&file, LIMIT).unwrap();
    assert_eq!(
        (samples.width, samples.height, samples.channels),
        (8, 8, crate::Channels::Gray)
    );
}

#[test]
fn refuses_a_scan_before_its_frame() {
    let mut file = vec![0xFF, 0xD8];
    segment(&mut file, 0xDA, &[1, 1, 0, 0, 63, 0]);
    assert!(decode(&file, LIMIT).is_err());
    let mut broken = vec![0xFF, 0xD8];
    segment(&mut broken, 0xC0, &[8, 0, 0, 0, 8, 1, 1, 0x11, 0]);
    assert!(decode(&broken, LIMIT).is_err());
}

/// A baseline file of `across` by `down` gray blocks with a 16-bit quantization table of
/// `step`, a DC table that codes the one symbol `dc` with the code 0, an AC table that codes
/// the end of block with the code 0, and data of zero bits: each block holds the DC difference
/// of `dc` zero bits, the most negative value of that size.
fn one_dc_symbol(dc: u8, step: u16, (across, down): (u16, u16)) -> Vec<u8> {
    let mut file = vec![0xFF, 0xD8];
    let mut table = vec![0x10];
    table.extend((0..64).flat_map(|_| step.to_be_bytes()));
    segment(&mut file, 0xDB, &table);
    let [h0, h1] = (8 * down).to_be_bytes();
    let [w0, w1] = (8 * across).to_be_bytes();
    segment(&mut file, 0xC0, &[8, h0, h1, w0, w1, 1, 1, 0x11, 0]);
    for (class, symbol) in [(0x00, dc), (0x10, 0x00)] {
        let mut codes = vec![class, 1];
        codes.extend([0; 15]);
        codes.push(symbol);
        segment(&mut file, 0xC4, &codes);
    }
    segment(&mut file, 0xDA, &[1, 1, 0x00, 0, 63, 0]);
    let bits = (usize::from(dc) + 2) * usize::from(across) * usize::from(down);
    file.extend(vec![0; bits.div_ceil(8)]);
    file.extend([0xFF, 0xD9]);
    file
}

#[test]
fn refuses_a_dc_size_above_the_largest_category() {
    // A DC symbol above 16 is no size category, and a symbol of 40 would shift the value past
    // 32 bits.
    assert!(decode(&one_dc_symbol(16, 1, (1, 1)), LIMIT).is_ok());
    for size in [17, 40, 255] {
        let file = one_dc_symbol(size, 1, (1, 1));
        assert_eq!(
            decode(&file, LIMIT),
            Err(Error::Invalid("value size")),
            "{size}"
        );
    }
}

#[test]
fn refuses_a_dc_prediction_beyond_i32() {
    // Each block adds -65,535 to the prediction: 32,768 blocks stay inside i32, and the
    // 32,769th leaves it.
    assert!(coefficients(&one_dc_symbol(16, 1, (128, 256)), LIMIT).is_ok());
    let file = one_dc_symbol(16, 1, (129, 256));
    assert_eq!(
        coefficients(&file, LIMIT).map(|_| ()),
        Err(Error::Invalid("DC value"))
    );
}

#[test]
fn refuses_a_dequantized_coefficient_beyond_i32() {
    // -65,535 times 32,768 stays inside i32, and the transform takes it; times 65,535 it
    // leaves i32.
    let samples = decode(&one_dc_symbol(16, 32_768, (1, 1)), LIMIT).unwrap();
    assert_eq!(samples.data, [0; 64]);
    assert_eq!(
        decode(&one_dc_symbol(16, u16::MAX, (1, 1)), LIMIT),
        Err(Error::Invalid("coefficient"))
    );
}

#[test]
fn scales_progressive_values_inside_i32() {
    assert_eq!(scaled(-3, 2), Ok(-12));
    assert_eq!(scaled(1 << 16, 15), Err(Error::Invalid("coefficient")));
}

/// The start of a progressive file of `across` by `down` blocks and `count` components of full
/// size with the IDs 1 to `count`, with a table of ones and a DC table that codes each size in
/// 4 bits, so that the code 0000 is the difference 0.
fn progressive_file((across, down): (u16, u16), count: u8) -> Vec<u8> {
    let mut file = vec![0xFF, 0xD8];
    let mut tables = vec![0];
    tables.extend([1; 64]);
    segment(&mut file, 0xDB, &tables);
    let [h0, h1] = (8 * down).to_be_bytes();
    let [w0, w1] = (8 * across).to_be_bytes();
    let mut frame = vec![8, h0, h1, w0, w1, count];
    for id in 1..=count {
        frame.extend([id, 0x11, 0]);
    }
    segment(&mut file, 0xC2, &frame);
    let mut dc = vec![0x00, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    dc.extend(0..12);
    segment(&mut file, 0xC4, &dc);
    file
}

#[test]
fn refuses_more_scans_than_a_valid_frame_holds() {
    // A component's 64 coefficients at 14 bit places: 896 scans of one gray component.
    for (scans, ok) in [(896, true), (897, false)] {
        let mut file = progressive_file((1, 1), 1);
        for _ in 0..scans {
            progressive_scan(&mut file, (0, 0, 0x00), &[(0, 4)]);
        }
        file.extend([0xFF, 0xD9]);
        let decoded = decode(&file, LIMIT);
        if ok {
            assert!(decoded.is_ok());
        } else {
            assert_eq!(decoded, Err(Error::Invalid("scan count")));
        }
    }
}

#[test]
fn decodes_a_file_cut_short_inside_its_scan_on_zero_bits() {
    // 64 blocks of the value 200; the data ends after a third of them, and the other blocks
    // decode on zero bits, as before the count of blocks without data.
    let whole = encode(&Samples::gray((64, 64), vec![200; 64 * 64]).unwrap(), 75).unwrap();
    let data = scan_data(&whole);
    let mut cut = whole[..whole.len() - 2 - data.len()].to_vec();
    cut.extend(&data[..data.len() / 3]);
    cut.extend([0xFF, 0xD9]);
    let samples = decode(&cut, LIMIT).unwrap();
    assert_eq!(samples.data[..8], [200; 8]);
    assert_ne!(samples.data[64 * 63..], [200; 64]);
}

#[test]
fn refuses_scans_without_data_beyond_the_blocks_of_the_frame() {
    // A frame of 16 blocks: the first scan without data decodes its blocks on zero bits; a
    // second one asks for more blocks without data than the frame holds.
    for (scans, ok) in [(1, true), (2, false)] {
        let mut file = progressive_file((4, 4), 1);
        for _ in 0..scans {
            progressive_scan(&mut file, (0, 0, 0x00), &[]);
        }
        file.extend([0xFF, 0xD9]);
        let decoded = coefficients(&file, LIMIT).map(|_| ());
        if ok {
            assert_eq!(decoded, Ok(()));
        } else {
            assert_eq!(decoded, Err(Error::Truncated));
        }
    }
}

#[test]
fn refuses_a_second_frame() {
    let file = encode(&Samples::gray((8, 8), vec![0; 64]).unwrap(), 75).unwrap();
    let sof = find(&file, 0xC0);
    let length = usize::from(u16::from_be_bytes([file[sof + 2], file[sof + 3]]));
    let mut twice = file[..sof + 2 + length].to_vec();
    twice.extend(&file[sof..]);
    assert_eq!(decode(&twice, LIMIT), Err(Error::Invalid("second frame")));
}

#[test]
fn refuses_a_component_that_names_a_quantization_table_above_the_last() {
    let file = encode(&Samples::gray((8, 8), vec![0; 64]).unwrap(), 75).unwrap();
    let sof = find(&file, 0xC0);
    for (table, ok) in [(3, true), (4, false)] {
        let mut named = file.clone();
        named[sof + 2 + 2 + 6 + 2] = table;
        let decoded = coefficients(&named, LIMIT).map(|_| ());
        if ok {
            assert_eq!(decoded, Ok(()));
        } else {
            assert_eq!(decoded, Err(Error::Invalid("quantization table")));
        }
    }
}

#[test]
fn refuses_a_scan_of_no_component_of_more_than_four_or_of_one_twice() {
    // A scan lists each component's ID with the first tables, then the spectral selection and
    // no successive approximation; its data is zero bits, the DC difference 0 of each block.
    let decoded = |components: u8, ids: &[u8], (start, end): (u8, u8)| {
        let mut file = progressive_file((1, 1), components);
        let mut scan = vec![u8::try_from(ids.len()).unwrap()];
        for &id in ids {
            scan.extend([id, 0x00]);
        }
        scan.extend([start, end, 0x00]);
        segment(&mut file, 0xDA, &scan);
        file.extend([0; 4]);
        file.extend([0xFF, 0xD9]);
        coefficients(&file, LIMIT).map(|_| ())
    };
    assert_eq!(decoded(2, &[1, 2], (0, 0)), Ok(()));
    assert_eq!(decoded(5, &[1, 2, 3, 4], (0, 0)), Ok(()));
    let count = Err(Error::Invalid("scan component count"));
    assert_eq!(decoded(1, &[], (0, 0)), count);
    assert_eq!(decoded(5, &[1, 2, 3, 4, 5], (0, 0)), count);
    // An AC scan of a progressive frame holds one component.
    assert_eq!(decoded(2, &[1, 2], (1, 63)), count);
    let component = Err(Error::Invalid("scan component"));
    assert_eq!(decoded(1, &[1, 1], (0, 0)), component);
    assert_eq!(decoded(2, &[2, 1, 2], (0, 0)), component);
}
