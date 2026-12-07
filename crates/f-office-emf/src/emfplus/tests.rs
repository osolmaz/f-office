//! Unit tests for MS-EMFPLUS metafile playback (`emfplus`).

use f_office_paint::{FillRule, Item, Rgb};
use f_office_units::Length;

use crate::{Drawing, Frame, FrameSpan, codes, emf};

const EP_VERSION: u32 = 0xDBC0_1002;
const GREEN_ARGB: u32 = 0xFF1E_AA3C;
const BLUE_ARGB: u32 = 0xFF1E_5AD2;
const HALF_BLUE_ARGB: u32 = 0x801E_5AD2;
const CLEAR_ARGB: u32 = 0x001E_5AD2;
const RED_GDI: u32 = 0x0028_28D2;

fn test_frame() -> Frame {
    Frame {
        x: Length::from_units(0),
        y: Length::from_units(0),
        width: Length::from_units(100 * 25_400),
        height: Length::from_units(80 * 25_400),
    }
}

/// Minimal EMF builder for EMF+ unit tests.
struct EmfBuf(Vec<u8>);

impl EmfBuf {
    fn new() -> Self {
        let mut buf = vec![0u8; 88];
        buf[0..4].copy_from_slice(&codes::EMR_HEADER.to_le_bytes());
        buf[4..8].copy_from_slice(&88u32.to_le_bytes());
        // rclBounds = [0, 0, 100, 80]
        for (i, v) in [0i32, 0, 100, 80].into_iter().enumerate() {
            buf[8 + i * 4..12 + i * 4].copy_from_slice(&v.to_le_bytes());
        }
        // rclFrame = [0, 0, 2650, 2120] -> 100.0 x 80.0 px @ 1000px/265mm
        for (i, v) in [0i32, 0, 2650, 2120].into_iter().enumerate() {
            buf[24 + i * 4..28 + i * 4].copy_from_slice(&v.to_le_bytes());
        }
        buf[40..44].copy_from_slice(&codes::ENHMETA_SIGNATURE.to_le_bytes());
        buf[44..48].copy_from_slice(&0x0001_0000u32.to_le_bytes());
        // szlDevice = (1000, 1000), szlMillimeters = (265, 265)
        buf[72..76].copy_from_slice(&1000i32.to_le_bytes());
        buf[76..80].copy_from_slice(&1000i32.to_le_bytes());
        buf[80..84].copy_from_slice(&265i32.to_le_bytes());
        buf[84..88].copy_from_slice(&265i32.to_le_bytes());
        Self(buf)
    }

    fn record(&mut self, kind: u32, body: &[u8]) {
        let pad = (4 - (body.len() % 4)) % 4;
        let size = u32::try_from(8 + body.len() + pad).expect("record fits");
        self.0.extend_from_slice(&kind.to_le_bytes());
        self.0.extend_from_slice(&size.to_le_bytes());
        self.0.extend_from_slice(body);
        self.0.resize(self.0.len() + pad, 0);
    }

    fn emf_plus(&mut self, ep: &[u8]) {
        let data_size = u32::try_from(4 + ep.len()).expect("ep fits");
        let mut body = Vec::with_capacity(8 + ep.len());
        body.extend_from_slice(&data_size.to_le_bytes());
        body.extend_from_slice(b"EMF+");
        body.extend_from_slice(ep);
        self.record(codes::EMR_COMMENT, &body);
    }

    fn gdi_solid_rect(&mut self, colorref: u32, handle: u32, rect: [i32; 4]) {
        // EMR_CREATEBRUSHINDIRECT
        let mut brush = Vec::with_capacity(16);
        brush.extend_from_slice(&handle.to_le_bytes());
        brush.extend_from_slice(&codes::BS_SOLID.to_le_bytes());
        brush.extend_from_slice(&colorref.to_le_bytes());
        brush.extend_from_slice(&0u32.to_le_bytes());
        self.record(codes::EMR_CREATEBRUSHINDIRECT, &brush);
        self.record(codes::EMR_SELECTOBJECT, &handle.to_le_bytes());
        self.record(codes::EMR_SELECTOBJECT, &codes::NULL_PEN.to_le_bytes());
        let mut r = Vec::with_capacity(16);
        for v in rect {
            r.extend_from_slice(&v.to_le_bytes());
        }
        self.record(codes::EMR_RECTANGLE, &r);
    }

    fn finish(mut self) -> Vec<u8> {
        self.record(codes::EMR_EOF, &[0; 12]);
        let bytes = u32::try_from(self.0.len()).expect("file fits");
        self.0[48..52].copy_from_slice(&bytes.to_le_bytes());
        self.0
    }
}

#[derive(Default)]
struct EpBuf(Vec<u8>);

impl EpBuf {
    fn rec(&mut self, kind: u16, flags: u16, data: &[u8]) {
        let pad = (4 - (data.len() % 4)) % 4;
        let data_size = u32::try_from(data.len()).expect("data fits");
        let size = 12 + data_size + u32::try_from(pad).expect("pad fits");
        self.0.extend_from_slice(&kind.to_le_bytes());
        self.0.extend_from_slice(&flags.to_le_bytes());
        self.0.extend_from_slice(&size.to_le_bytes());
        self.0.extend_from_slice(&data_size.to_le_bytes());
        self.0.extend_from_slice(data);
        self.0.resize(self.0.len() + pad, 0);
    }

    fn header(&mut self) {
        let mut d = Vec::new();
        for w in [EP_VERSION, 1, 96, 96] {
            d.extend_from_slice(&w.to_le_bytes());
        }
        self.rec(0x4001, 1, &d);
    }

    fn eof(&mut self) {
        self.rec(0x4002, 0, &[]);
    }

    fn solid_brush(&mut self, id: u8, argb: u32) {
        let mut d = Vec::new();
        for w in [EP_VERSION, 0, argb] {
            d.extend_from_slice(&w.to_le_bytes());
        }
        self.rec(0x4008, (1 << 8) | u16::from(id), &d);
    }

    fn solid_pen(&mut self, id: u8, width: f32, argb: u32) {
        let mut d = Vec::new();
        for w in [EP_VERSION, 0, 0, 0] {
            d.extend_from_slice(&w.to_le_bytes());
        }
        d.extend_from_slice(&width.to_le_bytes());
        for w in [EP_VERSION, 0, argb] {
            d.extend_from_slice(&w.to_le_bytes());
        }
        self.rec(0x4008, (2 << 8) | u16::from(id), &d);
    }

    fn fill_rect_inline(&mut self, argb: u32, r: [f32; 4]) {
        let mut d = Vec::new();
        d.extend_from_slice(&argb.to_le_bytes());
        d.extend_from_slice(&1u32.to_le_bytes());
        for v in r {
            d.extend_from_slice(&v.to_le_bytes());
        }
        self.rec(0x400A, 0x8000, &d);
    }

    fn fill_rect_brush_i16(&mut self, brush_id: u32, r: [i16; 4]) {
        let mut d = Vec::new();
        d.extend_from_slice(&brush_id.to_le_bytes());
        d.extend_from_slice(&1u32.to_le_bytes());
        for v in r {
            d.extend_from_slice(&v.to_le_bytes());
        }
        self.rec(0x400A, 0x4000, &d);
    }

    fn draw_rect(&mut self, pen_id: u8, r: [f32; 4]) {
        let mut d = Vec::new();
        d.extend_from_slice(&1u32.to_le_bytes());
        for v in r {
            d.extend_from_slice(&v.to_le_bytes());
        }
        self.rec(0x400B, u16::from(pen_id), &d);
    }
}

fn wrap_dual(ep: &EpBuf) -> Vec<u8> {
    let mut file = EmfBuf::new();
    let mut hdr = EpBuf::default();
    hdr.header();
    file.emf_plus(&hdr.0);
    file.emf_plus(&ep.0);
    file.gdi_solid_rect(RED_GDI, 1, [0, 0, 100, 80]);
    let mut eof = EpBuf::default();
    eof.eof();
    file.emf_plus(&eof.0);
    file.finish()
}

fn path_color(drawing: &Drawing) -> Option<Rgb> {
    match drawing {
        Drawing::Item(Item::Path(p)) => Some(p.color),
        _ => None,
    }
}

#[test]
fn plays_fill_and_draw_rects_and_ignores_dual_gdi_fallback() {
    let mut ep = EpBuf::default();
    ep.solid_brush(0, BLUE_ARGB);
    ep.solid_pen(1, 2.0, GREEN_ARGB);
    ep.fill_rect_inline(GREEN_ARGB, [10.0, 10.0, 40.0, 30.0]);
    ep.fill_rect_brush_i16(0, [20, 20, 30, 20]);
    ep.draw_rect(1, [10.0, 10.0, 40.0, 30.0]);
    let file = wrap_dual(&ep);

    let drawings = emf::play_with_span(&file, test_frame(), FrameSpan::InclusivePlain)
        .expect("emf+ plays")
        .value;
    let green = Some(Rgb {
        r: 30,
        g: 170,
        b: 60,
    });
    let blue = Some(Rgb {
        r: 30,
        g: 90,
        b: 210,
    });
    let colors: Vec<_> = drawings.iter().map(path_color).collect();
    assert_eq!(colors, vec![green, blue, green]);
}

#[test]
fn plays_path_with_bezier_winding_and_rle_types() {
    let mut ep = EpBuf::default();
    ep.solid_pen(1, 2.0, BLUE_ARGB);
    // Compressed i16 + Winding (0x2000) + RLE (0x1000) = 0x7000
    let mut pdata = Vec::new();
    for w in [EP_VERSION, 5u32, 0x7000u32] {
        pdata.extend_from_slice(&w.to_le_bytes());
    }
    for (x, y) in [(10i16, 10i16), (20, 0), (40, 0), (50, 10), (50, 40)] {
        pdata.extend_from_slice(&x.to_le_bytes());
        pdata.extend_from_slice(&y.to_le_bytes());
    }
    // RLE: 1x Start(0x00), 3x Bezier(0x03), 1x CloseLine(0x81)
    pdata.extend_from_slice(&[1, 0x00, 3, 0x03, 1, 0x81]);
    ep.rec(0x4008, 3 << 8, &pdata);
    ep.rec(0x4014, 0x8000, &GREEN_ARGB.to_le_bytes());
    ep.rec(0x4015, 0, &1u32.to_le_bytes());

    let file = wrap_dual(&ep);
    let drawings = emf::play(&file, test_frame()).expect("path plays").value;
    assert_eq!(drawings.len(), 2);
    assert!(matches!(
        &drawings[0],
        Drawing::Item(Item::Path(p)) if p.fill_rule == FillRule::NonZero
    ));
}

#[test]
fn clear_argb_emits_nothing_and_semi_transparent_argb_fails_closed() {
    let mut clear_ep = EpBuf::default();
    clear_ep.fill_rect_inline(CLEAR_ARGB, [0.0, 0.0, 20.0, 20.0]);
    clear_ep.fill_rect_inline(GREEN_ARGB, [10.0, 10.0, 40.0, 30.0]);
    let clear_file = wrap_dual(&clear_ep);
    let drawings = emf::play(&clear_file, test_frame())
        .expect("clear plays")
        .value;
    assert_eq!(drawings.len(), 1);

    let mut semi_ep = EpBuf::default();
    semi_ep.fill_rect_inline(HALF_BLUE_ARGB, [10.0, 10.0, 40.0, 30.0]);
    let semi_file = wrap_dual(&semi_ep);
    assert!(super::try_play(&semi_file, test_frame()).is_none());
}

#[test]
fn transforms_save_restore_and_clips_apply_in_order() {
    let mut ep = EpBuf::default();
    // SetPageTransform UnitPoint (3), scale 1.0
    ep.rec(0x4030, 3, &1.0f32.to_le_bytes());
    // SetWorldTransform translate(10, 5)
    let mut m = Vec::new();
    for v in [1.0f32, 0.0, 0.0, 1.0, 10.0, 5.0] {
        m.extend_from_slice(&v.to_le_bytes());
    }
    ep.rec(0x402A, 0, &m);
    // Save(1)
    ep.rec(0x4025, 0, &1u32.to_le_bytes());
    // SetClipRect Replace (0)
    let mut r = Vec::new();
    for v in [0.0f32, 0.0, 30.0, 20.0] {
        r.extend_from_slice(&v.to_le_bytes());
    }
    ep.rec(0x4032, 0, &r);
    // TranslateWorldTransform PostMultiply (0x2000)
    let mut t = Vec::new();
    t.extend_from_slice(&5.0f32.to_le_bytes());
    t.extend_from_slice(&5.0f32.to_le_bytes());
    ep.rec(0x402D, 0x2000, &t);
    ep.fill_rect_inline(GREEN_ARGB, [0.0, 0.0, 40.0, 40.0]);
    // Restore(1) restores unclipped state
    ep.rec(0x4026, 0, &1u32.to_le_bytes());
    ep.fill_rect_inline(BLUE_ARGB, [0.0, 0.0, 10.0, 10.0]);

    let file = wrap_dual(&ep);
    let drawings = emf::play(&file, test_frame())
        .expect("transforms play")
        .value;
    assert_eq!(drawings.len(), 2);
    assert!(matches!(&drawings[0], Drawing::Clipped(_)));
    assert!(matches!(&drawings[1], Drawing::Item(Item::Path(_))));
}

#[test]
fn continued_path_object_reassembles_across_chunks() {
    let mut obj = Vec::new();
    obj.extend_from_slice(&EP_VERSION.to_le_bytes());
    obj.extend_from_slice(&3u32.to_le_bytes()); // 3 points
    obj.extend_from_slice(&0u32.to_le_bytes()); // float points, plain types
    for (x, y) in [(10.0f32, 10.0f32), (80.0, 10.0), (45.0, 60.0)] {
        obj.extend_from_slice(&x.to_le_bytes());
        obj.extend_from_slice(&y.to_le_bytes());
    }
    obj.extend_from_slice(&[0x00, 0x01, 0x81]);
    let total = u32::try_from(obj.len()).expect("fits");

    let mut ep = EpBuf::default();
    let mut c1 = total.to_le_bytes().to_vec();
    c1.extend_from_slice(&obj[..20]);
    let mut c2 = total.to_le_bytes().to_vec();
    c2.extend_from_slice(&obj[20..]);
    // Both chunks carry continuation bit 0x8000, matching Microsoft GDI+ streams.
    ep.rec(0x4008, 0x8000 | (3 << 8), &c1);
    ep.rec(0x4008, 0x8000 | (3 << 8), &c2);
    ep.rec(0x4014, 0x8000, &GREEN_ARGB.to_le_bytes());

    let file = wrap_dual(&ep);
    let drawings = super::try_play(&file, test_frame())
        .expect("continued path plays")
        .value;
    assert_eq!(drawings.len(), 1);
    assert_eq!(
        path_color(&drawings[0]),
        Some(Rgb {
            r: 30,
            g: 170,
            b: 60
        })
    );
}

#[test]
fn fails_closed_to_gdi_for_get_dc_draw_image_and_unsupported_records() {
    let state_only = wrap_dual(&EpBuf::default());
    assert!(super::try_play(&state_only, test_frame()).is_none());
    let gdi = emf::play(&state_only, test_frame())
        .expect("gdi fallback")
        .value;
    assert_eq!(
        gdi.first().and_then(path_color),
        Some(Rgb {
            r: 210,
            g: 40,
            b: 40
        })
    );

    let mut with_text = EpBuf::default();
    with_text.fill_rect_inline(GREEN_ARGB, [10.0, 10.0, 20.0, 20.0]);
    with_text.rec(0x401C, 0, &[0; 24]);
    assert!(super::try_play(&wrap_dual(&with_text), test_frame()).is_none());

    let mut with_get_dc = EpBuf::default();
    with_get_dc.fill_rect_inline(GREEN_ARGB, [10.0, 10.0, 20.0, 20.0]);
    with_get_dc.rec(0x4004, 0, &[]);
    assert!(super::try_play(&wrap_dual(&with_get_dc), test_frame()).is_none());

    let mut with_image = EpBuf::default();
    with_image.fill_rect_inline(GREEN_ARGB, [10.0, 10.0, 20.0, 20.0]);
    with_image.rec(0x4008, 5 << 8, &[0; 28]);
    assert!(super::try_play(&wrap_dual(&with_image), test_frame()).is_none());
}

#[test]
fn empty_region_clip_suppresses_drawings_without_empty_group_clip() {
    let mut ep = EpBuf::default();
    let mut reg = Vec::new();
    reg.extend_from_slice(&EP_VERSION.to_le_bytes());
    reg.extend_from_slice(&0u32.to_le_bytes()); // node_count = 0
    reg.extend_from_slice(&0x1000_0002u32.to_le_bytes()); // RegionNodeDataTypeEmpty
    ep.rec(0x4008, 4 << 8, &reg);
    ep.rec(0x4034, 0, &[]); // SetClipRegion id=0, mode=Replace
    ep.fill_rect_inline(GREEN_ARGB, [10.0, 10.0, 50.0, 40.0]);
    ep.rec(0x4031, 0, &[]); // ResetClip
    ep.fill_rect_inline(GREEN_ARGB, [20.0, 20.0, 30.0, 20.0]);

    let file = wrap_dual(&ep);
    let drawings = super::try_play(&file, test_frame())
        .expect("empty region plays")
        .value;
    // Only the post-ResetClip rect survives, unclipped.
    assert_eq!(drawings.len(), 1);
    assert!(matches!(drawings[0], Drawing::Item(_)));
}
