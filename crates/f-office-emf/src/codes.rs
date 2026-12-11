//! The numbers that MS-EMF and MS-WMF give to record types, modes, stock objects, styles and
//! flags, under their names in the specifications. Only the numbers that the players read are
//! here.

// MS-EMF 2.1.1 `RecordType`: the type of an EMF record.

pub(crate) const EMR_HEADER: u32 = 1;
pub(crate) const EMR_POLYBEZIER: u32 = 2;
pub(crate) const EMR_POLYGON: u32 = 3;
pub(crate) const EMR_POLYLINE: u32 = 4;
pub(crate) const EMR_POLYBEZIERTO: u32 = 5;
pub(crate) const EMR_POLYLINETO: u32 = 6;
pub(crate) const EMR_POLYPOLYLINE: u32 = 7;
pub(crate) const EMR_POLYPOLYGON: u32 = 8;
pub(crate) const EMR_SETWINDOWEXTEX: u32 = 9;
pub(crate) const EMR_SETWINDOWORGEX: u32 = 10;
pub(crate) const EMR_SETVIEWPORTEXTEX: u32 = 11;
pub(crate) const EMR_SETVIEWPORTORGEX: u32 = 12;
pub(crate) const EMR_EOF: u32 = 14;
pub(crate) const EMR_SETPIXELV: u32 = 15;
pub(crate) const EMR_SETMAPMODE: u32 = 17;
pub(crate) const EMR_SETBKMODE: u32 = 18;
pub(crate) const EMR_SETPOLYFILLMODE: u32 = 19;
pub(crate) const EMR_SETROP2: u32 = 20;
pub(crate) const EMR_SETTEXTALIGN: u32 = 22;
pub(crate) const EMR_SETTEXTCOLOR: u32 = 24;
pub(crate) const EMR_SETBKCOLOR: u32 = 25;
pub(crate) const EMR_OFFSETCLIPRGN: u32 = 26;
pub(crate) const EMR_MOVETOEX: u32 = 27;
pub(crate) const EMR_SETMETARGN: u32 = 28;
pub(crate) const EMR_EXCLUDECLIPRECT: u32 = 29;
pub(crate) const EMR_INTERSECTCLIPRECT: u32 = 30;
pub(crate) const EMR_SCALEVIEWPORTEXTEX: u32 = 31;
pub(crate) const EMR_SCALEWINDOWEXTEX: u32 = 32;
pub(crate) const EMR_SAVEDC: u32 = 33;
pub(crate) const EMR_RESTOREDC: u32 = 34;
pub(crate) const EMR_SETWORLDTRANSFORM: u32 = 35;
pub(crate) const EMR_MODIFYWORLDTRANSFORM: u32 = 36;
pub(crate) const EMR_SELECTOBJECT: u32 = 37;
pub(crate) const EMR_CREATEPEN: u32 = 38;
pub(crate) const EMR_CREATEBRUSHINDIRECT: u32 = 39;
pub(crate) const EMR_DELETEOBJECT: u32 = 40;
pub(crate) const EMR_ANGLEARC: u32 = 41;
pub(crate) const EMR_ELLIPSE: u32 = 42;
pub(crate) const EMR_RECTANGLE: u32 = 43;
pub(crate) const EMR_ROUNDRECT: u32 = 44;
pub(crate) const EMR_ARC: u32 = 45;
pub(crate) const EMR_CHORD: u32 = 46;
pub(crate) const EMR_PIE: u32 = 47;
pub(crate) const EMR_CREATEPALETTE: u32 = 49;
pub(crate) const EMR_REALIZEPALETTE: u32 = 52;
pub(crate) const EMR_EXTFLOODFILL: u32 = 53;
pub(crate) const EMR_LINETO: u32 = 54;
pub(crate) const EMR_ARCTO: u32 = 55;
pub(crate) const EMR_POLYDRAW: u32 = 56;
pub(crate) const EMR_SETARCDIRECTION: u32 = 57;
pub(crate) const EMR_BEGINPATH: u32 = 59;
pub(crate) const EMR_ENDPATH: u32 = 60;
pub(crate) const EMR_CLOSEFIGURE: u32 = 61;
pub(crate) const EMR_FILLPATH: u32 = 62;
pub(crate) const EMR_STROKEANDFILLPATH: u32 = 63;
pub(crate) const EMR_STROKEPATH: u32 = 64;
pub(crate) const EMR_FLATTENPATH: u32 = 65;
pub(crate) const EMR_WIDENPATH: u32 = 66;
pub(crate) const EMR_SELECTCLIPPATH: u32 = 67;
pub(crate) const EMR_ABORTPATH: u32 = 68;
pub(crate) const EMR_COMMENT: u32 = 70;
pub(crate) const EMR_FILLRGN: u32 = 71;
pub(crate) const EMR_FRAMERGN: u32 = 72;
pub(crate) const EMR_INVERTRGN: u32 = 73;
pub(crate) const EMR_PAINTRGN: u32 = 74;
pub(crate) const EMR_EXTSELECTCLIPRGN: u32 = 75;
pub(crate) const EMR_BITBLT: u32 = 76;
pub(crate) const EMR_STRETCHBLT: u32 = 77;
pub(crate) const EMR_MASKBLT: u32 = 78;
pub(crate) const EMR_PLGBLT: u32 = 79;
pub(crate) const EMR_SETDIBITSTODEVICE: u32 = 80;
pub(crate) const EMR_STRETCHDIBITS: u32 = 81;
pub(crate) const EMR_EXTCREATEFONTINDIRECTW: u32 = 82;
pub(crate) const EMR_EXTTEXTOUTA: u32 = 83;
pub(crate) const EMR_EXTTEXTOUTW: u32 = 84;
pub(crate) const EMR_POLYBEZIER16: u32 = 85;
pub(crate) const EMR_POLYGON16: u32 = 86;
pub(crate) const EMR_POLYLINE16: u32 = 87;
pub(crate) const EMR_POLYBEZIERTO16: u32 = 88;
pub(crate) const EMR_POLYLINETO16: u32 = 89;
pub(crate) const EMR_POLYPOLYLINE16: u32 = 90;
pub(crate) const EMR_POLYPOLYGON16: u32 = 91;
pub(crate) const EMR_POLYDRAW16: u32 = 92;
pub(crate) const EMR_CREATEMONOBRUSH: u32 = 93;
pub(crate) const EMR_CREATEDIBPATTERNBRUSHPT: u32 = 94;
pub(crate) const EMR_EXTCREATEPEN: u32 = 95;
pub(crate) const EMR_POLYTEXTOUTA: u32 = 96;
pub(crate) const EMR_POLYTEXTOUTW: u32 = 97;
pub(crate) const EMR_GLSRECORD: u32 = 102;
pub(crate) const EMR_GLSBOUNDEDRECORD: u32 = 103;
pub(crate) const EMR_DRAWESCAPE: u32 = 105;
pub(crate) const EMR_EXTESCAPE: u32 = 106;
pub(crate) const EMR_SMALLTEXTOUT: u32 = 108;
pub(crate) const EMR_NAMEDESCAPE: u32 = 110;
pub(crate) const EMR_ALPHABLEND: u32 = 114;
pub(crate) const EMR_SETLAYOUT: u32 = 115;
pub(crate) const EMR_TRANSPARENTBLT: u32 = 116;
pub(crate) const EMR_GRADIENTFILL: u32 = 118;
pub(crate) const EMR_SETTEXTJUSTIFICATION: u32 = 120;

/// The signature " EMF" of the header record (MS-EMF `Header`).
pub(crate) const ENHMETA_SIGNATURE: u32 = 0x464D_4520;

// MS-EMF `ModifyWorldTransformMode`: how `EMR_MODIFYWORLDTRANSFORM` changes the world transform.

pub(crate) const MWT_IDENTITY: u32 = 1;
pub(crate) const MWT_LEFTMULTIPLY: u32 = 2;
pub(crate) const MWT_RIGHTMULTIPLY: u32 = 3;
pub(crate) const MWT_SET: u32 = 4;

// MS-EMF 2.1.2 `ArcDirection`: the direction of elliptical arcs.

pub(crate) const AD_COUNTERCLOCKWISE: u32 = 1;
pub(crate) const AD_CLOCKWISE: u32 = 2;

// MS-EMF 2.1.26 `Point`: the point types of `EMR_POLYDRAW` and `EMR_POLYDRAW16`.

pub(crate) const PT_CLOSEFIGURE: u8 = 0x01;
pub(crate) const PT_LINETO: u8 = 0x02;
pub(crate) const PT_BEZIERTO: u8 = 0x04;
pub(crate) const PT_MOVETO: u8 = 0x06;

// MS-EMF `StockObject`: an object that `EMR_SELECTOBJECT` selects without creating it, marked
// by the high bit.

/// The high bit of an object index, which marks a stock object.
pub(crate) const STOCK_OBJECT: u32 = 0x8000_0000;
pub(crate) const WHITE_BRUSH: u32 = 0x8000_0000;
pub(crate) const LTGRAY_BRUSH: u32 = 0x8000_0001;
pub(crate) const GRAY_BRUSH: u32 = 0x8000_0002;
pub(crate) const DKGRAY_BRUSH: u32 = 0x8000_0003;
pub(crate) const BLACK_BRUSH: u32 = 0x8000_0004;
pub(crate) const NULL_BRUSH: u32 = 0x8000_0005;
pub(crate) const WHITE_PEN: u32 = 0x8000_0006;
pub(crate) const BLACK_PEN: u32 = 0x8000_0007;
pub(crate) const NULL_PEN: u32 = 0x8000_0008;
pub(crate) const OEM_FIXED_FONT: u32 = 0x8000_000A;
pub(crate) const ANSI_FIXED_FONT: u32 = 0x8000_000B;
pub(crate) const ANSI_VAR_FONT: u32 = 0x8000_000C;
pub(crate) const SYSTEM_FONT: u32 = 0x8000_000D;
pub(crate) const DEVICE_DEFAULT_FONT: u32 = 0x8000_000E;
pub(crate) const DEFAULT_PALETTE: u32 = 0x8000_000F;
pub(crate) const SYSTEM_FIXED_FONT: u32 = 0x8000_0010;
pub(crate) const DEFAULT_GUI_FONT: u32 = 0x8000_0011;
pub(crate) const DC_BRUSH: u32 = 0x8000_0012;
pub(crate) const DC_PEN: u32 = 0x8000_0013;

// MS-EMF `ExtTextOutOptions`: the options of a text record.

/// Fills the record's rectangle with the background color.
pub(crate) const ETO_OPAQUE: u32 = 0x2;
/// Clips the text to the record's rectangle.
pub(crate) const ETO_CLIPPED: u32 = 0x4;
/// The string holds glyph indices instead of characters.
pub(crate) const ETO_GLYPH_INDEX: u32 = 0x10;
/// The advances come in pairs, across and down.
pub(crate) const ETO_PDY: u32 = 0x2000;

/// The graphics mode of an EMF text record in which the world transform reaches the text.
pub(crate) const GM_ADVANCED: u32 = 2;

// MS-EMF `RegionMode`: how a new clip combines with the clip of the device context.

/// The clip is what both hold.
pub(crate) const RGN_AND: u32 = 1;
/// The new clip replaces the old one.
pub(crate) const RGN_COPY: u32 = 5;

// MS-EMF `PenStyle` and MS-WMF `PenStyle`: the line style in the low four bits, and the type.

pub(crate) const PS_SOLID: u32 = 0;
pub(crate) const PS_DASH: u32 = 1;
pub(crate) const PS_DOT: u32 = 2;
pub(crate) const PS_DASHDOT: u32 = 3;
pub(crate) const PS_DASHDOTDOT: u32 = 4;
pub(crate) const PS_NULL: u32 = 5;
pub(crate) const PS_INSIDEFRAME: u32 = 6;
pub(crate) const PS_USERSTYLE: u32 = 7;
/// The bits of a pen style that hold its line style, `PS_SOLID` to `PS_ALTERNATE`.
pub(crate) const PS_STYLE_MASK: u32 = 0xF;
/// The bits of an extended pen style that hold its endcap style.
pub(crate) const PS_ENDCAP_MASK: u32 = 0x0F00;
pub(crate) const PS_ENDCAP_SQUARE: u32 = 0x0100;
pub(crate) const PS_ENDCAP_FLAT: u32 = 0x0200;
/// The bits of an extended pen style that hold its join style.
pub(crate) const PS_JOIN_MASK: u32 = 0xF000;
pub(crate) const PS_JOIN_BEVEL: u32 = 0x1000;
pub(crate) const PS_JOIN_MITER: u32 = 0x2000;
/// A pen whose width is in logical units, not one device pixel.
pub(crate) const PS_GEOMETRIC: u32 = 0x0001_0000;

// MS-WMF `BrushStyle`.

pub(crate) const BS_SOLID: u32 = 0;
pub(crate) const BS_NULL: u32 = 1;

// MS-WMF `MapMode`: how logical units map to device pixels.

pub(crate) const MM_TEXT: u32 = 1;
pub(crate) const MM_LOMETRIC: u32 = 2;
pub(crate) const MM_HIMETRIC: u32 = 3;
pub(crate) const MM_LOENGLISH: u32 = 4;
pub(crate) const MM_HIENGLISH: u32 = 5;
pub(crate) const MM_TWIPS: u32 = 6;
pub(crate) const MM_ISOTROPIC: u32 = 7;
pub(crate) const MM_ANISOTROPIC: u32 = 8;

// MS-WMF `PolyFillMode`: the mode that fills where the edges wind around a point.

pub(crate) const ALTERNATE: u32 = 1;
pub(crate) const WINDING: u32 = 2;

// MS-WMF `TextAlignmentMode`: the flags of `SetTextAlign`. Left and top are 0.

pub(crate) const TA_UPDATECP: u32 = 1;
pub(crate) const TA_RIGHT: u32 = 2;
pub(crate) const TA_CENTER: u32 = 6;
pub(crate) const TA_BOTTOM: u32 = 8;
pub(crate) const TA_BASELINE: u32 = 24;
/// Text read from right to left, which the player does not draw.
pub(crate) const TA_RTLREADING: u32 = 0x100;

// The values of the modes that the players draw with, from MS-WMF `MixMode`,
// `BinaryRasterOperation` and `LayoutMode`.

/// The background mode that fills nothing behind text.
pub(crate) const TRANSPARENT: u32 = 1;
/// The background mode that fills behind text with the background color.
pub(crate) const OPAQUE: u32 = 2;

// MS-EMF 2.1.14 `GradientFill`: the gradient mode of `EMR_GRADIENTFILL`.

pub(crate) const GRADIENT_FILL_RECT_H: u32 = 0;
pub(crate) const GRADIENT_FILL_RECT_V: u32 = 1;
pub(crate) const GRADIENT_FILL_TRIANGLE: u32 = 2;
/// The mix mode that draws the pen's color.
pub(crate) const R2_COPYPEN: u32 = 13;
/// The mix mode that draws nothing.
pub(crate) const R2_NOP: u32 = 11;
/// The layout flag that mirrors the drawing from right to left.
pub(crate) const LAYOUT_RTL: u32 = 1;

// MS-WMF `TernaryRasterOperation`: the raster operations that copy a bitmap or a brush, or
// fill white or black.

pub(crate) const SRCCOPY: u32 = 0x00CC_0020;
pub(crate) const PATCOPY: u32 = 0x00F0_0021;
pub(crate) const WHITENESS: u32 = 0x00FF_0062;
pub(crate) const BLACKNESS: u32 = 0x0000_0042;
/// `D` (MS-WMF 2.1.1.31): leaves the destination unchanged.
pub(crate) const ROP_NOP: u32 = 0x00AA_0029;

// The raster operations that combine the destination bit by bit with the source, with the brush
// or with nothing: AND, OR and XOR with the source, NOT, XOR and AND with the brush.

pub(crate) const SRCAND: u32 = 0x0088_00C6;
pub(crate) const SRCPAINT: u32 = 0x00EE_0086;
pub(crate) const SRCINVERT: u32 = 0x0066_0046;
pub(crate) const DSTINVERT: u32 = 0x0055_0009;
pub(crate) const PATINVERT: u32 = 0x005A_0049;
pub(crate) const DPA: u32 = 0x00A0_00C9;

// MS-EMF 2.2.3 `BLENDFUNCTION`: the operation of `EMR_ALPHABLEND`.

/// The source drawn over the destination, the only blend operation.
pub(crate) const AC_SRC_OVER: u8 = 0;

// MS-WMF `ColorUsage` and MS-EMF `DIBColors`: what the color table of a bitmap holds.

/// A color table of RGB colors; the other usages hold indices into the logical palette.
pub(crate) const DIB_RGB_COLORS: u32 = 0;

// MS-WMF `Compression`: the compression of a bitmap.

/// Bits without compression.
pub(crate) const BI_RGB: u32 = 0;
/// Bits that three color masks after a `BitmapInfoHeader` read.
pub(crate) const BI_BITFIELDS: u32 = 3;

// MS-WMF 2.1.1.5 `CharacterSet`: the character set of a font (`lfCharSet`). `ANSI_CHARSET`,
// `DEFAULT_CHARSET` and `MAC_CHARSET` read as ANSI, as a value that the enumeration does not
// name does, and only such a value warns.

pub(crate) const ANSI_CHARSET: u8 = 0;
pub(crate) const DEFAULT_CHARSET: u8 = 1;
pub(crate) const MAC_CHARSET: u8 = 77;

/// The character set of a symbol font, whose bytes map to U+F000 and up.
pub(crate) const SYMBOL_CHARSET: u8 = 2;
pub(crate) const SHIFTJIS_CHARSET: u8 = 0x80;
pub(crate) const HANGUL_CHARSET: u8 = 0x81;
pub(crate) const JOHAB_CHARSET: u8 = 0x82;
pub(crate) const GB2312_CHARSET: u8 = 0x86;
pub(crate) const CHINESEBIG5_CHARSET: u8 = 0x88;
pub(crate) const GREEK_CHARSET: u8 = 0xA1;
pub(crate) const TURKISH_CHARSET: u8 = 0xA2;
pub(crate) const VIETNAMESE_CHARSET: u8 = 0xA3;
pub(crate) const HEBREW_CHARSET: u8 = 0xB1;
pub(crate) const ARABIC_CHARSET: u8 = 0xB2;
pub(crate) const BALTIC_CHARSET: u8 = 0xBA;
pub(crate) const RUSSIAN_CHARSET: u8 = 0xCC;
pub(crate) const THAI_CHARSET: u8 = 0xDE;
pub(crate) const EASTEUROPE_CHARSET: u8 = 0xEE;
pub(crate) const OEM_CHARSET: u8 = 0xFF;

// MS-WMF 2.1.1.1 `RecordType`: the function number of a WMF record.

pub(crate) const META_EOF: u32 = 0x0000;
pub(crate) const META_SAVEDC: u32 = 0x001E;
pub(crate) const META_CREATEPALETTE: u32 = 0x00F7;
pub(crate) const META_SETBKMODE: u32 = 0x0102;
pub(crate) const META_SETMAPMODE: u32 = 0x0103;
pub(crate) const META_SETROP2: u32 = 0x0104;
pub(crate) const META_SETPOLYFILLMODE: u32 = 0x0106;
pub(crate) const META_SETTEXTCHAREXTRA: u32 = 0x0108;
pub(crate) const META_RESTOREDC: u32 = 0x0127;
pub(crate) const META_INVERTREGION: u32 = 0x012A;
pub(crate) const META_SETBKCOLOR: u32 = 0x0201;
pub(crate) const META_PAINTREGION: u32 = 0x012B;
pub(crate) const META_SELECTCLIPREGION: u32 = 0x012C;
pub(crate) const META_SELECTOBJECT: u32 = 0x012D;
pub(crate) const META_SETTEXTALIGN: u32 = 0x012E;
pub(crate) const META_DIBCREATEPATTERNBRUSH: u32 = 0x0142;
pub(crate) const META_SETLAYOUT: u32 = 0x0149;
pub(crate) const META_DELETEOBJECT: u32 = 0x01F0;
pub(crate) const META_CREATEPATTERNBRUSH: u32 = 0x01F9;
pub(crate) const META_SETTEXTCOLOR: u32 = 0x0209;
pub(crate) const META_SETTEXTJUSTIFICATION: u32 = 0x020A;
pub(crate) const META_SETWINDOWORG: u32 = 0x020B;
pub(crate) const META_SETWINDOWEXT: u32 = 0x020C;
pub(crate) const META_SETVIEWPORTORG: u32 = 0x020D;
pub(crate) const META_SETVIEWPORTEXT: u32 = 0x020E;
pub(crate) const META_OFFSETWINDOWORG: u32 = 0x020F;
pub(crate) const META_OFFSETVIEWPORTORG: u32 = 0x0211;
pub(crate) const META_LINETO: u32 = 0x0213;
pub(crate) const META_MOVETO: u32 = 0x0214;
pub(crate) const META_OFFSETCLIPRGN: u32 = 0x0220;
pub(crate) const META_FILLREGION: u32 = 0x0228;
pub(crate) const META_CREATEPENINDIRECT: u32 = 0x02FA;
pub(crate) const META_CREATEFONTINDIRECT: u32 = 0x02FB;
pub(crate) const META_CREATEBRUSHINDIRECT: u32 = 0x02FC;
pub(crate) const META_POLYGON: u32 = 0x0324;
pub(crate) const META_POLYLINE: u32 = 0x0325;
pub(crate) const META_SCALEWINDOWEXT: u32 = 0x0410;
pub(crate) const META_SCALEVIEWPORTEXT: u32 = 0x0412;
pub(crate) const META_EXCLUDECLIPRECT: u32 = 0x0415;
pub(crate) const META_INTERSECTCLIPRECT: u32 = 0x0416;
pub(crate) const META_ELLIPSE: u32 = 0x0418;
pub(crate) const META_FLOODFILL: u32 = 0x0419;
pub(crate) const META_RECTANGLE: u32 = 0x041B;
pub(crate) const META_SETPIXEL: u32 = 0x041F;
pub(crate) const META_FRAMEREGION: u32 = 0x0429;
pub(crate) const META_TEXTOUT: u32 = 0x0521;
pub(crate) const META_POLYPOLYGON: u32 = 0x0538;
pub(crate) const META_EXTFLOODFILL: u32 = 0x0548;
pub(crate) const META_ROUNDRECT: u32 = 0x061C;
pub(crate) const META_PATBLT: u32 = 0x061D;
pub(crate) const META_ESCAPE: u32 = 0x0626;
pub(crate) const META_CREATEREGION: u32 = 0x06FF;
pub(crate) const META_ARC: u32 = 0x0817;
pub(crate) const META_PIE: u32 = 0x081A;
pub(crate) const META_CHORD: u32 = 0x0830;
pub(crate) const META_BITBLT: u32 = 0x0922;
pub(crate) const META_DIBBITBLT: u32 = 0x0940;
pub(crate) const META_EXTTEXTOUT: u32 = 0x0A32;
pub(crate) const META_DIBSTRETCHBLT: u32 = 0x0B41;
pub(crate) const META_STRETCHBLT: u32 = 0x0B23;
pub(crate) const META_SETDIBTODEV: u32 = 0x0D33;
pub(crate) const META_STRETCHDIB: u32 = 0x0F43;

/// The key of the placeable header that may come before a WMF file (MS-WMF `META_PLACEABLE`).
pub(crate) const META_PLACEABLE_KEY: u32 = 0x9AC6_CDD7;

/// The escape function of a comment in `META_ESCAPE` (MS-WMF `MetafileEscapes`), which draws
/// nothing.
pub(crate) const MFCOMMENT: u16 = 0x000F;
