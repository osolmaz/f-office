use super::{Reader, Table, Writer};
use crate::Error;
use crate::tables::{AC_LUMA, DC_LUMA, codes};

#[test]
fn reads_back_the_codes_that_it_writes() {
    let dc = codes(&DC_LUMA.counts, DC_LUMA.symbols);
    let ac = codes(&AC_LUMA.counts, AC_LUMA.symbols);
    let mut writer = Writer::default();
    let symbols = [
        (0usize, 5u8),
        (1, 0x00),
        (1, 0xf0),
        (0, 11),
        (1, 0xfa),
        (1, 0x01),
    ];
    for &(table, symbol) in &symbols {
        let (code, length) = if table == 0 { dc } else { ac }[usize::from(symbol)];
        writer.put(u32::from(code), u32::from(length));
    }
    let data = writer.finish();
    let tables = [
        Table::new(&DC_LUMA.counts, DC_LUMA.symbols).unwrap(),
        Table::new(&AC_LUMA.counts, AC_LUMA.symbols).unwrap(),
    ];
    let mut reader = Reader::new(&data, 0);
    for &(table, symbol) in &symbols {
        assert_eq!(reader.symbol(&tables[table]).unwrap(), symbol);
    }
}

#[test]
fn stuffs_and_unstuffs_a_byte_of_ones() {
    let mut writer = Writer::default();
    writer.put(0xFF, 8);
    writer.put(0b101, 3);
    let data = writer.finish();
    assert_eq!(data, [0xFF, 0x00, 0b1011_1111]);
    let mut reader = Reader::new(&data, 0);
    assert_eq!(reader.bits(8), 0xFF);
    assert_eq!(reader.bits(3), 0b101);
}

#[test]
fn extends_values_to_their_sign() {
    // T.81 F.2.2.1: a value of size 3 below 4 is negative.
    let data = [0b0101_1000];
    let mut reader = Reader::new(&data, 0);
    assert_eq!(reader.value(3), Ok(-5));
    assert_eq!(reader.value(3), Ok(6));
    assert_eq!(reader.value(0), Ok(0));
}

#[test]
fn reads_values_of_up_to_16_bits() {
    // T.81 has no category above 16, and a DC symbol is a whole byte of the file.
    let data = [0; 8];
    assert_eq!(Reader::new(&data, 0).value(16), Ok(-65_535));
    assert_eq!(
        Reader::new(&data, 0).value(17),
        Err(Error::Invalid("value size"))
    );
}

#[test]
fn stops_at_a_marker_and_restarts_after_it() {
    let data = [0b1010_0000, 0xFF, 0xD0, 0b1100_0000];
    let mut reader = Reader::new(&data, 0);
    assert_eq!(reader.bits(8), 0b1010_0000);
    // At the marker, the reader gives zero bits.
    assert_eq!(reader.bits(4), 0);
    reader.restart();
    assert_eq!(reader.bits(2), 0b11);
}

#[test]
fn refuses_too_many_codes_and_unknown_codes() {
    assert!(
        Table::new(
            &[3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            &[1, 2, 3]
        )
        .is_err()
    );
    let table = Table::new(&[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], &[7]).unwrap();
    let data = [0x7F, 0xFF, 0x00, 0xFF, 0x00];
    let mut reader = Reader::new(&data, 0);
    assert_eq!(reader.symbol(&table).unwrap(), 7);
    assert!(reader.symbol(&table).is_err());
}
