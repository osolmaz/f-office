//! The directory of an OLE compound file (MS-CFB), the form in which Word saves a document
//! that is encrypted with a password, and a Word 97-2003 document. The crate reads neither: the
//! names of the directory's streams only say which one a file is, so that its error can say so.

use std::collections::HashSet;
use std::io::{Read, Seek, SeekFrom};

use crate::CompoundFile;

/// The first bytes of every compound file.
pub(crate) const SIGNATURE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

/// The size of the header, which the first sector holds.
const HEADER: usize = 512;
/// The number of sectors of the allocation table that the header itself lists.
const HEADER_FAT_SECTORS: usize = 109;
/// The end of a chain of sectors, and the first sector number with a special meaning.
const END_OF_CHAIN: u32 = 0xFFFF_FFFE;
const MAX_SECTOR: u32 = 0xFFFF_FFFA;
/// The size of one entry of the directory.
const ENTRY: usize = 128;
/// The type of a directory entry that is a stream.
const STREAM: u8 = 2;

/// The streams of a document that is encrypted with a password (ECMA-376 Part 1 and
/// MS-OFFCRYPTO) and the stream of a Word 97-2003 document (MS-DOC).
const ENCRYPTION_INFO: &str = "EncryptionInfo";
const ENCRYPTED_PACKAGE: &str = "EncryptedPackage";
const WORD_DOCUMENT: &str = "WordDocument";

/// What the compound file in `reader`, of `len` bytes, holds by the names of its streams.
pub(crate) fn kind(reader: &mut (impl Read + Seek), len: u64) -> CompoundFile {
    let Some(names) = stream_names(reader, len) else {
        return CompoundFile::Corrupt;
    };
    let has = |name: &str| names.iter().any(|stream| stream == name);
    if has(ENCRYPTION_INFO) && has(ENCRYPTED_PACKAGE) {
        CompoundFile::Encrypted
    } else if has(WORD_DOCUMENT) {
        CompoundFile::WordBinary
    } else {
        CompoundFile::Other
    }
}

/// The layout of a compound file that its header gives.
struct Layout {
    sector_size: usize,
    /// The number of whole sectors after the header.
    sectors: u32,
}

impl Layout {
    /// The bytes of the sector `sector`, which must be inside the file.
    fn sector(&self, reader: &mut (impl Read + Seek), sector: u32) -> Option<Vec<u8>> {
        if sector >= self.sectors {
            return None;
        }
        let size = u64::try_from(self.sector_size).ok()?;
        reader
            .seek(SeekFrom::Start((u64::from(sector) + 1) * size))
            .ok()?;
        let mut bytes = vec![0; self.sector_size];
        reader.read_exact(&mut bytes).ok()?;
        Some(bytes)
    }
}

/// The little-endian 16-bit and 32-bit numbers of `bytes` at `at`.
fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// The names of the streams of the directory, or `None` when the header, the allocation table
/// or the directory's chain of sectors does not read.
fn stream_names(reader: &mut (impl Read + Seek), len: u64) -> Option<Vec<String>> {
    reader.seek(SeekFrom::Start(0)).ok()?;
    let mut header = [0; HEADER];
    reader.read_exact(&mut header).ok()?;
    let layout = layout(&header, len)?;
    let table = allocation_table(reader, &header, &layout)?;
    let mut names = Vec::new();
    for sector in chain(&table, u32_at(&header, 0x30)?)? {
        let bytes = layout.sector(reader, sector)?;
        for entry in bytes.as_chunks::<ENTRY>().0 {
            if entry[66] == STREAM {
                names.push(stream_name(entry)?);
            }
        }
    }
    Some(names)
}

/// The sectors of the chain that starts at `start`, by the allocation table `table`, or `None`
/// when the chain leaves the table or comes back to a sector of it.
fn chain(table: &[u32], start: u32) -> Option<Vec<u32>> {
    let mut sectors = Vec::new();
    let mut seen = HashSet::new();
    let mut sector = start;
    while sector != END_OF_CHAIN {
        if sector > MAX_SECTOR || !seen.insert(sector) {
            return None;
        }
        sectors.push(sector);
        sector = *table.get(usize::try_from(sector).ok()?)?;
    }
    Some(sectors)
}

/// The sector size and the number of sectors of a compound file of `len` bytes with the header
/// `header`: a version 3 file has sectors of 512 bytes and a version 4 file of 4,096.
fn layout(header: &[u8], len: u64) -> Option<Layout> {
    if header.get(..8)? != SIGNATURE || u16_at(header, 0x1C)? != 0xFFFE {
        return None;
    }
    let shift = match (u16_at(header, 0x1A)?, u16_at(header, 0x1E)?) {
        (3, 9) => 9,
        (4, 12) => 12,
        _ => return None,
    };
    let sector_size = 1_usize << shift;
    let size = u64::try_from(sector_size).ok()?;
    let sectors = u32::try_from((len / size).checked_sub(1)?).unwrap_or(u32::MAX);
    Some(Layout {
        sector_size,
        sectors,
    })
}

/// The allocation table: the next sector of each sector's chain, read from the sectors that
/// the header lists and then from the chain of sectors that list the rest of them.
fn allocation_table(
    reader: &mut (impl Read + Seek),
    header: &[u8],
    layout: &Layout,
) -> Option<Vec<u32>> {
    let count = usize::try_from(u32_at(header, 0x2C)?).ok()?;
    if count > usize::try_from(layout.sectors).ok()? {
        return None;
    }
    let mut table_sectors: Vec<u32> = (0..count.min(HEADER_FAT_SECTORS))
        .map(|index| u32_at(header, 0x4C + 4 * index))
        .collect::<Option<_>>()?;
    let mut seen = HashSet::new();
    let mut list = u32_at(header, 0x44)?;
    while table_sectors.len() < count {
        if list > MAX_SECTOR || !seen.insert(list) {
            return None;
        }
        let bytes = layout.sector(reader, list)?;
        let (listed, next) = bytes.split_at(layout.sector_size - 4);
        let missing = count - table_sectors.len();
        table_sectors.extend(
            listed
                .as_chunks::<4>()
                .0
                .iter()
                .take(missing)
                .map(|n| u32::from_le_bytes(*n)),
        );
        list = u32_at(next, 0)?;
    }
    let mut table = Vec::new();
    for sector in table_sectors {
        let bytes = layout.sector(reader, sector)?;
        table.extend(
            bytes
                .as_chunks::<4>()
                .0
                .iter()
                .map(|next| u32::from_le_bytes(*next)),
        );
    }
    Some(table)
}

/// The name of the directory entry `entry`, or `None` when it does not read: its length, with
/// the closing null, is an even number of bytes from 2 to 64.
fn stream_name(entry: &[u8; ENTRY]) -> Option<String> {
    let length = usize::from(u16_at(entry, 64)?);
    if !(2..=64).contains(&length) || length % 2 != 0 {
        return None;
    }
    let units: Vec<u16> = entry
        .get(..length - 2)?
        .as_chunks::<2>()
        .0
        .iter()
        .map(|unit| u16::from_le_bytes(*unit))
        .collect();
    String::from_utf16(&units).ok()
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::{END_OF_CHAIN, ENTRY, HEADER, SIGNATURE, kind};
    use crate::CompoundFile;

    /// A sector that the allocation table marks free, and one that holds the table.
    const FREE: u32 = 0xFFFF_FFFF;
    const FAT_SECTOR: u32 = 0xFFFF_FFFD;
    const LIST_SECTOR: u32 = 0xFFFF_FFFC;

    /// A directory entry of the type `kind` with the name `name`.
    fn entry(name: &str, kind: u8) -> Vec<u8> {
        let mut entry = vec![0; ENTRY];
        let units: Vec<u8> = name.encode_utf16().flat_map(u16::to_le_bytes).collect();
        entry[..units.len()].copy_from_slice(&units);
        let length = u16::try_from(units.len() + 2).unwrap();
        entry[64..66].copy_from_slice(&length.to_le_bytes());
        entry[66] = kind;
        entry
    }

    /// The header of a version 3 compound file with `table_sectors` sectors of the allocation
    /// table, the first 109 of them listed in the header from sector 0 on, the rest in the list
    /// sector `list`, and the directory at `directory`.
    fn header(table_sectors: u32, list: u32, directory: u32) -> Vec<u8> {
        let mut header = vec![0; HEADER];
        let mut put =
            |at: usize, value: u32| header[at..at + 4].copy_from_slice(&value.to_le_bytes());
        put(0x18, 0x0003_003E);
        put(0x1C, 0x0009_FFFE);
        put(0x20, 6);
        put(0x2C, table_sectors);
        put(0x30, directory);
        put(0x38, 4096);
        put(0x3C, END_OF_CHAIN);
        put(0x44, list);
        put(0x48, u32::from(list != END_OF_CHAIN));
        for (slot, index) in (0..109_u32).enumerate() {
            put(
                0x4C + 4 * slot,
                if index < table_sectors { index } else { FREE },
            );
        }
        header[..8].copy_from_slice(&SIGNATURE);
        header
    }

    /// A directory sector that holds the root and the streams `streams`.
    fn directory(streams: &[&str]) -> Vec<u8> {
        let mut directory = entry("Root Entry", 5);
        for stream in streams {
            directory.extend(entry(stream, 2));
        }
        directory.resize(512, 0);
        directory
    }

    /// The sector of the 128 numbers `next`, then free sectors.
    fn sector(next: &[u32]) -> Vec<u8> {
        let mut numbers = next.to_vec();
        numbers.resize(128, FREE);
        numbers
            .iter()
            .flat_map(|number| number.to_le_bytes())
            .collect()
    }

    /// A version 3 compound file whose sector 0 holds the allocation table and whose sector 1
    /// holds the directory: the root and the streams `streams`.
    fn compound_file(streams: &[&str]) -> Vec<u8> {
        let mut file = header(1, END_OF_CHAIN, 1);
        file.extend(sector(&[FAT_SECTOR, END_OF_CHAIN]));
        file.extend(directory(streams));
        file
    }

    fn kind_of(bytes: &[u8]) -> CompoundFile {
        kind(&mut Cursor::new(bytes), u64::try_from(bytes.len()).unwrap())
    }

    #[test]
    fn tells_an_encrypted_document_from_a_word_97_document_and_another_compound_file() {
        let encrypted = compound_file(&["EncryptionInfo", "EncryptedPackage"]);
        assert_eq!(kind_of(&encrypted), CompoundFile::Encrypted);
        assert_eq!(
            kind_of(&compound_file(&["WordDocument", "1Table"])),
            CompoundFile::WordBinary
        );
        assert_eq!(kind_of(&compound_file(&["Workbook"])), CompoundFile::Other);
        assert_eq!(
            kind_of(&compound_file(&["EncryptedPackage"])),
            CompoundFile::Other
        );
    }

    #[test]
    fn reads_the_allocation_table_past_the_sectors_that_the_header_lists() {
        // Sectors 0 to 109 hold the table, sector 110 lists the last of them and sector 111
        // holds the directory, whose place in the chain only the table's first sector gives.
        let mut first = vec![FAT_SECTOR; 110];
        first.extend([LIST_SECTOR, END_OF_CHAIN]);
        let mut file = header(110, 110, 111);
        file.extend(sector(&first));
        for _ in 1..110 {
            file.extend(sector(&[]));
        }
        let mut list = sector(&[109]);
        list[508..].copy_from_slice(&END_OF_CHAIN.to_le_bytes());
        file.extend(list);
        file.extend(directory(&["EncryptionInfo", "EncryptedPackage"]));
        assert_eq!(kind_of(&file), CompoundFile::Encrypted);
        file[0x48..0x4C].copy_from_slice(&0_u32.to_le_bytes());
        file[0x44..0x48].copy_from_slice(&END_OF_CHAIN.to_le_bytes());
        assert_eq!(kind_of(&file), CompoundFile::Corrupt);
    }

    #[test]
    fn a_compound_file_whose_header_or_directory_does_not_read_is_corrupt() {
        let good = compound_file(&["EncryptionInfo", "EncryptedPackage"]);
        assert_eq!(kind_of(&good[..HEADER + 100]), CompoundFile::Corrupt);
        let mut shifted = good.clone();
        shifted.drain(0x20..0x22);
        assert_eq!(kind_of(&shifted), CompoundFile::Corrupt);
        let mut looped = good.clone();
        looped[HEADER + 4..HEADER + 8].copy_from_slice(&1_u32.to_le_bytes());
        assert_eq!(kind_of(&looped), CompoundFile::Corrupt);
        let mut long_name = good;
        long_name[HEADER + 512 + ENTRY + 64] = 66;
        assert_eq!(kind_of(&long_name), CompoundFile::Corrupt);
    }
}
