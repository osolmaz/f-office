//! Huffman coding of T.81: the decoding tables of F.2.2.3, the bit reader of F.2.2.5 with its
//! byte stuffing, and the bit writer of the encoder (F.1.2.3).

use crate::Error;

/// The largest size of a value that a Huffman symbol gives: T.81 has no category above 16
/// (Table H.2, the differences of lossless coding; the DC categories of the DCT end at 11 for
/// 8-bit samples, Table F.1, and the AC sizes are 4 bits).
const LARGEST_SIZE: u32 = 16;

/// A table for decoding, from the code counts and symbols of a DHT segment (T.81 Annex C and
/// F.2.2.3): for each code length, the smallest and largest code and the index of the first
/// symbol of that length.
#[derive(Clone, Debug)]
pub struct Table {
    /// The largest code of each length from 1 to 16, or -1 when there is none.
    largest: [i32; 17],
    /// The smallest code of each length.
    smallest: [i32; 17],
    /// The index in `symbols` of the first code of each length.
    first: [i32; 17],
    /// The symbols in the order of their codes.
    symbols: Vec<u8>,
}

impl Table {
    /// The table of a DHT segment's counts and symbols.
    ///
    /// # Errors
    ///
    /// Returns an error when the counts give more codes than a length holds.
    pub fn new(counts: &[u8], symbols: &[u8]) -> Result<Self, Error> {
        let mut table = Self {
            largest: [-1; 17],
            smallest: [0; 17],
            first: [0; 17],
            symbols: symbols.to_vec(),
        };
        let (mut code, mut index) = (0i32, 0i32);
        for (length, &count) in (1usize..).zip(counts.iter().take(16)) {
            let count = i32::from(count);
            if let (Some(first), Some(smallest), Some(largest)) = (
                table.first.get_mut(length),
                table.smallest.get_mut(length),
                table.largest.get_mut(length),
            ) {
                *first = index;
                *smallest = code;
                if count > 0 {
                    *largest = code + count - 1;
                }
            }
            code += count;
            index += count;
            if code > 1 << length {
                return Err(Error::Invalid("Huffman counts"));
            }
            code <<= 1;
        }
        Ok(table)
    }

    /// The symbol of a code of `length` bits, when the table has the code.
    fn symbol(&self, length: usize, code: i32) -> Option<u8> {
        let largest = *self.largest.get(length)?;
        if code > largest {
            return None;
        }
        let index = self.first.get(length)? + code - self.smallest.get(length)?;
        self.symbols.get(usize::try_from(index).ok()?).copied()
    }
}

/// Reads the bits of entropy-coded data. A stuffed byte 0xFF 0x00 gives 0xFF; at a marker, the
/// reader gives zero bits and stays before the marker.
pub struct Reader<'a> {
    data: &'a [u8],
    /// The place of the next byte.
    pub at: usize,
    byte: u32,
    left: u32,
    at_marker: bool,
}

impl<'a> Reader<'a> {
    /// A reader of the data from `at`.
    #[must_use]
    pub const fn new(data: &'a [u8], at: usize) -> Self {
        Self {
            data,
            at,
            byte: 0,
            left: 0,
            at_marker: false,
        }
    }

    /// The next byte of data, or 0 at a marker or at the end.
    fn next_byte(&mut self) -> u32 {
        if self.at_marker {
            return 0;
        }
        match (self.data.get(self.at), self.data.get(self.at + 1)) {
            (Some(0xFF), Some(0)) => {
                self.at += 2;
                0xFF
            }
            (Some(0xFF) | None, _) => {
                self.at_marker = true;
                0
            }
            (Some(&byte), _) => {
                self.at += 1;
                u32::from(byte)
            }
        }
    }

    /// The next bit.
    pub fn bit(&mut self) -> u32 {
        if self.left == 0 {
            self.byte = self.next_byte();
            self.left = 8;
        }
        self.left -= 1;
        (self.byte >> self.left) & 1
    }

    /// The next `count` bits, the first one highest.
    pub fn bits(&mut self, count: u32) -> u32 {
        (0..count).fold(0, |value, _| (value << 1) | self.bit())
    }

    /// The next symbol of a table (T.81 F.2.2.3).
    ///
    /// # Errors
    ///
    /// Returns an error when no code of up to 16 bits is in the table.
    pub fn symbol(&mut self, table: &Table) -> Result<u8, Error> {
        let mut code = 0i32;
        for length in 1..=16 {
            code = (code << 1) | i32::from(self.bit() == 1);
            if let Some(symbol) = table.symbol(length, code) {
                return Ok(symbol);
            }
        }
        Err(Error::Invalid("Huffman code"))
    }

    /// The next value of `size` bits as T.81 F.2.2.1 extends it to a signed value.
    ///
    /// # Errors
    ///
    /// Returns an error when `size` is above [`LARGEST_SIZE`]: a DC symbol is a whole byte of
    /// the file, and a larger size would shift past the width of the value.
    pub fn value(&mut self, size: u32) -> Result<i32, Error> {
        if size == 0 {
            return Ok(0);
        }
        if size > LARGEST_SIZE {
            return Err(Error::Invalid("value size"));
        }
        let bits = i32::try_from(self.bits(size)).unwrap_or(0);
        Ok(if bits < 1 << (size - 1) {
            bits - (1 << size) + 1
        } else {
            bits
        })
    }

    /// Whether the data has ended: the reader is at a marker and gives zero bits until a
    /// restart.
    #[must_use]
    pub const fn ended(&self) -> bool {
        self.at_marker
    }

    /// Goes past the next restart marker and forgets the bits of the current byte.
    pub fn restart(&mut self) {
        self.left = 0;
        self.at_marker = false;
        while let (Some(&a), Some(&b)) = (self.data.get(self.at), self.data.get(self.at + 1)) {
            self.at += 1;
            if a == 0xFF && (0xD0..=0xD7).contains(&b) {
                self.at += 1;
                return;
            }
        }
        self.at = self.data.len();
    }
}

/// Writes bits, the first one highest, with a 0 byte after each 0xFF byte.
#[derive(Default)]
pub struct Writer {
    /// The bytes written.
    pub out: Vec<u8>,
    bits: u32,
    count: u32,
}

impl Writer {
    /// Writes the low `length` bits of `code`.
    pub fn put(&mut self, code: u32, length: u32) {
        for shift in (0..length).rev() {
            self.bits = (self.bits << 1) | ((code >> shift) & 1);
            self.count += 1;
            if self.count == 8 {
                let byte = u8::try_from(self.bits & 0xFF).unwrap_or(0);
                self.out.push(byte);
                if byte == 0xFF {
                    self.out.push(0);
                }
                self.bits = 0;
                self.count = 0;
            }
        }
    }

    /// Fills the last byte with 1 bits.
    pub fn finish(mut self) -> Vec<u8> {
        while self.count != 0 {
            self.put(1, 1);
        }
        self.out
    }
}

#[cfg(test)]
mod tests;
