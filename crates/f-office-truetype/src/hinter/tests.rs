//! The hinter on fonts built in code: the advance from the phantom points, the linear advance
//! that the `head` flags and `LTSH` choose, composites, and broken fonts.

use std::sync::Arc;

use super::{Hinter, IDENTITY, plain_device_width};
use crate::{Error, Font};

/// `head` flags with bit 4 set: instructions may alter advance widths.
const ALTERING: u16 = 0x001B;

/// `head` flags with bit 4 clear.
const LINEAR: u16 = 0x000B;

/// A glyph of a test font: its advance, its left side bearing and its `glyf` bytes.
struct Glyph {
    advance: u16,
    bearing: i16,
    data: Vec<u8>,
}

/// The tables of a test font.
struct Tables {
    units_per_em: u16,
    flags: u16,
    glyphs: Vec<Glyph>,
    fpgm: Vec<u8>,
    prep: Vec<u8>,
    ltsh: Option<Vec<u8>>,
}

/// A component of a composite glyph: the glyph, its flags, its arguments and its transform
/// values in 2.14.
struct Part {
    glyph: u16,
    flags: u16,
    args: (i16, i16),
    transform: Vec<i16>,
}

/// The bytes of a simple glyph with these contour ends, points and program. The points are
/// coded with short, repeated and same-as-before flags where they allow it.
fn simple(ends: &[u16], points: &[(i16, i16)], program: &[u8]) -> Vec<u8> {
    let contours = i16::try_from(ends.len()).unwrap();
    let x_min = points.iter().map(|p| p.0).min().unwrap_or(0);
    let mut data = Vec::new();
    for value in [contours, x_min, 0, 0, 0] {
        data.extend(value.to_be_bytes());
    }
    for end in ends {
        data.extend(end.to_be_bytes());
    }
    data.extend(u16::try_from(program.len()).unwrap().to_be_bytes());
    data.extend(program);
    let (mut flags, mut xs, mut ys) = (Vec::new(), Vec::new(), Vec::new());
    let mut last = (0, 0);
    for &(x, y) in points {
        let x_bits = coordinate(x - last.0, (0x02, 0x10), &mut xs);
        let y_bits = coordinate(y - last.1, (0x04, 0x20), &mut ys);
        flags.push(1 | x_bits | y_bits);
        last = (x, y);
    }
    let mut k = 0;
    while k < flags.len() {
        let run = flags[k..].iter().take_while(|&&f| f == flags[k]).count();
        if run > 1 {
            data.extend([flags[k] | 0x08, u8::try_from(run - 1).unwrap()]);
        } else {
            data.push(flags[k]);
        }
        k += run;
    }
    [data, xs, ys].concat()
}

/// The flag bits of one coordinate's change, with its bytes added to `out`.
fn coordinate(delta: i16, (short, same): (u8, u8), out: &mut Vec<u8>) -> u8 {
    if delta == 0 {
        return same;
    }
    if let Ok(small) = u8::try_from(delta.unsigned_abs()) {
        out.push(small);
        return if delta > 0 { short | same } else { short };
    }
    out.extend(delta.to_be_bytes());
    0
}

/// The bytes of a composite glyph with these components, `x_min` and program.
fn composite(parts: &[Part], x_min: i16, program: &[u8]) -> Vec<u8> {
    let mut data = Vec::new();
    for value in [-1, x_min, 0, 0, 0] {
        data.extend(value.to_be_bytes());
    }
    for (k, part) in parts.iter().enumerate() {
        let mut flags = part.flags;
        if k + 1 < parts.len() {
            flags |= 0x0020;
        } else if !program.is_empty() {
            flags |= 0x0100;
        }
        data.extend(flags.to_be_bytes());
        data.extend(part.glyph.to_be_bytes());
        if flags & 0x0001 != 0 {
            data.extend(part.args.0.to_be_bytes());
            data.extend(part.args.1.to_be_bytes());
        } else {
            data.extend([part.args.0.to_be_bytes()[1], part.args.1.to_be_bytes()[1]]);
        }
        for value in &part.transform {
            data.extend(value.to_be_bytes());
        }
    }
    if !program.is_empty() {
        data.extend(u16::try_from(program.len()).unwrap().to_be_bytes());
        data.extend(program);
    }
    data
}

/// A font file with `tables`, in their order, each at a 4-byte boundary.
fn sfnt(tables: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let mut out = vec![0, 1, 0, 0];
    out.extend(u16::try_from(tables.len()).unwrap().to_be_bytes());
    out.extend([0; 6]);
    let start = 12 + 16 * tables.len();
    let mut body = Vec::new();
    for (tag, data) in tables {
        out.extend(*tag);
        out.extend([0; 4]);
        out.extend(u32::try_from(start + body.len()).unwrap().to_be_bytes());
        out.extend(u32::try_from(data.len()).unwrap().to_be_bytes());
        body.extend(data);
        body.resize(body.len().next_multiple_of(4), 0);
    }
    [out, body].concat()
}

/// A collection of the one font file `font`: its header, then the file with each table moved
/// past the header.
fn collection(font: &[u8]) -> Vec<u8> {
    let mut out = b"ttcf".to_vec();
    out.extend([0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 16]);
    let mut file = font.to_vec();
    let tables = usize::from(u16::from_be_bytes([file[4], file[5]]));
    for record in (0..tables).map(|i| 12 + 16 * i + 8) {
        let offset = u32::from_be_bytes(file[record..record + 4].try_into().unwrap());
        file[record..record + 4].copy_from_slice(&(offset + 16).to_be_bytes());
    }
    [out, file].concat()
}

/// Writes `value` at `at` in `table`.
fn put(table: &mut [u8], at: usize, value: u16) {
    table[at..at + 2].copy_from_slice(&value.to_be_bytes());
}

/// The font file of `tables`.
fn build(tables: &Tables) -> Vec<u8> {
    let count = u16::try_from(tables.glyphs.len()).unwrap();
    let mut head = vec![0; 54];
    put(&mut head, 0, 1);
    put(&mut head, 16, tables.flags);
    put(&mut head, 18, tables.units_per_em);
    put(&mut head, 50, 1);
    let mut maxp = vec![0; 32];
    put(&mut maxp, 0, 1);
    for (at, value) in [(4, count), (14, 2), (16, 4), (18, 4), (20, 4), (24, 64)] {
        put(&mut maxp, at, value);
    }
    let mut hhea = vec![0; 36];
    put(&mut hhea, 34, count);
    let (mut hmtx, mut loca, mut glyf) = (Vec::new(), Vec::new(), Vec::new());
    for glyph in &tables.glyphs {
        hmtx.extend(glyph.advance.to_be_bytes());
        hmtx.extend(glyph.bearing.to_be_bytes());
        loca.extend(u32::try_from(glyf.len()).unwrap().to_be_bytes());
        glyf.extend(&glyph.data);
    }
    loca.extend(u32::try_from(glyf.len()).unwrap().to_be_bytes());
    let mut list: Vec<(&[u8; 4], Vec<u8>)> = vec![
        (b"head", head),
        (b"maxp", maxp),
        (b"hhea", hhea),
        (b"hmtx", hmtx),
        (b"loca", loca),
        (b"glyf", glyf),
        (
            b"cvt ",
            [64i16, -32].iter().flat_map(|v| v.to_be_bytes()).collect(),
        ),
    ];
    for (tag, data) in [(b"fpgm", &tables.fpgm), (b"prep", &tables.prep)] {
        if !data.is_empty() {
            list.push((tag, data.clone()));
        }
    }
    if let Some(ltsh) = &tables.ltsh {
        list.push((b"LTSH", ltsh.clone()));
    }
    sfnt(&list)
}

/// An `LTSH` table with these yPels.
fn ltsh(pels: &[u8]) -> Vec<u8> {
    let count = u16::try_from(pels.len()).unwrap();
    [vec![0, 0], count.to_be_bytes().to_vec(), pels.to_vec()].concat()
}

/// A glyph without an outline.
fn empty(advance: u16) -> Glyph {
    Glyph {
        advance,
        bearing: 0,
        data: Vec::new(),
    }
}

/// The program of glyph 1: calls function 0 of the font program, then moves the advance point
/// (point 5, after the box's four points and the origin point) half a pixel right.
const SHIFT_ADVANCE: [u8; 7] = [0xB0, 0, 0x2B, 0xB1, 5, 32, 0x38];

/// The glyphs of the test font: 0 empty; 1 a box with `SHIFT_ADVANCE`; 2 to 5 composites of
/// glyph 1; 6 a composite of itself; 7 broken; 8 two contours without a program; 9 and 10
/// composites with a scale.
fn glyphs() -> Vec<Glyph> {
    let box_points = [(50, 0), (450, 0), (450, 700), (50, 700)];
    let part = |flags, args, transform: &[i16]| Part {
        glyph: 1,
        flags,
        args,
        transform: transform.to_vec(),
    };
    let with = |advance, bearing, data| Glyph {
        advance,
        bearing,
        data,
    };
    vec![
        empty(500),
        with(500, 50, simple(&[3], &box_points, &SHIFT_ADVANCE)),
        with(800, 0, composite(&[part(0x0202, (100, 0), &[])], 0, &[])),
        with(800, 50, composite(&[part(0x0006, (0, 0), &[])], 50, &[])),
        with(
            800,
            50,
            composite(&[part(0x000B, (0, 0), &[0x4000])], 50, &SHIFT_ADVANCE[3..]),
        ),
        with(
            500,
            50,
            composite(&[part(0x0002, (0, 0), &[]), part(0, (1, 0), &[])], 50, &[]),
        ),
        with(
            500,
            0,
            composite(
                &[Part {
                    glyph: 6,
                    ..part(0x0002, (0, 0), &[])
                }],
                0,
                &[],
            ),
        ),
        with(500, 0, vec![0, 1, 0]),
        with(
            300,
            10,
            simple(&[1, 3], &[(10, 10), (20, 20), (30, 30), (25, 25)], &[]),
        ),
        with(
            500,
            50,
            composite(&[part(0x0042, (0, 0), &[0x2000, 0x4000])], 25, &[]),
        ),
        with(
            500,
            50,
            composite(&[part(0x0082, (0, 0), &[0x4000, 0, 0, 0x4000])], 50, &[]),
        ),
    ]
}

/// The test font: 1000 units per em, the glyphs of [`glyphs`], a font program that defines
/// function 0 and a control value program that calls it.
fn tables(flags: u16) -> Tables {
    Tables {
        units_per_em: 1000,
        flags,
        glyphs: glyphs(),
        fpgm: vec![0xB0, 0, 0x2C, 0xB0, 1, 0x21, 0x2D],
        prep: vec![0xB0, 0, 0x2B],
        ltsh: None,
    }
}

/// The advances of `glyphs` of the font file `data` at `ppem`.
fn advances(data: &[u8], ppem: u16, glyphs: &[u16]) -> Vec<Result<i32, Error>> {
    let mut hinter = Hinter::new(Arc::from(data), 0, ppem).expect("the programs run");
    glyphs.iter().map(|&g| hinter.advance(g)).collect()
}

/// The program of a glyph that changes the state for the glyphs after it: it writes 100 into
/// control value 1 and 40 into storage 0, sets the rounding to round up to the grid, and
/// redefines function 0 to move the advance point (point 5) a pixel right.
const WRITES_STATE: [u8; 17] = [
    0xB1, 1, 100, 0x44, // PUSHB[1] 1 100, WCVTP
    0xB1, 0, 40, 0x42, // PUSHB[1] 0 40, WS
    0x7C, // RUTG
    0xB0, 0, 0x2C, 0xB1, 5, 64, 0x38, 0x2D, // PUSHB[0] 0, FDEF: PUSHB[1] 5 64, SHPIX, ENDF
];

/// The program of a glyph that reads that state: it moves the advance point (point 5) by
/// control value 1 and storage 0 added and rounded, then calls function 0.
const READS_STATE: [u8; 14] = [
    0xB0, 5, // PUSHB[0] 5
    0xB0, 1, 0x45, // PUSHB[0] 1, RCVT
    0xB0, 0, 0x43, // PUSHB[0] 0, RS
    0x60, // ADD
    0x68, // ROUND[00]
    0x38, // SHPIX
    0xB0, 0, 0x2B, // PUSHB[0] 0, CALL
];

#[test]
fn starts_each_glyph_from_the_state_after_the_control_value_program() {
    let box_points = [(50, 0), (450, 0), (450, 700), (50, 700)];
    let with = |program: &[u8]| Glyph {
        advance: 500,
        bearing: 50,
        data: simple(&[3], &box_points, program),
    };
    let data: Arc<[u8]> = build(&Tables {
        glyphs: vec![empty(500), with(&WRITES_STATE), with(&READS_STATE)],
        ..tables(ALTERING)
    })
    .into();
    let hinter = || Hinter::new(Arc::clone(&data), 0, 10).expect("the programs run");
    // One hinter for every glyph, as the fonts crate keeps it, and a new hinter for each glyph.
    let order = [2, 1, 2, 1, 2];
    let mut kept = hinter();
    let by_kept: Vec<_> = order.iter().map(|&glyph| kept.advance(glyph)).collect();
    let by_new: Vec<_> = order.iter().map(|&glyph| hinter().advance(glyph)).collect();
    assert_eq!(by_kept, by_new);
    // Glyph 2 reads control value 1 (-32 units, -20/64 pixel), storage 0 (0) and function 0 of
    // the font program, which moves nothing: its advance stays 5 pixels. With glyph 1's state
    // it would move 3 pixels for the rounded 140/64 and 1 more for the new function 0.
    assert_eq!(by_new, vec![Ok(5); 5]);
}

#[test]
fn reads_the_hinted_advance_from_the_phantom_points() {
    let data = build(&tables(ALTERING));
    // 500 units at 10 pixels per em are 5 pixels; glyph 1's program adds half a pixel.
    assert_eq!(advances(&data, 10, &[0, 1, 8]), vec![Ok(5), Ok(6), Ok(3)]);
    let font = Font::parse(&data).expect("the font parses");
    assert_eq!((font.units_per_em(), font.glyph_count()), (1000, 11));
}

#[test]
fn takes_the_linear_advance_when_the_font_says_so() {
    // Bit 4 clear: instructions do not alter advance widths.
    assert_eq!(advances(&build(&tables(LINEAR)), 10, &[1]), vec![Ok(5)]);
    // LTSH: glyph 1 scales linearly from 20 pixels per em on.
    let mut with_ltsh = tables(ALTERING);
    with_ltsh.ltsh = Some(ltsh(&[1, 20, 1, 1, 1, 1, 1, 1, 1, 1, 1]));
    let data = build(&with_ltsh);
    assert_eq!(advances(&data, 10, &[1]), vec![Ok(6)]);
    assert_eq!(advances(&data, 20, &[1]), vec![Ok(10)]);
    // An LTSH table for another glyph count counts as missing.
    with_ltsh.ltsh = Some(ltsh(&[1, 1]));
    assert_eq!(advances(&build(&with_ltsh), 20, &[1]), vec![Ok(11)]);
}

#[test]
fn rounds_the_scaled_advance_of_a_font_without_instructions() {
    // 1451 units of 2048 at 1000 pixels per em are 708.496 pixels: 708.5 in 1/64 pixel, so
    // 709, while the exact value rounds to 708.
    let mut bare = Tables {
        units_per_em: 2048,
        flags: LINEAR,
        glyphs: vec![empty(1451)],
        fpgm: Vec::new(),
        prep: Vec::new(),
        ltsh: None,
    };
    assert_eq!(advances(&build(&bare), 1000, &[0]), vec![Ok(709)]);
    bare.prep = vec![0xB0, 0, 0x21];
    assert_eq!(advances(&build(&bare), 1000, &[0]), vec![Ok(708)]);
}

#[test]
fn takes_composite_metrics() {
    let data = build(&tables(ALTERING));
    // 2: USE_MY_METRICS takes glyph 1's hinted phantom points. 3: the composite's own advance
    // of 800. 4: its own program adds half a pixel to 8. 5: two components, one placed on a
    // point of the other. 9 and 10: scaled components, the composite's own advance.
    let expected = vec![Ok(6), Ok(8), Ok(9), Ok(5), Ok(5), Ok(5)];
    assert_eq!(advances(&data, 10, &[2, 3, 4, 5, 9, 10]), expected);
}

#[test]
fn places_and_scales_components() {
    let data = build(&tables(ALTERING));
    let font = Font::parse(&data).expect("the font parses");
    let mut hinter = Hinter::new(Arc::from(data.as_slice()), 0, 10).expect("the programs run");
    // Glyph 9 halves glyph 1 in x: the box from 25 to 225 units, 16 and 144 in 1/64 pixel.
    let zone = hinter.hint(&font, 9, 0, IDENTITY).expect("glyph 9 hints");
    assert_eq!(
        zone.original[..4],
        [(16, 0), (144, 0), (144, 448), (16, 448)]
    );
    // Glyph 5 puts its second box's point 0 on the first box's point 1.
    let zone = hinter.hint(&font, 5, 0, IDENTITY).expect("glyph 5 hints");
    assert_eq!(zone.current[4], zone.current[1]);
    assert_eq!(zone.ends, vec![3, 7]);
    // Glyph 8: two contours, short and repeated coordinates.
    let zone = hinter.hint(&font, 8, 0, IDENTITY).expect("glyph 8 hints");
    assert_eq!(zone.original[..4], [(6, 6), (13, 13), (19, 19), (16, 16)]);
    assert_eq!(zone.ends, vec![1, 3]);
}

#[test]
fn skips_glyph_programs_that_the_control_value_program_turns_off() {
    let mut off = tables(ALTERING);
    off.prep = vec![0xB1, 1, 1, 0x8E];
    assert_eq!(advances(&build(&off), 10, &[1]), vec![Ok(5)]);
}

#[test]
fn reads_a_face_of_a_collection() {
    let data = build(&tables(ALTERING));
    let joined = collection(&data);
    let mut hinter = Hinter::new(Arc::from(joined.as_slice()), 0, 10).expect("the programs run");
    let own: Vec<_> = [1, 2].iter().map(|&g| hinter.advance(g)).collect();
    assert_eq!(own, advances(&data, 10, &[1, 2]));
    let missing = Err(Error::Table("ttcf"));
    assert_eq!(Font::parse_index(&joined, 1).map(|_| ()), missing);
    assert_eq!(Font::parse_index(&data, 1).map(|_| ()), missing);
}

#[test]
fn reports_broken_fonts_and_glyphs() {
    let data = build(&tables(ALTERING));
    let results = advances(&data, 10, &[6, 7, 99]);
    assert_eq!(
        results,
        vec![
            Err(Error::Limit),
            Err(Error::Glyph(7)),
            Err(Error::Glyph(99))
        ]
    );
    assert_eq!(
        Font::parse(&sfnt(&[])).map(|_| ()),
        Err(Error::Table("head"))
    );
    let mut no_em = tables(ALTERING);
    no_em.units_per_em = 0;
    assert_eq!(
        Font::parse(&build(&no_em)).map(|_| ()),
        Err(Error::Table("head"))
    );
    let mut failing = tables(ALTERING);
    failing.fpgm = vec![0x21];
    let data = build(&failing);
    let data = Arc::from(data.as_slice());
    assert_eq!(Hinter::new(data, 0, 10).map(|_| ()), Err(Error::Stack));
}

#[test]
fn describes_errors() {
    let errors = [
        Error::Table("head"),
        Error::Glyph(7),
        Error::Stack,
        Error::Range,
        Error::Opcode(0x92),
        Error::Flow,
        Error::Arithmetic,
        Error::Limit,
    ];
    let texts: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(texts[0], "the font's head table is missing or too short");
    assert_eq!(texts[4], "a program used opcode 0x92 where it is not valid");
    assert!(texts.iter().all(|t| !t.is_empty()));
}

#[test]
fn gives_the_device_width_from_the_advance_point_on_the_fine_grid() {
    // 1139 units of 2048 at 44 pixels per em are 24.47 pixels: the advance point starts on
    // the 1/16 grid at 24.5, which rounds up. 1138 units start at 24.4375 and round down.
    let bare = |advance| Tables {
        units_per_em: 2048,
        flags: LINEAR,
        glyphs: vec![empty(advance)],
        fpgm: Vec::new(),
        prep: Vec::new(),
        ltsh: None,
    };
    let width = |advance| {
        let data = build(&bare(advance));
        let mut hinter = Hinter::device(Arc::from(data.as_slice()), 0, 44).expect("runs");
        (hinter.advance_64(0), hinter.device_width(0))
    };
    assert_eq!(width(1139), (Ok(1568), Ok(25)));
    assert_eq!(width(1138), (Ok(1564), Ok(24)));
    // The bi-level mode keeps the scaled advance point.
    let data = build(&bare(1139));
    let mut hinter = Hinter::new(Arc::from(data.as_slice()), 0, 44).expect("runs");
    assert_eq!(hinter.advance_64(0), Ok(1566));
    // Simple and composite glyphs with programs give a width too.
    let data = build(&tables(ALTERING));
    let mut hinter = Hinter::device(Arc::from(data.as_slice()), 0, 10).expect("runs");
    let widths: Vec<bool> = (0..11)
        .map(|glyph| hinter.device_width(glyph).is_ok())
        .collect();
    assert_eq!(widths.iter().filter(|&&ok| ok).count(), 9, "{widths:?}"); // glyphs 6 and 7 are broken on purpose
    assert!(hinter.device_width(99).is_err());
}

#[test]
fn gives_the_plain_device_width_of_a_glyph_that_no_program_moves() {
    // Each advance at each size: the width that the device-width mode gives a glyph without a
    // program, of a face without programs.
    for advance in (0..=4096).step_by(97) {
        let data: Arc<[u8]> = Arc::from(
            build(&Tables {
                units_per_em: 2048,
                flags: LINEAR,
                glyphs: vec![empty(advance)],
                fpgm: Vec::new(),
                prep: Vec::new(),
                ltsh: None,
            })
            .as_slice(),
        );
        for ppem in 1..=160 {
            let mut hinter = Hinter::device(data.clone(), 0, ppem).expect("runs");
            assert_eq!(
                hinter.device_width(0),
                Ok(plain_device_width(advance, 2048, ppem)),
                "{advance} units at {ppem} pixels per em"
            );
        }
    }
    // 944 of 2048 units at 1 pixel per em are 0.4609 pixels, 59/128 of a pixel: 29.5/64,
    // which scales to 30/64 and goes on the fine grid at 32/64, a half that rounds up. 943
    // units scale to 29/64 and go on the grid at 28/64.
    assert_eq!(plain_device_width(944, 2048, 1), 1);
    assert_eq!(plain_device_width(943, 2048, 1), 0);
    assert_eq!(plain_device_width(u16::MAX, 1, u16::MAX), 33_554_432);
}

/// A composite glyph of `count` copies of glyph `of`, each at the origin.
fn copies(of: u16, count: usize) -> Glyph {
    let parts: Vec<Part> = (0..count)
        .map(|_| Part {
            glyph: of,
            flags: 0x0002,
            args: (0, 0),
            transform: Vec::new(),
        })
        .collect();
    Glyph {
        advance: 500,
        bearing: 0,
        data: composite(&parts, 0, &[]),
    }
}

#[test]
fn refuses_a_glyph_that_reaches_more_components_or_points_than_maxp_can_count() {
    let mut font = tables(0);
    let box_glyph = font.glyphs.swap_remove(1);
    // 11 to 14: four levels of 16 copies of the empty glyph 0, 69,904 components. 15 to 17:
    // three levels of 16 copies of the box of four points, 16,384 points; 18 holds four of
    // them, 65,536 points.
    font.glyphs = vec![empty(500), box_glyph];
    font.glyphs.extend((2..11).map(|_| empty(500)));
    font.glyphs.extend([
        copies(12, 16),
        copies(13, 16),
        copies(14, 16),
        copies(0, 16),
    ]);
    font.glyphs
        .extend([copies(16, 16), copies(17, 16), copies(1, 16), copies(15, 4)]);
    let data = build(&font);
    let mut hinter = Hinter::new(Arc::from(data.as_slice()), 0, 12).unwrap();
    let advances: Vec<_> = [12, 11, 15, 18]
        .iter()
        .map(|&g| hinter.advance_64(g))
        .collect();
    assert!(advances[0].is_ok(), "4,368 components");
    assert_eq!(advances[1], Err(Error::Limit));
    assert!(advances[2].is_ok(), "16,384 points");
    assert_eq!(advances[3], Err(Error::Limit));
}
