//! The tables of a TrueType font that hinting reads: `head`, `maxp`, `hhea`, `hmtx`, `loca`,
//! `glyf`, `cvt `, `fpgm`, `prep` and `LTSH` (OpenType specification, chapter "Font tables").

use crate::Error;

/// Reads a big-endian `u16` at `at`.
pub(crate) fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    let bytes: [u8; 2] = data.get(at..at.checked_add(2)?)?.try_into().ok()?;
    Some(u16::from_be_bytes(bytes))
}

/// Reads a big-endian `i16` at `at`.
pub(crate) fn i16_at(data: &[u8], at: usize) -> Option<i16> {
    u16_at(data, at).map(|v| i16::from_be_bytes(v.to_be_bytes()))
}

/// Reads a big-endian `u32` at `at`.
pub(crate) fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    let bytes: [u8; 4] = data.get(at..at.checked_add(4)?)?.try_into().ok()?;
    Some(u32::from_be_bytes(bytes))
}

/// The limits that the `maxp` table sets for the programs.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Limits {
    pub(crate) twilight_points: u16,
    pub(crate) storage: u16,
    pub(crate) function_defs: u16,
    pub(crate) stack: u16,
}

/// The bit of the `head` flags that says that instructions may alter advance widths.
const ALTERS_ADVANCE: u16 = 1 << 4;

/// A TrueType font, borrowed from its file's bytes.
#[derive(Clone, Copy, Debug)]
pub struct Font<'a> {
    units_per_em: u16,
    flags: u16,
    long_loca: bool,
    glyphs: u16,
    limits: Limits,
    metrics: u16,
    hmtx: &'a [u8],
    loca: &'a [u8],
    glyf: &'a [u8],
    cvt: &'a [u8],
    fpgm: &'a [u8],
    prep: &'a [u8],
    ltsh: &'a [u8],
}

impl<'a> Font<'a> {
    /// Reads the tables of the font in `data`, a TrueType file (not a collection).
    ///
    /// # Errors
    ///
    /// [`Error::Table`] when a table that hinting needs is missing or too short, or when the
    /// units per em are zero. The `cvt `, `fpgm`, `prep` and `LTSH` tables are optional.
    pub fn parse(data: &'a [u8]) -> Result<Self, Error> {
        Self::parse_index(data, 0)
    }

    /// Reads the tables of face `index` in `data`, a TrueType collection, or of the font in
    /// `data` when it is a TrueType file and `index` is 0.
    ///
    /// # Errors
    ///
    /// As [`Font::parse`], and [`Error::Table`] naming `ttcf` when the data holds no face
    /// `index`.
    pub fn parse_index(data: &'a [u8], index: u32) -> Result<Self, Error> {
        let directory = directory(data, index).ok_or(Error::Table("ttcf"))?;
        let find = |tag: &str| find(data, directory, tag);
        let table = |tag: &'static str| find(tag).ok_or(Error::Table(tag));
        let head = table("head")?;
        let maxp = table("maxp")?;
        let hhea = table("hhea")?;
        let field = |table: &[u8], at, tag| u16_at(table, at).ok_or(Error::Table(tag));
        let limits = Limits {
            twilight_points: field(maxp, 16, "maxp")?,
            storage: field(maxp, 18, "maxp")?,
            function_defs: field(maxp, 20, "maxp")?,
            stack: field(maxp, 24, "maxp")?,
        };
        let units_per_em = field(head, 18, "head")?;
        if units_per_em == 0 {
            return Err(Error::Table("head"));
        }
        Ok(Self {
            units_per_em,
            flags: field(head, 16, "head")?,
            long_loca: field(head, 50, "head")? == 1,
            glyphs: field(maxp, 4, "maxp")?,
            limits,
            metrics: field(hhea, 34, "hhea")?,
            hmtx: table("hmtx")?,
            loca: table("loca")?,
            glyf: table("glyf")?,
            cvt: find("cvt ").unwrap_or_default(),
            fpgm: find("fpgm").unwrap_or_default(),
            prep: find("prep").unwrap_or_default(),
            ltsh: find("LTSH").unwrap_or_default(),
        })
    }

    /// Whether the advance of `glyph` scales linearly at `ppem`, so that hinting does not move
    /// it: the font has instructions, and its `head` flags say that they do not alter advance
    /// widths (bit 4 clear), or its `LTSH` table gives the glyph a linear threshold at or below
    /// `ppem`. An `LTSH` table whose glyph count differs from `maxp` counts as missing.
    pub(crate) fn scales_linearly(&self, glyph: u16, ppem: u16) -> bool {
        if self.fpgm.is_empty() && self.prep.is_empty() {
            return false;
        }
        if self.flags & ALTERS_ADVANCE == 0 {
            return true;
        }
        let threshold = (u16_at(self.ltsh, 2) == Some(self.glyphs))
            .then(|| self.ltsh.get(4 + usize::from(glyph)))
            .flatten();
        threshold.is_some_and(|&pels| u16::from(pels) <= ppem)
    }

    /// The font's units per em.
    #[must_use]
    pub fn units_per_em(&self) -> u16 {
        self.units_per_em
    }

    /// The number of glyphs in the font.
    #[must_use]
    pub fn glyph_count(&self) -> u16 {
        self.glyphs
    }

    /// The advance width of `glyph` in font units, from `hmtx`.
    #[must_use]
    pub fn advance(&self, glyph: u16) -> Option<u16> {
        let record = glyph.min(self.metrics.checked_sub(1)?);
        u16_at(self.hmtx, usize::from(record) * 4)
    }

    /// The left side bearing of `glyph` in font units, from `hmtx`.
    pub(crate) fn left_side_bearing(&self, glyph: u16) -> Option<i16> {
        let metrics = usize::from(self.metrics);
        let index = usize::from(glyph);
        if index < metrics {
            i16_at(self.hmtx, index * 4 + 2)
        } else {
            i16_at(self.hmtx, metrics * 4 + (index - metrics) * 2)
        }
    }

    /// The bytes of `glyph` in `glyf`, empty for a glyph without an outline.
    pub(crate) fn glyph_data(&self, glyph: u16) -> Result<&'a [u8], Error> {
        let index = usize::from(glyph);
        let offset = |i: usize| {
            if self.long_loca {
                u32_at(self.loca, i * 4).and_then(|v| usize::try_from(v).ok())
            } else {
                u16_at(self.loca, i * 2).map(|v| usize::from(v) * 2)
            }
        };
        let (start, end) = offset(index)
            .zip(offset(index + 1))
            .ok_or(Error::Glyph(glyph))?;
        if end <= start {
            return Ok(&[]);
        }
        self.glyf.get(start..end).ok_or(Error::Glyph(glyph))
    }

    /// The program limits of `maxp`.
    pub(crate) fn limits(&self) -> Limits {
        self.limits
    }

    /// The control values in font units, from `cvt `.
    pub(crate) fn control_values(&self) -> impl Iterator<Item = i16> + '_ {
        self.cvt
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&c| i16::from_be_bytes(c))
    }

    /// The font program, from `fpgm`.
    pub(crate) fn font_program(&self) -> &'a [u8] {
        self.fpgm
    }

    /// The control value program, from `prep`.
    pub(crate) fn control_value_program(&self) -> &'a [u8] {
        self.prep
    }
}

/// The offset of the table directory of face `index` in `data`: the one at the start of a font
/// file, or the one that a collection's header gives (OpenType specification, "Font
/// Collections").
fn directory(data: &[u8], index: u32) -> Option<usize> {
    if data.get(..4) != Some(b"ttcf") {
        return (index == 0).then_some(0);
    }
    if index >= u32_at(data, 8)? {
        return None;
    }
    let entry = 12 + 4 * usize::try_from(index).ok()?;
    usize::try_from(u32_at(data, entry)?).ok()
}

/// The bytes of the table `tag` in `data`, from the table directory at `directory`.
fn find<'a>(data: &'a [u8], directory: usize, tag: &str) -> Option<&'a [u8]> {
    let count = usize::from(u16_at(data, directory.checked_add(4)?)?);
    (0..count).find_map(|i| {
        let record = directory + 12 + i * 16;
        if data.get(record..record + 4)? != tag.as_bytes() {
            return None;
        }
        let offset = usize::try_from(u32_at(data, record + 8)?).ok()?;
        let length = usize::try_from(u32_at(data, record + 12)?).ok()?;
        data.get(offset..offset.checked_add(length)?)
    })
}
