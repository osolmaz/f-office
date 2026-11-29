//! Reading a JPEG file (T.81 Annex B): its segments, its frame, and the quantized
//! coefficients of every block from sequential (Annex F) and progressive (Annex G) Huffman
//! scans of 8-bit samples.

use crate::Error;
use crate::huffman::{Reader, Table};
use crate::tables::ZIGZAG;

/// The most scans that hold one component in a valid frame: a scan codes at least one bit of
/// each of its components' coefficients, and each of the 64 coefficients of a component is
/// coded once at each of the 14 bit places that the successive approximation of 8-bit samples
/// can give (T.81 G.1.1.1.1, `Al` of 0 to 13). A frame may hold this many scans for each of its
/// components; only a hostile file holds more.
const SCANS_PER_COMPONENT: usize = 64 * 14;

/// The most quantization tables that a frame can name (T.81 B.2.2, `Tq` of 0 to 3).
const QUANTIZATION_TABLES: usize = 4;

/// The most components that one scan holds (T.81 B.2.3, `Ns` of 1 to 4).
const SCAN_COMPONENTS: usize = 4;

/// One of the four quantization tables that a component of a frame can name (T.81 B.2.2,
/// `Tq` of 0 to 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableIndex {
    /// Table 0.
    Zero,
    /// Table 1.
    One,
    /// Table 2.
    Two,
    /// Table 3.
    Three,
}

impl TableIndex {
    /// The table that `Tq` names, or `None` for a number above the last table.
    const fn of(tq: u8) -> Option<Self> {
        match tq {
            0 => Some(Self::Zero),
            1 => Some(Self::One),
            2 => Some(Self::Two),
            3 => Some(Self::Three),
            _ => None,
        }
    }
}

/// A component as the frame header gives it: its identifier, its sampling factors across and
/// down, and the quantization table that it names, `None` for a number above the last table.
type Part = (u8, usize, usize, Option<TableIndex>);

/// One component of a frame with its coefficients.
#[derive(Clone, Debug)]
pub struct Component {
    /// Its identifier in the frame.
    pub id: u8,
    /// Its horizontal and vertical sampling factors.
    pub sampling: (usize, usize),
    /// The quantization table that it names.
    pub table: TableIndex,
    /// The blocks across and down that its own samples fill.
    pub own: (usize, usize),
    /// The blocks across and down that whole MCUs hold.
    pub full: (usize, usize),
    /// The quantized coefficients of each block in natural order, row by row over `full`.
    pub blocks: Vec<[i32; 64]>,
}

/// A frame with all its coefficients.
#[derive(Clone, Debug)]
pub struct Frame {
    /// The width in pixels.
    pub width: usize,
    /// The height in pixels.
    pub height: usize,
    /// Whether the scans are progressive.
    pub progressive: bool,
    /// The components.
    pub components: Vec<Component>,
    /// The quantization tables in natural order.
    pub tables: [[u16; 64]; QUANTIZATION_TABLES],
    /// Whether three components hold Y, Cb and Cr, which an Adobe segment may deny.
    pub ycc: bool,
}

/// What one scan codes: its components with their DC and AC tables, the spectral selection
/// and the successive approximation (T.81 B.2.3).
struct Scan {
    components: Vec<(usize, usize, usize)>,
    start: usize,
    end: usize,
    high: u32,
    low: u32,
}

impl Frame {
    /// The quantization table that `component` names, in natural order.
    #[must_use]
    pub const fn table(&self, component: &Component) -> [u16; 64] {
        let [zero, one, two, three] = self.tables;
        match component.table {
            TableIndex::Zero => zero,
            TableIndex::One => one,
            TableIndex::Two => two,
            TableIndex::Three => three,
        }
    }
}

/// The state of the reading.
struct Parser<'a> {
    data: &'a [u8],
    at: usize,
    tables: [[u16; 64]; QUANTIZATION_TABLES],
    dc: [Option<Table>; 4],
    ac: [Option<Table>; 4],
    restart: usize,
    frame: Option<Frame>,
    adobe: Option<u8>,
    max_bytes: u64,
    /// The scans read so far.
    scans: usize,
    /// The blocks that may still decode after the data of their scan has ended: as many as the
    /// frame holds, so that a file cut short inside one scan decodes, and a file whose scans
    /// hold no data is refused before it decodes the frame again for each of them.
    without_data: usize,
}

/// A big-endian 16-bit number at `at`.
fn u16_at(data: &[u8], at: usize) -> Option<usize> {
    Some(usize::from(u16::from_be_bytes([
        *data.get(at)?,
        *data.get(at + 1)?,
    ])))
}

/// Reads the frame and the coefficients of a JPEG file, whose coefficient blocks may take at
/// most `max_bytes`.
///
/// # Errors
///
/// Returns an error when the file is not a JPEG file, is cut short or broken, uses a process
/// other than the sequential or progressive Huffman ones of 8-bit samples, or has a frame whose
/// blocks need more than `max_bytes`. A file with more than one frame, with more scans than a
/// valid frame holds, or whose scans run out of data for more blocks than the frame holds is
/// broken or cut short.
pub fn read(data: &[u8], max_bytes: u64) -> Result<Frame, Error> {
    if !data.starts_with(&[0xFF, 0xD8]) {
        return Err(Error::NotJpeg);
    }
    let mut parser = Parser {
        data,
        at: 2,
        tables: [[0; 64]; QUANTIZATION_TABLES],
        dc: [None, None, None, None],
        ac: [None, None, None, None],
        restart: 0,
        frame: None,
        adobe: None,
        max_bytes,
        scans: 0,
        without_data: 0,
    };
    while let Some(marker) = parser.next_marker() {
        if marker == 0xD9 {
            break;
        }
        parser.segment(marker)?;
    }
    let mut frame = parser.frame.ok_or(Error::Truncated)?;
    frame.tables = parser.tables;
    frame.ycc = parser.adobe != Some(0);
    Ok(frame)
}

impl Parser<'_> {
    /// The next marker, past any fill bytes and stray data, or none at the end.
    fn next_marker(&mut self) -> Option<u8> {
        loop {
            let (&a, &b) = (self.data.get(self.at)?, self.data.get(self.at + 1)?);
            if a == 0xFF && b != 0xFF && b != 0 {
                self.at += 2;
                return Some(b);
            }
            self.at += 1;
        }
    }

    /// Reads the segment of a marker, after the marker.
    fn segment(&mut self, marker: u8) -> Result<(), Error> {
        if marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            return Ok(());
        }
        let length = u16_at(self.data, self.at).ok_or(Error::Truncated)?;
        let body = self
            .data
            .get(self.at + 2..self.at + length)
            .ok_or(Error::Truncated)?;
        self.at += length;
        match marker {
            0xDB => self.quantization(body),
            0xC4 => self.huffman(body),
            0xDD => {
                self.restart = u16_at(body, 0).ok_or(Error::Truncated)?;
                Ok(())
            }
            0xEE if body.starts_with(b"Adobe") => {
                self.adobe = body.get(11).copied();
                Ok(())
            }
            0xC0..=0xC2 => self.start_frame(body, marker == 0xC2),
            0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF => Err(Error::Unsupported("process")),
            0xDA => self.scan(body),
            _ => Ok(()),
        }
    }

    /// A DQT segment (T.81 B.2.4.1).
    fn quantization(&mut self, body: &[u8]) -> Result<(), Error> {
        let mut at = 0;
        while let Some(&head) = body.get(at) {
            let wide = head >> 4 != 0;
            let table = self
                .tables
                .get_mut(usize::from(head & 15))
                .ok_or(Error::Invalid("table"))?;
            for (k, &natural) in ZIGZAG.iter().enumerate() {
                let value = if wide {
                    u16_at(body, at + 1 + 2 * k).and_then(|v| u16::try_from(v).ok())
                } else {
                    body.get(at + 1 + k).map(|&v| u16::from(v))
                };
                if let Some(slot) = table.get_mut(natural) {
                    *slot = value.ok_or(Error::Truncated)?;
                }
            }
            at += if wide { 129 } else { 65 };
        }
        Ok(())
    }

    /// A DHT segment (T.81 B.2.4.2).
    fn huffman(&mut self, body: &[u8]) -> Result<(), Error> {
        let mut at = 0;
        while let Some(&head) = body.get(at) {
            let counts = body.get(at + 1..at + 17).ok_or(Error::Truncated)?;
            let total: usize = counts.iter().map(|&c| usize::from(c)).sum();
            let symbols = body.get(at + 17..at + 17 + total).ok_or(Error::Truncated)?;
            let table = Some(Table::new(counts, symbols)?);
            let slots = if head >> 4 == 0 {
                &mut self.dc
            } else {
                &mut self.ac
            };
            *slots
                .get_mut(usize::from(head & 15))
                .ok_or(Error::Invalid("table"))? = table;
            at += 17 + total;
        }
        Ok(())
    }

    /// A SOF segment (T.81 B.2.2). A file of the sequential or the progressive process holds one
    /// frame (T.81 B.2.1), so a second one is refused.
    fn start_frame(&mut self, body: &[u8], progressive: bool) -> Result<(), Error> {
        if self.frame.is_some() {
            return Err(Error::Invalid("second frame"));
        }
        if body.first() != Some(&8) {
            return Err(Error::Unsupported("sample precision"));
        }
        let height = u16_at(body, 1).ok_or(Error::Truncated)?;
        let width = u16_at(body, 3).ok_or(Error::Truncated)?;
        let count = usize::from(*body.get(5).ok_or(Error::Truncated)?);
        let fields = body.get(6..6 + 3 * count).ok_or(Error::Truncated)?;
        let parts: Vec<Part> = fields
            .as_chunks::<3>()
            .0
            .iter()
            .map(|&[id, sampling, table]| {
                (
                    id,
                    usize::from(sampling >> 4),
                    usize::from(sampling & 15),
                    TableIndex::of(table),
                )
            })
            .collect();
        let most = |pick: fn(&Part) -> usize| parts.iter().map(pick).max().unwrap_or(0);
        let (h_max, v_max) = (most(|p| p.1), most(|p| p.2));
        if width == 0
            || height == 0
            || h_max == 0
            || v_max == 0
            || parts.iter().any(|p| p.1 == 0 || p.2 == 0)
        {
            return Err(Error::Invalid("frame"));
        }
        let named = parts
            .into_iter()
            .map(|(id, h, v, table)| Some((id, h, v, table?)))
            .collect::<Option<Vec<_>>>();
        let Some(parts) = named else {
            return Err(Error::Invalid("quantization table"));
        };
        let mcus = (width.div_ceil(8 * h_max), height.div_ceil(8 * v_max));
        // The blocks are the decoder's largest allocation, and its other buffers are smaller,
        // so the limit is checked on them before any of them is made.
        let blocks = parts.iter().try_fold(0_usize, |sum, &(_, h, v, _)| {
            sum.checked_add(mcus.0.checked_mul(h)?.checked_mul(mcus.1.checked_mul(v)?)?)
        });
        let max_bytes = self.max_bytes;
        let Some(blocks) = blocks.filter(|blocks| {
            blocks
                .checked_mul(size_of::<[i32; 64]>())
                .and_then(|bytes| u64::try_from(bytes).ok())
                .is_some_and(|bytes| bytes <= max_bytes)
        }) else {
            return Err(Error::Limit);
        };
        self.without_data = blocks;
        let components = parts
            .into_iter()
            .map(|(id, h, v, table)| {
                let full = (mcus.0 * h, mcus.1 * v);
                Component {
                    id,
                    sampling: (h, v),
                    table,
                    own: (
                        (width * h).div_ceil(h_max).div_ceil(8),
                        (height * v).div_ceil(v_max).div_ceil(8),
                    ),
                    full,
                    blocks: vec![[0; 64]; full.0 * full.1],
                }
            })
            .collect();
        self.frame = Some(Frame {
            width,
            height,
            progressive,
            components,
            tables: [[0; 64]; QUANTIZATION_TABLES],
            ycc: true,
        });
        Ok(())
    }

    /// A SOS segment and the entropy-coded data after it (T.81 B.2.3). A frame holds at most
    /// [`SCANS_PER_COMPONENT`] scans for each of its components. A scan holds 1 to
    /// [`SCAN_COMPONENTS`] components of the frame, each once, and an AC scan of a progressive
    /// frame holds one (T.81 G.1.1.1.1).
    fn scan(&mut self, body: &[u8]) -> Result<(), Error> {
        let frame = self
            .frame
            .as_mut()
            .ok_or(Error::Invalid("scan before frame"))?;
        self.scans += 1;
        if self.scans > SCANS_PER_COMPONENT.saturating_mul(frame.components.len()) {
            return Err(Error::Invalid("scan count"));
        }
        let count = usize::from(*body.first().ok_or(Error::Truncated)?);
        if !(1..=SCAN_COMPONENTS).contains(&count) {
            return Err(Error::Invalid("scan component count"));
        }
        let mut components: Vec<(usize, usize, usize)> = Vec::with_capacity(count);
        for k in 0..count {
            let (&id, &tables) = (
                body.get(1 + 2 * k).ok_or(Error::Truncated)?,
                body.get(2 + 2 * k).ok_or(Error::Truncated)?,
            );
            let index = frame
                .components
                .iter()
                .position(|c| c.id == id)
                .filter(|&index| components.iter().all(|&(other, _, _)| other != index))
                .ok_or(Error::Invalid("scan component"))?;
            components.push((index, usize::from(tables >> 4), usize::from(tables & 15)));
        }
        let field = |offset: usize| {
            body.get(1 + 2 * count + offset)
                .copied()
                .ok_or(Error::Truncated)
        };
        let approximation = field(2)?;
        let scan = Scan {
            components,
            start: usize::from(field(0)?),
            end: usize::from(field(1)?),
            high: u32::from(approximation >> 4),
            low: u32::from(approximation & 15),
        };
        if frame.progressive && scan.start > 0 && scan.components.len() > 1 {
            return Err(Error::Invalid("scan component count"));
        }
        let mut reader = Reader::new(self.data, self.at);
        let tables = (&self.dc, &self.ac);
        let coding = Coding {
            tables,
            restart: self.restart,
            without_data: &mut self.without_data,
        };
        decode_scan(frame, &scan, coding, &mut reader)?;
        self.at = reader.at;
        Ok(())
    }
}

/// The blocks of a scan in their order, with the number of blocks of each unit: each MCU when
/// the scan holds several components, or each block of the component's own samples when it
/// holds one (T.81 A.2).
fn units(frame: &Frame, scan: &Scan) -> (Vec<(usize, usize)>, usize) {
    let Some(&(first, _, _)) = scan.components.first() else {
        return (Vec::new(), 1);
    };
    let Some(one) = frame.components.get(first) else {
        return (Vec::new(), 1);
    };
    if scan.components.len() == 1 {
        let (across, down) = one.own;
        let blocks = (0..down)
            .flat_map(|y| (0..across).map(move |x| (first, y * one.full.0 + x)))
            .collect();
        return (blocks, 1);
    }
    let mcus = (one.full.0 / one.sampling.0, one.full.1 / one.sampling.1);
    let mut blocks = Vec::new();
    let mut unit = 0;
    for my in 0..mcus.1 {
        for mx in 0..mcus.0 {
            let before = blocks.len();
            for &(index, _, _) in &scan.components {
                let Some(c) = frame.components.get(index) else {
                    continue;
                };
                let (h, v) = c.sampling;
                for y in 0..v {
                    blocks.extend((0..h).map(|x| (index, (my * v + y) * c.full.0 + mx * h + x)));
                }
            }
            unit = blocks.len() - before;
        }
    }
    (blocks, unit.max(1))
}

/// The DC and AC tables of a decoder.
type Tables<'t> = (&'t [Option<Table>; 4], &'t [Option<Table>; 4]);

/// What codes the data of a scan: the tables, the restart interval, and the count of blocks
/// that may still decode after the data has ended.
struct Coding<'c> {
    tables: Tables<'c>,
    restart: usize,
    without_data: &'c mut usize,
}

/// The state that a scan keeps from block to block: the DC predictions and the run of
/// blocks that end early in a progressive AC scan.
struct State {
    predictions: Vec<i32>,
    end_run: u32,
}

/// Decodes the entropy-coded data of a scan into the frame's blocks. A block that starts after
/// the data has ended decodes on zero bits, as long as the count of such blocks allows it.
fn decode_scan(
    frame: &mut Frame,
    scan: &Scan,
    coding: Coding<'_>,
    reader: &mut Reader<'_>,
) -> Result<(), Error> {
    let Coding {
        tables,
        restart,
        without_data,
    } = coding;
    let mut state = State {
        predictions: vec![0; frame.components.len()],
        end_run: 0,
    };
    let progressive = frame.progressive;
    let (blocks, unit) = units(frame, scan);
    for (count, unit) in blocks.chunks(unit).enumerate() {
        if restart > 0 && count > 0 && count % restart == 0 {
            reader.restart();
            state.predictions.iter_mut().for_each(|p| *p = 0);
            state.end_run = 0;
        }
        for &(index, block) in unit {
            if reader.ended() {
                *without_data = without_data.checked_sub(1).ok_or(Error::Truncated)?;
            }
            let (_, dc, ac) = scan
                .components
                .iter()
                .find(|c| c.0 == index)
                .copied()
                .ok_or(Error::Invalid("scan component"))?;
            let coefficients = frame
                .components
                .get_mut(index)
                .and_then(|c| c.blocks.get_mut(block))
                .ok_or(Error::Invalid("block"))?;
            let prediction = state
                .predictions
                .get_mut(index)
                .ok_or(Error::Invalid("block"))?;
            let dc = tables.0.get(dc).and_then(Option::as_ref);
            let ac = tables.1.get(ac).and_then(Option::as_ref);
            let mut block = Block {
                coefficients,
                dc,
                ac,
            };
            if progressive {
                progressive_block(&mut block, scan, (prediction, &mut state.end_run), reader)?;
            } else {
                sequential_block(&mut block, prediction, reader)?;
            }
        }
    }
    Ok(())
}

/// One block of a scan with the tables that code it.
struct Block<'b> {
    coefficients: &'b mut [i32; 64],
    dc: Option<&'b Table>,
    ac: Option<&'b Table>,
}

/// Sets the coefficient at zigzag place `k`.
fn set(coefficients: &mut [i32; 64], k: usize, value: i32) -> Result<(), Error> {
    let natural = *ZIGZAG.get(k).ok_or(Error::Invalid("coefficient place"))?;
    *coefficients
        .get_mut(natural)
        .ok_or(Error::Invalid("coefficient place"))? = value;
    Ok(())
}

/// The DC prediction after the next difference of a block (T.81 F.2.2.1). The differences of
/// a file of 8-bit samples keep it far inside `i32`; a file whose differences add up beyond it
/// is invalid.
fn predict(prediction: &mut i32, reader: &mut Reader<'_>, dc: &Table) -> Result<(), Error> {
    let size = reader.symbol(dc)?;
    let difference = reader.value(u32::from(size))?;
    *prediction = prediction
        .checked_add(difference)
        .ok_or(Error::Invalid("DC value"))?;
    Ok(())
}

/// A value of a progressive scan times 2 to the power `low`, the point transform of T.81
/// G.1.1.1.1; a value that leaves `i32` is invalid.
fn scaled(value: i32, low: u32) -> Result<i32, Error> {
    1i32.checked_shl(low)
        .and_then(|step| value.checked_mul(step))
        .ok_or(Error::Invalid("coefficient"))
}

/// A block of a sequential scan (T.81 F.2.2).
fn sequential_block(
    block: &mut Block<'_>,
    prediction: &mut i32,
    reader: &mut Reader<'_>,
) -> Result<(), Error> {
    let dc = block.dc.ok_or(Error::Invalid("no DC table"))?;
    let ac = block.ac.ok_or(Error::Invalid("no AC table"))?;
    predict(prediction, reader, dc)?;
    set(block.coefficients, 0, *prediction)?;
    let mut k = 1;
    while k < 64 {
        let symbol = reader.symbol(ac)?;
        let (run, size) = (usize::from(symbol >> 4), u32::from(symbol & 15));
        if size == 0 && run != 15 {
            break;
        }
        k += run;
        if size != 0 {
            set(block.coefficients, k, reader.value(size)?)?;
        }
        k += 1;
    }
    Ok(())
}

/// A block of a progressive scan (T.81 G.1.2).
fn progressive_block(
    block: &mut Block<'_>,
    scan: &Scan,
    (prediction, end_run): (&mut i32, &mut u32),
    reader: &mut Reader<'_>,
) -> Result<(), Error> {
    match (scan.start, scan.high) {
        (0, 0) => {
            let dc = block.dc.ok_or(Error::Invalid("no DC table"))?;
            predict(prediction, reader, dc)?;
            set(block.coefficients, 0, scaled(*prediction, scan.low)?)
        }
        (0, _) => {
            if reader.bit() == 1 {
                block.coefficients[0] |= 1 << scan.low;
            }
            Ok(())
        }
        (_, 0) => first_ac(block, scan, end_run, reader),
        _ => refine_ac(block, scan, end_run, reader),
    }
}

/// The first AC scan of a band (T.81 G.1.2.2).
fn first_ac(
    block: &mut Block<'_>,
    scan: &Scan,
    end_run: &mut u32,
    reader: &mut Reader<'_>,
) -> Result<(), Error> {
    if *end_run > 0 {
        *end_run -= 1;
        return Ok(());
    }
    let ac = block.ac.ok_or(Error::Invalid("no AC table"))?;
    let mut k = scan.start;
    while k <= scan.end {
        let symbol = reader.symbol(ac)?;
        let (run, size) = (u32::from(symbol >> 4), u32::from(symbol & 15));
        if size == 0 && run < 15 {
            *end_run = (1 << run) - 1 + reader.bits(run);
            break;
        }
        k += usize::try_from(run).unwrap_or(0);
        if size != 0 {
            set(
                block.coefficients,
                k,
                scaled(reader.value(size)?, scan.low)?,
            )?;
        }
        k += 1;
    }
    Ok(())
}

/// Adds the bit of the current approximation to a coefficient that is not zero.
fn correct(value: &mut i32, bit: u32, step: i32) {
    if bit == 1 && *value & step == 0 {
        *value += if *value >= 0 { step } else { -step };
    }
}

/// A refinement AC scan (T.81 G.1.2.3).
fn refine_ac(
    block: &mut Block<'_>,
    scan: &Scan,
    end_run: &mut u32,
    reader: &mut Reader<'_>,
) -> Result<(), Error> {
    let step = 1i32 << scan.low;
    let mut k = scan.start;
    if *end_run == 0 {
        let ac = block.ac.ok_or(Error::Invalid("no AC table"))?;
        while k <= scan.end {
            let symbol = reader.symbol(ac)?;
            let (run, size) = (u32::from(symbol >> 4), symbol & 15);
            if size == 0 && run < 15 {
                *end_run = (1 << run) + reader.bits(run);
                break;
            }
            let value = if size == 0 {
                0
            } else if reader.bit() == 1 {
                step
            } else {
                -step
            };
            k = refine_run(
                block.coefficients,
                (k, scan.end),
                (run, value, step),
                reader,
            )?;
        }
    }
    if *end_run > 0 {
        refine_rest(block.coefficients, (k, scan.end), step, reader)?;
        *end_run -= 1;
    }
    Ok(())
}

/// Goes past `run` zero coefficients of a refinement, correcting the ones that are not zero,
/// and sets the next zero one to `value`; gives the zigzag place after it.
fn refine_run(
    coefficients: &mut [i32; 64],
    (mut k, end): (usize, usize),
    (mut run, value, step): (u32, i32, i32),
    reader: &mut Reader<'_>,
) -> Result<usize, Error> {
    while k <= end {
        let natural = *ZIGZAG.get(k).ok_or(Error::Invalid("coefficient place"))?;
        let coefficient = coefficients
            .get_mut(natural)
            .ok_or(Error::Invalid("coefficient place"))?;
        k += 1;
        if *coefficient != 0 {
            correct(coefficient, reader.bit(), step);
        } else if run == 0 {
            *coefficient = value;
            break;
        } else {
            run -= 1;
        }
    }
    Ok(k)
}

/// Corrects the coefficients that are not zero from `k` to the band's end, in a block that
/// ends early.
fn refine_rest(
    coefficients: &mut [i32; 64],
    (start, end): (usize, usize),
    step: i32,
    reader: &mut Reader<'_>,
) -> Result<(), Error> {
    for k in start..=end {
        let natural = *ZIGZAG.get(k).ok_or(Error::Invalid("coefficient place"))?;
        let coefficient = coefficients
            .get_mut(natural)
            .ok_or(Error::Invalid("coefficient place"))?;
        if *coefficient != 0 {
            correct(coefficient, reader.bit(), step);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
