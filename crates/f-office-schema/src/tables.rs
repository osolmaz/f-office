//! The table of the XML schemas of ECMA-376 that the check of the schema layer reads, in the
//! form that the module `model` describes: 141 global elements, 906 complex types and 467
//! simple types. Generated file; do not edit by hand.
//!
//! This table is made from a work of Ecma International, under its notice:
//!
//! COPYRIGHT NOTICE
//!
//! © Ecma International
//!
//! By obtaining and/or copying this work, you (the licensee) agree that you have read, understood,
//! and will comply with the following terms and conditions.
//!
//! This document may be copied, published and distributed to others, and certain derivative works
//! of it may be prepared, copied, published, and distributed, in whole or in part, provided that
//! the above copyright notice and this Copyright License and Disclaimer are included on all such
//! copies and derivative works. The only derivative works that are permissible under this Copyright
//! License and Disclaimer are:
//!
//! (i) works which incorporate all or portion of this document for the purpose of providing
//! commentary or explanation (such as an annotated version of the document),
//!
//! (ii) works which incorporate all or portion of this document for the purpose of incorporating
//! features that provide accessibility,
//!
//! (iii) translations of this document into languages other than English and into different formats
//! and
//!
//! (iv) works by making use of this specification in standard conformant products by implementing
//! (e.g. by copy and paste wholly or partly) the functionality therein.
//!
//! However, the content of this document itself may not be modified in any way, including by
//! removing the copyright notice or references to Ecma International, except as required to
//! translate it into languages other than English or into a different format.
//!
//! The official version of an Ecma International document is the English language version on the
//! Ecma International website. In the event of discrepancies between a translated version and the
//! official version, the official version shall govern.
//!
//! The limited permissions granted above are perpetual and will not be revoked by Ecma
//! International or its successors or assigns.
//!
//! This document and the information contained herein is provided on an “AS IS” basis and ECMA
//! INTERNATIONAL DISCLAIMS ALL WARRANTIES, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY
//! WARRANTY THAT THE USE OF THE INFORMATION HEREIN WILL NOT INFRINGE ANY OWNERSHIP RIGHTS OR ANY
//! IMPLIED WARRANTIES OF MERCHANTABILITY OR FITNESS FOR A PARTICULAR PURPOSE.

use crate::model::Max::{Bounded as B, Unbounded as U};
use crate::model::TypeRef::{Complex as C, Simple as S, Unchecked as X};
use crate::model::{
    Attr, Builtin, Complex, Content, Decl, Facet, Limit, Namespace, Namespaces, Ns, Process, Simple,
    SimpleForm, Term,
};

const NS_W: Option<Ns> = Some(Ns(0));
const NS_A: Option<Ns> = Some(Ns(1));
const NS_WP: Option<Ns> = Some(Ns(2));
const NS_PIC: Option<Ns> = Some(Ns(3));
const NS_C: Option<Ns> = Some(Ns(4));
const NS_CDR: Option<Ns> = Some(Ns(5));
const NS_DGM: Option<Ns> = Some(Ns(6));
const NS_LC: Option<Ns> = Some(Ns(7));
const NS_M: Option<Ns> = Some(Ns(8));
const NS_R: Option<Ns> = Some(Ns(9));
const NS_VT: Option<Ns> = Some(Ns(11));
const NS_EP: Option<Ns> = Some(Ns(12));
const NS_OP: Option<Ns> = Some(Ns(13));
const NS_DS: Option<Ns> = Some(Ns(14));
const NS_SL: Option<Ns> = Some(Ns(15));
const NS_B: Option<Ns> = Some(Ns(16));
const NS_AC: Option<Ns> = Some(Ns(17));
const NS_V: Option<Ns> = Some(Ns(18));
const NS_O: Option<Ns> = Some(Ns(19));
const NS_W10: Option<Ns> = Some(Ns(20));
const NS_X: Option<Ns> = Some(Ns(21));
const NS_PVML: Option<Ns> = Some(Ns(22));
const NS_CT: Option<Ns> = Some(Ns(23));
const NS_PR: Option<Ns> = Some(Ns(24));
const NS_CP: Option<Ns> = Some(Ns(25));
const NS_DC: Option<Ns> = Some(Ns(26));
const NS_DCTERMS: Option<Ns> = Some(Ns(27));
const NS_XML: Option<Ns> = Some(Ns(28));

/// The namespaces of the schemas, each with its usual prefix.
pub(crate) static NAMESPACES: &[Namespace] = &[
    Namespace { uri: "http://schemas.openxmlformats.org/wordprocessingml/2006/main", prefix: "w" },
    Namespace { uri: "http://schemas.openxmlformats.org/drawingml/2006/main", prefix: "a" },
    Namespace { uri: "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing", prefix: "wp" },
    Namespace { uri: "http://schemas.openxmlformats.org/drawingml/2006/picture", prefix: "pic" },
    Namespace { uri: "http://schemas.openxmlformats.org/drawingml/2006/chart", prefix: "c" },
    Namespace { uri: "http://schemas.openxmlformats.org/drawingml/2006/chartDrawing", prefix: "cdr" },
    Namespace { uri: "http://schemas.openxmlformats.org/drawingml/2006/diagram", prefix: "dgm" },
    Namespace { uri: "http://schemas.openxmlformats.org/drawingml/2006/lockedCanvas", prefix: "lc" },
    Namespace { uri: "http://schemas.openxmlformats.org/officeDocument/2006/math", prefix: "m" },
    Namespace { uri: "http://schemas.openxmlformats.org/officeDocument/2006/relationships", prefix: "r" },
    Namespace { uri: "http://schemas.openxmlformats.org/officeDocument/2006/sharedTypes", prefix: "s" },
    Namespace { uri: "http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes", prefix: "vt" },
    Namespace { uri: "http://schemas.openxmlformats.org/officeDocument/2006/extended-properties", prefix: "ep" },
    Namespace { uri: "http://schemas.openxmlformats.org/officeDocument/2006/custom-properties", prefix: "op" },
    Namespace { uri: "http://schemas.openxmlformats.org/officeDocument/2006/customXml", prefix: "ds" },
    Namespace { uri: "http://schemas.openxmlformats.org/schemaLibrary/2006/main", prefix: "sl" },
    Namespace { uri: "http://schemas.openxmlformats.org/officeDocument/2006/bibliography", prefix: "b" },
    Namespace { uri: "http://schemas.openxmlformats.org/officeDocument/2006/characteristics", prefix: "ac" },
    Namespace { uri: "urn:schemas-microsoft-com:vml", prefix: "v" },
    Namespace { uri: "urn:schemas-microsoft-com:office:office", prefix: "o" },
    Namespace { uri: "urn:schemas-microsoft-com:office:word", prefix: "w10" },
    Namespace { uri: "urn:schemas-microsoft-com:office:excel", prefix: "x" },
    Namespace { uri: "urn:schemas-microsoft-com:office:powerpoint", prefix: "pvml" },
    Namespace { uri: "http://schemas.openxmlformats.org/package/2006/content-types", prefix: "ct" },
    Namespace { uri: "http://schemas.openxmlformats.org/package/2006/relationships", prefix: "pr" },
    Namespace { uri: "http://schemas.openxmlformats.org/package/2006/metadata/core-properties", prefix: "cp" },
    Namespace { uri: "http://purl.org/dc/elements/1.1/", prefix: "dc" },
    Namespace { uri: "http://purl.org/dc/terms/", prefix: "dcterms" },
    Namespace { uri: "http://www.w3.org/XML/1998/namespace", prefix: "xml" },
];

/// The global elements, in the order of their namespaces and local names.
pub(crate) static ELEMENTS: &[Decl] = &[
    Decl { ns: NS_W, local: "comments", ty: C(264) },
    Decl { ns: NS_W, local: "document", ty: C(283) },
    Decl { ns: NS_W, local: "endnotes", ty: C(266) },
    Decl { ns: NS_W, local: "fonts", ty: C(257) },
    Decl { ns: NS_W, local: "footnotes", ty: C(265) },
    Decl { ns: NS_W, local: "ftr", ty: C(109) },
    Decl { ns: NS_W, local: "glossaryDocument", ty: C(284) },
    Decl { ns: NS_W, local: "hdr", ty: C(109) },
    Decl { ns: NS_W, local: "numbering", ty: C(245) },
    Decl { ns: NS_W, local: "recipients", ty: C(207) },
    Decl { ns: NS_W, local: "settings", ty: C(226) },
    Decl { ns: NS_W, local: "styles", ty: C(250) },
    Decl { ns: NS_W, local: "txbxContent", ty: C(261) },
    Decl { ns: NS_W, local: "webSettings", ty: C(229) },
    Decl { ns: NS_A, local: "blip", ty: C(411) },
    Decl { ns: NS_A, local: "graphic", ty: C(350) },
    Decl { ns: NS_A, local: "tbl", ty: C(475) },
    Decl { ns: NS_A, local: "tblStyleLst", ty: C(484) },
    Decl { ns: NS_A, local: "theme", ty: C(465) },
    Decl { ns: NS_A, local: "themeManager", ty: C(460) },
    Decl { ns: NS_A, local: "themeOverride", ty: C(466) },
    Decl { ns: NS_A, local: "videoFile", ty: C(286) },
    Decl { ns: NS_WP, local: "anchor", ty: C(526) },
    Decl { ns: NS_WP, local: "inline", ty: C(517) },
    Decl { ns: NS_WP, local: "wgp", ty: C(534) },
    Decl { ns: NS_WP, local: "wpc", ty: C(535) },
    Decl { ns: NS_WP, local: "wsp", ty: C(530) },
    Decl { ns: NS_PIC, local: "pic", ty: C(537) },
    Decl { ns: NS_C, local: "chart", ty: C(541) },
    Decl { ns: NS_C, local: "chartSpace", ty: C(673) },
    Decl { ns: NS_C, local: "userShapes", ty: C(687) },
    Decl { ns: NS_DGM, local: "colorsDef", ty: C(694) },
    Decl { ns: NS_DGM, local: "colorsDefHdr", ty: C(695) },
    Decl { ns: NS_DGM, local: "colorsDefHdrLst", ty: C(696) },
    Decl { ns: NS_DGM, local: "dataModel", ty: C(701) },
    Decl { ns: NS_DGM, local: "layoutDef", ty: C(722) },
    Decl { ns: NS_DGM, local: "layoutDefHdr", ty: C(723) },
    Decl { ns: NS_DGM, local: "layoutDefHdrLst", ty: C(724) },
    Decl { ns: NS_DGM, local: "relIds", ty: C(725) },
    Decl { ns: NS_DGM, local: "styleDef", ty: C(743) },
    Decl { ns: NS_DGM, local: "styleDefHdr", ty: C(744) },
    Decl { ns: NS_DGM, local: "styleDefHdrLst", ty: C(745) },
    Decl { ns: NS_LC, local: "lockedCanvas", ty: C(370) },
    Decl { ns: NS_M, local: "mathPr", ty: C(815) },
    Decl { ns: NS_M, local: "oMath", ty: C(817) },
    Decl { ns: NS_M, local: "oMathPara", ty: C(816) },
    Decl { ns: NS_VT, local: "array", ty: C(821) },
    Decl { ns: NS_VT, local: "blob", ty: S(23) },
    Decl { ns: NS_VT, local: "bool", ty: S(7) },
    Decl { ns: NS_VT, local: "bstr", ty: S(1) },
    Decl { ns: NS_VT, local: "clsid", ty: S(395) },
    Decl { ns: NS_VT, local: "cy", ty: S(417) },
    Decl { ns: NS_VT, local: "date", ty: S(24) },
    Decl { ns: NS_VT, local: "decimal", ty: S(19) },
    Decl { ns: NS_VT, local: "empty", ty: C(818) },
    Decl { ns: NS_VT, local: "error", ty: S(418) },
    Decl { ns: NS_VT, local: "filetime", ty: S(24) },
    Decl { ns: NS_VT, local: "i1", ty: S(14) },
    Decl { ns: NS_VT, local: "i2", ty: S(13) },
    Decl { ns: NS_VT, local: "i4", ty: S(12) },
    Decl { ns: NS_VT, local: "i8", ty: S(11) },
    Decl { ns: NS_VT, local: "int", ty: S(12) },
    Decl { ns: NS_VT, local: "lpstr", ty: S(1) },
    Decl { ns: NS_VT, local: "lpwstr", ty: S(1) },
    Decl { ns: NS_VT, local: "null", ty: C(819) },
    Decl { ns: NS_VT, local: "oblob", ty: S(23) },
    Decl { ns: NS_VT, local: "ostorage", ty: S(23) },
    Decl { ns: NS_VT, local: "ostream", ty: S(23) },
    Decl { ns: NS_VT, local: "r4", ty: S(21) },
    Decl { ns: NS_VT, local: "r8", ty: S(20) },
    Decl { ns: NS_VT, local: "storage", ty: S(23) },
    Decl { ns: NS_VT, local: "stream", ty: S(23) },
    Decl { ns: NS_VT, local: "ui1", ty: S(18) },
    Decl { ns: NS_VT, local: "ui2", ty: S(17) },
    Decl { ns: NS_VT, local: "ui4", ty: S(16) },
    Decl { ns: NS_VT, local: "ui8", ty: S(15) },
    Decl { ns: NS_VT, local: "uint", ty: S(16) },
    Decl { ns: NS_VT, local: "variant", ty: C(822) },
    Decl { ns: NS_VT, local: "vector", ty: C(820) },
    Decl { ns: NS_VT, local: "vstream", ty: C(823) },
    Decl { ns: NS_EP, local: "Properties", ty: C(824) },
    Decl { ns: NS_OP, local: "Properties", ty: C(828) },
    Decl { ns: NS_DS, local: "datastoreItem", ty: C(832) },
    Decl { ns: NS_SL, local: "schemaLibrary", ty: C(834) },
    Decl { ns: NS_B, local: "Sources", ty: C(841) },
    Decl { ns: NS_AC, local: "additionalCharacteristics", ty: C(842) },
    Decl { ns: NS_V, local: "arc", ty: C(859) },
    Decl { ns: NS_V, local: "background", ty: C(847) },
    Decl { ns: NS_V, local: "curve", ty: C(860) },
    Decl { ns: NS_V, local: "fill", ty: C(848) },
    Decl { ns: NS_V, local: "formulas", ty: C(849) },
    Decl { ns: NS_V, local: "group", ty: C(846) },
    Decl { ns: NS_V, local: "handles", ty: C(851) },
    Decl { ns: NS_V, local: "image", ty: C(861) },
    Decl { ns: NS_V, local: "imagedata", ty: C(853) },
    Decl { ns: NS_V, local: "line", ty: C(862) },
    Decl { ns: NS_V, local: "oval", ty: C(863) },
    Decl { ns: NS_V, local: "path", ty: C(854) },
    Decl { ns: NS_V, local: "polyline", ty: C(864) },
    Decl { ns: NS_V, local: "rect", ty: C(865) },
    Decl { ns: NS_V, local: "roundrect", ty: C(866) },
    Decl { ns: NS_V, local: "shadow", ty: C(855) },
    Decl { ns: NS_V, local: "shape", ty: C(844) },
    Decl { ns: NS_V, local: "shapetype", ty: C(845) },
    Decl { ns: NS_V, local: "stroke", ty: C(856) },
    Decl { ns: NS_V, local: "textbox", ty: C(857) },
    Decl { ns: NS_V, local: "textpath", ty: C(858) },
    Decl { ns: NS_O, local: "OLEObject", ty: C(887) },
    Decl { ns: NS_O, local: "bottom", ty: C(889) },
    Decl { ns: NS_O, local: "callout", ty: C(885) },
    Decl { ns: NS_O, local: "clippath", ty: C(890) },
    Decl { ns: NS_O, local: "column", ty: C(889) },
    Decl { ns: NS_O, local: "complex", ty: C(888) },
    Decl { ns: NS_O, local: "diagram", ty: C(877) },
    Decl { ns: NS_O, local: "equationxml", ty: C(878) },
    Decl { ns: NS_O, local: "extrusion", ty: C(884) },
    Decl { ns: NS_O, local: "fill", ty: C(891) },
    Decl { ns: NS_O, local: "ink", ty: C(868) },
    Decl { ns: NS_O, local: "left", ty: C(889) },
    Decl { ns: NS_O, local: "lock", ty: C(886) },
    Decl { ns: NS_O, local: "right", ty: C(889) },
    Decl { ns: NS_O, local: "shapedefaults", ty: C(867) },
    Decl { ns: NS_O, local: "shapelayout", ty: C(870) },
    Decl { ns: NS_O, local: "signatureline", ty: C(869) },
    Decl { ns: NS_O, local: "skew", ty: C(883) },
    Decl { ns: NS_O, local: "top", ty: C(889) },
    Decl { ns: NS_W10, local: "anchorlock", ty: C(894) },
    Decl { ns: NS_W10, local: "borderbottom", ty: C(892) },
    Decl { ns: NS_W10, local: "borderleft", ty: C(892) },
    Decl { ns: NS_W10, local: "borderright", ty: C(892) },
    Decl { ns: NS_W10, local: "bordertop", ty: C(892) },
    Decl { ns: NS_W10, local: "wrap", ty: C(893) },
    Decl { ns: NS_X, local: "ClientData", ty: C(895) },
    Decl { ns: NS_PVML, local: "iscomment", ty: C(896) },
    Decl { ns: NS_PVML, local: "textdata", ty: C(897) },
    Decl { ns: NS_CT, local: "Default", ty: C(899) },
    Decl { ns: NS_CT, local: "Override", ty: C(900) },
    Decl { ns: NS_CT, local: "Types", ty: C(898) },
    Decl { ns: NS_PR, local: "Relationship", ty: C(902) },
    Decl { ns: NS_PR, local: "Relationships", ty: C(901) },
    Decl { ns: NS_CP, local: "coreProperties", ty: C(903) },
];

/// The complex types, by their places.
pub(crate) static COMPLEX: &[Complex] = &[
    // 0: CT_Empty
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 1: CT_OnOff
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 396),
        ],
        content: Content::Empty,
    },
    // 2: CT_LongHexNumber
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 26),
        ],
        content: Content::Empty,
    },
    // 3: CT_Charset
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 28),
            Attr::optional(NS_W, "characterSet", 398),
        ],
        content: Content::Empty,
    },
    // 4: CT_DecimalNumber
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 31),
        ],
        content: Content::Empty,
    },
    // 5: CT_UnsignedDecimalNumber
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 402),
        ],
        content: Content::Empty,
    },
    // 6: CT_DecimalNumberOrPrecent
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 29),
        ],
        content: Content::Empty,
    },
    // 7: CT_TwipsMeasure
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 403),
        ],
        content: Content::Empty,
    },
    // 8: CT_SignedTwipsMeasure
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 32),
        ],
        content: Content::Empty,
    },
    // 9: CT_PixelsMeasure
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 33),
        ],
        content: Content::Empty,
    },
    // 10: CT_HpsMeasure
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 34),
        ],
        content: Content::Empty,
    },
    // 11: CT_SignedHpsMeasure
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 35),
        ],
        content: Content::Empty,
    },
    // 12: CT_MacroName
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 37),
        ],
        content: Content::Empty,
    },
    // 13: CT_String
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 398),
        ],
        content: Content::Empty,
    },
    // 14: CT_TextScale
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 40),
        ],
        content: Content::Empty,
    },
    // 15: CT_Highlight
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 43),
        ],
        content: Content::Empty,
    },
    // 16: CT_Color
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 45),
            Attr::optional(NS_W, "themeColor", 131),
            Attr::optional(NS_W, "themeTint", 28),
            Attr::optional(NS_W, "themeShade", 28),
        ],
        content: Content::Empty,
    },
    // 17: CT_Lang
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 387),
        ],
        content: Content::Empty,
    },
    // 18: CT_Guid
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 395),
        ],
        content: Content::Empty,
    },
    // 19: CT_Underline
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 46),
            Attr::optional(NS_W, "color", 45),
            Attr::optional(NS_W, "themeColor", 131),
            Attr::optional(NS_W, "themeTint", 28),
            Attr::optional(NS_W, "themeShade", 28),
        ],
        content: Content::Empty,
    },
    // 20: CT_TextEffect
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 47),
        ],
        content: Content::Empty,
    },
    // 21: CT_Border
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 48),
            Attr::optional(NS_W, "color", 45),
            Attr::optional(NS_W, "themeColor", 131),
            Attr::optional(NS_W, "themeTint", 28),
            Attr::optional(NS_W, "themeShade", 28),
            Attr::optional(NS_W, "sz", 38),
            Attr::optional(NS_W, "space", 39),
            Attr::optional(NS_W, "shadow", 396),
            Attr::optional(NS_W, "frame", 396),
        ],
        content: Content::Empty,
    },
    // 22: CT_Shd
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 49),
            Attr::optional(NS_W, "color", 45),
            Attr::optional(NS_W, "themeColor", 131),
            Attr::optional(NS_W, "themeTint", 28),
            Attr::optional(NS_W, "themeShade", 28),
            Attr::optional(NS_W, "fill", 45),
            Attr::optional(NS_W, "themeFill", 131),
            Attr::optional(NS_W, "themeFillTint", 28),
            Attr::optional(NS_W, "themeFillShade", 28),
        ],
        content: Content::Empty,
    },
    // 23: CT_VerticalAlignRun
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 404),
        ],
        content: Content::Empty,
    },
    // 24: CT_FitText
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 403),
            Attr::optional(NS_W, "id", 31),
        ],
        content: Content::Empty,
    },
    // 25: CT_Em
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 50),
        ],
        content: Content::Empty,
    },
    // 26: CT_Language
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 387),
            Attr::optional(NS_W, "eastAsia", 387),
            Attr::optional(NS_W, "bidi", 387),
        ],
        content: Content::Empty,
    },
    // 27: CT_EastAsianLayout
    Complex {
        attributes: &[
            Attr::optional(NS_W, "id", 31),
            Attr::optional(NS_W, "combine", 396),
            Attr::optional(NS_W, "combineBrackets", 51),
            Attr::optional(NS_W, "vert", 396),
            Attr::optional(NS_W, "vertCompress", 396),
        ],
        content: Content::Empty,
    },
    // 28: CT_FramePr
    Complex {
        attributes: &[
            Attr::optional(NS_W, "dropCap", 56),
            Attr::optional(NS_W, "lines", 31),
            Attr::optional(NS_W, "w", 403),
            Attr::optional(NS_W, "h", 403),
            Attr::optional(NS_W, "vSpace", 403),
            Attr::optional(NS_W, "hSpace", 403),
            Attr::optional(NS_W, "wrap", 53),
            Attr::optional(NS_W, "hAnchor", 55),
            Attr::optional(NS_W, "vAnchor", 54),
            Attr::optional(NS_W, "x", 32),
            Attr::optional(NS_W, "xAlign", 406),
            Attr::optional(NS_W, "y", 32),
            Attr::optional(NS_W, "yAlign", 407),
            Attr::optional(NS_W, "hRule", 52),
            Attr::optional(NS_W, "anchorLock", 396),
        ],
        content: Content::Empty,
    },
    // 29: CT_TabStop
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 57),
            Attr::optional(NS_W, "leader", 58),
            Attr::required(NS_W, "pos", 32),
        ],
        content: Content::Empty,
    },
    // 30: CT_Spacing
    Complex {
        attributes: &[
            Attr::optional(NS_W, "before", 403),
            Attr::optional(NS_W, "beforeLines", 31),
            Attr::optional(NS_W, "beforeAutospacing", 396),
            Attr::optional(NS_W, "after", 403),
            Attr::optional(NS_W, "afterLines", 31),
            Attr::optional(NS_W, "afterAutospacing", 396),
            Attr::optional(NS_W, "line", 32),
            Attr::optional(NS_W, "lineRule", 59),
        ],
        content: Content::Empty,
    },
    // 31: CT_Ind
    Complex {
        attributes: &[
            Attr::optional(NS_W, "start", 32),
            Attr::optional(NS_W, "startChars", 31),
            Attr::optional(NS_W, "end", 32),
            Attr::optional(NS_W, "endChars", 31),
            Attr::optional(NS_W, "left", 32),
            Attr::optional(NS_W, "leftChars", 31),
            Attr::optional(NS_W, "right", 32),
            Attr::optional(NS_W, "rightChars", 31),
            Attr::optional(NS_W, "hanging", 403),
            Attr::optional(NS_W, "hangingChars", 31),
            Attr::optional(NS_W, "firstLine", 403),
            Attr::optional(NS_W, "firstLineChars", 31),
        ],
        content: Content::Empty,
    },
    // 32: CT_Jc
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 60),
        ],
        content: Content::Empty,
    },
    // 33: CT_JcTable
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 61),
        ],
        content: Content::Empty,
    },
    // 34: CT_View
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 62),
        ],
        content: Content::Empty,
    },
    // 35: CT_Zoom
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 63),
            Attr::required(NS_W, "percent", 29),
        ],
        content: Content::Empty,
    },
    // 36: CT_WritingStyle
    Complex {
        attributes: &[
            Attr::required(NS_W, "lang", 387),
            Attr::required(NS_W, "vendorID", 398),
            Attr::required(NS_W, "dllVersion", 398),
            Attr::optional(NS_W, "nlCheck", 396),
            Attr::required(NS_W, "checkStyle", 396),
            Attr::required(NS_W, "appName", 398),
        ],
        content: Content::Empty,
    },
    // 37: CT_Proof
    Complex {
        attributes: &[
            Attr::optional(NS_W, "spelling", 64),
            Attr::optional(NS_W, "grammar", 64),
        ],
        content: Content::Empty,
    },
    // 38: CT_DocType
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 65),
        ],
        content: Content::Empty,
    },
    // 39: CT_DocProtect
    Complex {
        attributes: &[
            Attr::optional(NS_W, "edit", 66),
            Attr::optional(NS_W, "formatting", 396),
            Attr::optional(NS_W, "enforcement", 396),
            Attr::optional(NS_W, "algorithmName", 398),
            Attr::optional(NS_W, "hashValue", 23),
            Attr::optional(NS_W, "saltValue", 23),
            Attr::optional(NS_W, "spinCount", 31),
            Attr::optional(NS_W, "cryptProviderType", 392),
            Attr::optional(NS_W, "cryptAlgorithmClass", 391),
            Attr::optional(NS_W, "cryptAlgorithmType", 393),
            Attr::optional(NS_W, "cryptAlgorithmSid", 31),
            Attr::optional(NS_W, "cryptSpinCount", 31),
            Attr::optional(NS_W, "cryptProvider", 398),
            Attr::optional(NS_W, "algIdExt", 26),
            Attr::optional(NS_W, "algIdExtSource", 398),
            Attr::optional(NS_W, "cryptProviderTypeExt", 26),
            Attr::optional(NS_W, "cryptProviderTypeExtSource", 398),
            Attr::optional(NS_W, "hash", 23),
            Attr::optional(NS_W, "salt", 23),
        ],
        content: Content::Empty,
    },
    // 40: CT_MailMergeDocType
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 67),
        ],
        content: Content::Empty,
    },
    // 41: CT_MailMergeDataType
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 68),
        ],
        content: Content::Empty,
    },
    // 42: CT_MailMergeDest
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 69),
        ],
        content: Content::Empty,
    },
    // 43: CT_MailMergeOdsoFMDFieldType
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 70),
        ],
        content: Content::Empty,
    },
    // 44: CT_TrackChangesView
    Complex {
        attributes: &[
            Attr::optional(NS_W, "markup", 396),
            Attr::optional(NS_W, "comments", 396),
            Attr::optional(NS_W, "insDel", 396),
            Attr::optional(NS_W, "formatting", 396),
            Attr::optional(NS_W, "inkAnnotations", 396),
        ],
        content: Content::Empty,
    },
    // 45: CT_Kinsoku
    Complex {
        attributes: &[
            Attr::required(NS_W, "lang", 387),
            Attr::required(NS_W, "val", 398),
        ],
        content: Content::Empty,
    },
    // 46: CT_TextDirection
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 71),
        ],
        content: Content::Empty,
    },
    // 47: CT_TextAlignment
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 72),
        ],
        content: Content::Empty,
    },
    // 48: CT_Markup
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
        ],
        content: Content::Empty,
    },
    // 49: CT_TrackChange
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::required(NS_W, "author", 398),
            Attr::optional(NS_W, "date", 36),
        ],
        content: Content::Empty,
    },
    // 50: CT_CellMergeTrackChange
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::required(NS_W, "author", 398),
            Attr::optional(NS_W, "date", 36),
            Attr::optional(NS_W, "vMerge", 74),
            Attr::optional(NS_W, "vMergeOrig", 74),
        ],
        content: Content::Empty,
    },
    // 51: CT_TrackChangeRange
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::required(NS_W, "author", 398),
            Attr::optional(NS_W, "date", 36),
            Attr::optional(NS_W, "displacedByCustomXml", 73),
        ],
        content: Content::Empty,
    },
    // 52: CT_MarkupRange
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::optional(NS_W, "displacedByCustomXml", 73),
        ],
        content: Content::Empty,
    },
    // 53: CT_BookmarkRange
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::optional(NS_W, "displacedByCustomXml", 73),
            Attr::optional(NS_W, "colFirst", 31),
            Attr::optional(NS_W, "colLast", 31),
        ],
        content: Content::Empty,
    },
    // 54: CT_Bookmark
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::optional(NS_W, "displacedByCustomXml", 73),
            Attr::optional(NS_W, "colFirst", 31),
            Attr::optional(NS_W, "colLast", 31),
            Attr::required(NS_W, "name", 398),
        ],
        content: Content::Empty,
    },
    // 55: CT_MoveBookmark
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::optional(NS_W, "displacedByCustomXml", 73),
            Attr::optional(NS_W, "colFirst", 31),
            Attr::optional(NS_W, "colLast", 31),
            Attr::required(NS_W, "name", 398),
            Attr::required(NS_W, "author", 398),
            Attr::required(NS_W, "date", 36),
        ],
        content: Content::Empty,
    },
    // 56: CT_Comment
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::required(NS_W, "author", 398),
            Attr::optional(NS_W, "date", 36),
            Attr::optional(NS_W, "initials", 398),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::choice(
                                &[
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "customXml", C(159), 1, B(1)),
                                            Term::el(NS_W, "sdt", C(152), 1, B(1)),
                                            Term::el(NS_W, "p", C(164), 0, U),
                                            Term::el(NS_W, "tbl", C(192), 0, U),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                                    Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                                    Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                                    Term::choice(
                                                        &[
                                                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                                        ],
                                                        0, U,
                                                    ),
                                                    Term::el(NS_W, "ins", C(67), 0, B(1)),
                                                    Term::el(NS_W, "del", C(67), 0, B(1)),
                                                    Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                                    Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                                    Term::choice(
                                                        &[
                                                            Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                                            Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                                        ],
                                                        0, U,
                                                    ),
                                                ],
                                                0, U,
                                            ),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                            Term::el(NS_W, "altChunk", C(127), 0, U),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 57: CT_TrackChangeNumbering
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::required(NS_W, "author", 398),
            Attr::optional(NS_W, "date", 36),
            Attr::optional(NS_W, "original", 398),
        ],
        content: Content::Empty,
    },
    // 58: CT_TblPrExChange
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::required(NS_W, "author", 398),
            Attr::optional(NS_W, "date", 36),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "tblPrEx", C(190), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 59: CT_TcPrChange
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::required(NS_W, "author", 398),
            Attr::optional(NS_W, "date", 36),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "tcPr", C(176), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 60: CT_TrPrChange
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::required(NS_W, "author", 398),
            Attr::optional(NS_W, "date", 36),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "trPr", C(180), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 61: CT_TblGridChange
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "tblGrid", C(168), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 62: CT_TblPrChange
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::required(NS_W, "author", 398),
            Attr::optional(NS_W, "date", 36),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "tblPr", C(188), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 63: CT_SectPrChange
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::required(NS_W, "author", 398),
            Attr::optional(NS_W, "date", 36),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "sectPr", C(110), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 64: CT_PPrChange
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::required(NS_W, "author", 398),
            Attr::optional(NS_W, "date", 36),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "pPr", C(73), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 65: CT_RPrChange
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::required(NS_W, "author", 398),
            Attr::optional(NS_W, "date", 36),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "rPr", C(124), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 66: CT_ParaRPrChange
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::required(NS_W, "author", 398),
            Attr::optional(NS_W, "date", 36),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "rPr", C(125), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 67: CT_RunTrackChange
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::required(NS_W, "author", 398),
            Attr::optional(NS_W, "date", 36),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_W, "customXml", C(157), 1, B(1)),
                            Term::el(NS_W, "smartTag", C(158), 1, B(1)),
                            Term::el(NS_W, "sdt", C(153), 1, B(1)),
                            Term::el(NS_W, "dir", C(146), 1, B(1)),
                            Term::el(NS_W, "bdo", C(147), 1, B(1)),
                            Term::el(NS_W, "r", C(119), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                    Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                    Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                    Term::el(NS_W, "ins", C(67), 0, B(1)),
                                    Term::el(NS_W, "del", C(67), 0, B(1)),
                                    Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                    Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                            Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                        ],
                        1, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_M, "acc", C(767), 1, B(1)),
                            Term::el(NS_M, "bar", C(769), 1, B(1)),
                            Term::el(NS_M, "box", C(771), 1, B(1)),
                            Term::el(NS_M, "borderBox", C(773), 1, B(1)),
                            Term::el(NS_M, "d", C(775), 1, B(1)),
                            Term::el(NS_M, "eqArr", C(777), 1, B(1)),
                            Term::el(NS_M, "f", C(779), 1, B(1)),
                            Term::el(NS_M, "func", C(781), 1, B(1)),
                            Term::el(NS_M, "groupChr", C(783), 1, B(1)),
                            Term::el(NS_M, "limLow", C(785), 1, B(1)),
                            Term::el(NS_M, "limUpp", C(787), 1, B(1)),
                            Term::el(NS_M, "m", C(793), 1, B(1)),
                            Term::el(NS_M, "nary", C(795), 1, B(1)),
                            Term::el(NS_M, "phant", C(797), 1, B(1)),
                            Term::el(NS_M, "rad", C(799), 1, B(1)),
                            Term::el(NS_M, "sPre", C(801), 1, B(1)),
                            Term::el(NS_M, "sSub", C(803), 1, B(1)),
                            Term::el(NS_M, "sSubSup", C(805), 1, B(1)),
                            Term::el(NS_M, "sSup", C(807), 1, B(1)),
                            Term::el(NS_M, "r", C(764), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                0, U,
            )
        ),
    },
    // 68: CT_NumPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "ilvl", C(4), 0, B(1)),
                    Term::el(NS_W, "numId", C(4), 0, B(1)),
                    Term::el(NS_W, "numberingChange", C(57), 0, B(1)),
                    Term::el(NS_W, "ins", C(49), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 69: CT_PBdr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "top", C(21), 0, B(1)),
                    Term::el(NS_W, "left", C(21), 0, B(1)),
                    Term::el(NS_W, "bottom", C(21), 0, B(1)),
                    Term::el(NS_W, "right", C(21), 0, B(1)),
                    Term::el(NS_W, "between", C(21), 0, B(1)),
                    Term::el(NS_W, "bar", C(21), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 70: CT_Tabs
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "tab", C(29), 1, U),
                ],
                1, B(1),
            )
        ),
    },
    // 71: CT_TextboxTightWrap
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 75),
        ],
        content: Content::Empty,
    },
    // 72: CT_PPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_W, "pStyle", C(13), 0, B(1)),
                            Term::el(NS_W, "keepNext", C(1), 0, B(1)),
                            Term::el(NS_W, "keepLines", C(1), 0, B(1)),
                            Term::el(NS_W, "pageBreakBefore", C(1), 0, B(1)),
                            Term::el(NS_W, "framePr", C(28), 0, B(1)),
                            Term::el(NS_W, "widowControl", C(1), 0, B(1)),
                            Term::el(NS_W, "numPr", C(68), 0, B(1)),
                            Term::el(NS_W, "suppressLineNumbers", C(1), 0, B(1)),
                            Term::el(NS_W, "pBdr", C(69), 0, B(1)),
                            Term::el(NS_W, "shd", C(22), 0, B(1)),
                            Term::el(NS_W, "tabs", C(70), 0, B(1)),
                            Term::el(NS_W, "suppressAutoHyphens", C(1), 0, B(1)),
                            Term::el(NS_W, "kinsoku", C(1), 0, B(1)),
                            Term::el(NS_W, "wordWrap", C(1), 0, B(1)),
                            Term::el(NS_W, "overflowPunct", C(1), 0, B(1)),
                            Term::el(NS_W, "topLinePunct", C(1), 0, B(1)),
                            Term::el(NS_W, "autoSpaceDE", C(1), 0, B(1)),
                            Term::el(NS_W, "autoSpaceDN", C(1), 0, B(1)),
                            Term::el(NS_W, "bidi", C(1), 0, B(1)),
                            Term::el(NS_W, "adjustRightInd", C(1), 0, B(1)),
                            Term::el(NS_W, "snapToGrid", C(1), 0, B(1)),
                            Term::el(NS_W, "spacing", C(30), 0, B(1)),
                            Term::el(NS_W, "ind", C(31), 0, B(1)),
                            Term::el(NS_W, "contextualSpacing", C(1), 0, B(1)),
                            Term::el(NS_W, "mirrorIndents", C(1), 0, B(1)),
                            Term::el(NS_W, "suppressOverlap", C(1), 0, B(1)),
                            Term::el(NS_W, "jc", C(32), 0, B(1)),
                            Term::el(NS_W, "textDirection", C(46), 0, B(1)),
                            Term::el(NS_W, "textAlignment", C(47), 0, B(1)),
                            Term::el(NS_W, "textboxTightWrap", C(71), 0, B(1)),
                            Term::el(NS_W, "outlineLvl", C(4), 0, B(1)),
                            Term::el(NS_W, "divId", C(4), 0, B(1)),
                            Term::el(NS_W, "cnfStyle", C(178), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::seq(
                        &[
                            Term::el(NS_W, "rPr", C(126), 0, B(1)),
                            Term::el(NS_W, "sectPr", C(111), 0, B(1)),
                            Term::el(NS_W, "pPrChange", C(64), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 73: CT_PPrBase
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "pStyle", C(13), 0, B(1)),
                    Term::el(NS_W, "keepNext", C(1), 0, B(1)),
                    Term::el(NS_W, "keepLines", C(1), 0, B(1)),
                    Term::el(NS_W, "pageBreakBefore", C(1), 0, B(1)),
                    Term::el(NS_W, "framePr", C(28), 0, B(1)),
                    Term::el(NS_W, "widowControl", C(1), 0, B(1)),
                    Term::el(NS_W, "numPr", C(68), 0, B(1)),
                    Term::el(NS_W, "suppressLineNumbers", C(1), 0, B(1)),
                    Term::el(NS_W, "pBdr", C(69), 0, B(1)),
                    Term::el(NS_W, "shd", C(22), 0, B(1)),
                    Term::el(NS_W, "tabs", C(70), 0, B(1)),
                    Term::el(NS_W, "suppressAutoHyphens", C(1), 0, B(1)),
                    Term::el(NS_W, "kinsoku", C(1), 0, B(1)),
                    Term::el(NS_W, "wordWrap", C(1), 0, B(1)),
                    Term::el(NS_W, "overflowPunct", C(1), 0, B(1)),
                    Term::el(NS_W, "topLinePunct", C(1), 0, B(1)),
                    Term::el(NS_W, "autoSpaceDE", C(1), 0, B(1)),
                    Term::el(NS_W, "autoSpaceDN", C(1), 0, B(1)),
                    Term::el(NS_W, "bidi", C(1), 0, B(1)),
                    Term::el(NS_W, "adjustRightInd", C(1), 0, B(1)),
                    Term::el(NS_W, "snapToGrid", C(1), 0, B(1)),
                    Term::el(NS_W, "spacing", C(30), 0, B(1)),
                    Term::el(NS_W, "ind", C(31), 0, B(1)),
                    Term::el(NS_W, "contextualSpacing", C(1), 0, B(1)),
                    Term::el(NS_W, "mirrorIndents", C(1), 0, B(1)),
                    Term::el(NS_W, "suppressOverlap", C(1), 0, B(1)),
                    Term::el(NS_W, "jc", C(32), 0, B(1)),
                    Term::el(NS_W, "textDirection", C(46), 0, B(1)),
                    Term::el(NS_W, "textAlignment", C(47), 0, B(1)),
                    Term::el(NS_W, "textboxTightWrap", C(71), 0, B(1)),
                    Term::el(NS_W, "outlineLvl", C(4), 0, B(1)),
                    Term::el(NS_W, "divId", C(4), 0, B(1)),
                    Term::el(NS_W, "cnfStyle", C(178), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 74: CT_PPrGeneral
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_W, "pStyle", C(13), 0, B(1)),
                            Term::el(NS_W, "keepNext", C(1), 0, B(1)),
                            Term::el(NS_W, "keepLines", C(1), 0, B(1)),
                            Term::el(NS_W, "pageBreakBefore", C(1), 0, B(1)),
                            Term::el(NS_W, "framePr", C(28), 0, B(1)),
                            Term::el(NS_W, "widowControl", C(1), 0, B(1)),
                            Term::el(NS_W, "numPr", C(68), 0, B(1)),
                            Term::el(NS_W, "suppressLineNumbers", C(1), 0, B(1)),
                            Term::el(NS_W, "pBdr", C(69), 0, B(1)),
                            Term::el(NS_W, "shd", C(22), 0, B(1)),
                            Term::el(NS_W, "tabs", C(70), 0, B(1)),
                            Term::el(NS_W, "suppressAutoHyphens", C(1), 0, B(1)),
                            Term::el(NS_W, "kinsoku", C(1), 0, B(1)),
                            Term::el(NS_W, "wordWrap", C(1), 0, B(1)),
                            Term::el(NS_W, "overflowPunct", C(1), 0, B(1)),
                            Term::el(NS_W, "topLinePunct", C(1), 0, B(1)),
                            Term::el(NS_W, "autoSpaceDE", C(1), 0, B(1)),
                            Term::el(NS_W, "autoSpaceDN", C(1), 0, B(1)),
                            Term::el(NS_W, "bidi", C(1), 0, B(1)),
                            Term::el(NS_W, "adjustRightInd", C(1), 0, B(1)),
                            Term::el(NS_W, "snapToGrid", C(1), 0, B(1)),
                            Term::el(NS_W, "spacing", C(30), 0, B(1)),
                            Term::el(NS_W, "ind", C(31), 0, B(1)),
                            Term::el(NS_W, "contextualSpacing", C(1), 0, B(1)),
                            Term::el(NS_W, "mirrorIndents", C(1), 0, B(1)),
                            Term::el(NS_W, "suppressOverlap", C(1), 0, B(1)),
                            Term::el(NS_W, "jc", C(32), 0, B(1)),
                            Term::el(NS_W, "textDirection", C(46), 0, B(1)),
                            Term::el(NS_W, "textAlignment", C(47), 0, B(1)),
                            Term::el(NS_W, "textboxTightWrap", C(71), 0, B(1)),
                            Term::el(NS_W, "outlineLvl", C(4), 0, B(1)),
                            Term::el(NS_W, "divId", C(4), 0, B(1)),
                            Term::el(NS_W, "cnfStyle", C(178), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::seq(
                        &[
                            Term::el(NS_W, "pPrChange", C(64), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 75: CT_Control
    Complex {
        attributes: &[
            Attr::optional(NS_W, "name", 398),
            Attr::optional(NS_W, "shapeid", 398),
            Attr::optional(NS_R, "id", 386),
        ],
        content: Content::Empty,
    },
    // 76: CT_Background
    Complex {
        attributes: &[
            Attr::optional(NS_W, "color", 45),
            Attr::optional(NS_W, "themeColor", 131),
            Attr::optional(NS_W, "themeTint", 28),
            Attr::optional(NS_W, "themeShade", 28),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::any(Namespaces::Listed(&["urn:schemas-microsoft-com:vml"]), Process::Lax, 0, U),
                            Term::any(Namespaces::Listed(&["urn:schemas-microsoft-com:office:office"]), Process::Lax, 0, U),
                        ],
                        1, U,
                    ),
                    Term::el(NS_W, "drawing", C(82), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 77: CT_Rel
    Complex {
        attributes: &[
            Attr::required(NS_R, "id", 386),
        ],
        content: Content::Empty,
    },
    // 78: CT_Object
    Complex {
        attributes: &[
            Attr::optional(NS_W, "dxaOrig", 403),
            Attr::optional(NS_W, "dyaOrig", 403),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::any(Namespaces::Listed(&["urn:schemas-microsoft-com:vml"]), Process::Lax, 0, U),
                            Term::any(Namespaces::Listed(&["urn:schemas-microsoft-com:office:office"]), Process::Lax, 0, U),
                        ],
                        1, U,
                    ),
                    Term::el(NS_W, "drawing", C(82), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_W, "control", C(75), 1, B(1)),
                            Term::el(NS_W, "objectLink", C(81), 1, B(1)),
                            Term::el(NS_W, "objectEmbed", C(80), 1, B(1)),
                            Term::el(NS_W, "movie", C(77), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 79: CT_Picture
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::any(Namespaces::Listed(&["urn:schemas-microsoft-com:vml"]), Process::Lax, 0, U),
                            Term::any(Namespaces::Listed(&["urn:schemas-microsoft-com:office:office"]), Process::Lax, 0, U),
                        ],
                        1, U,
                    ),
                    Term::el(NS_W, "movie", C(77), 0, B(1)),
                    Term::el(NS_W, "control", C(75), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 80: CT_ObjectEmbed
    Complex {
        attributes: &[
            Attr::optional(NS_W, "drawAspect", 76),
            Attr::required(NS_R, "id", 386),
            Attr::optional(NS_W, "progId", 398),
            Attr::optional(NS_W, "shapeId", 398),
            Attr::optional(NS_W, "fieldCodes", 398),
        ],
        content: Content::Empty,
    },
    // 81: CT_ObjectLink
    Complex {
        attributes: &[
            Attr::optional(NS_W, "drawAspect", 76),
            Attr::required(NS_R, "id", 386),
            Attr::optional(NS_W, "progId", 398),
            Attr::optional(NS_W, "shapeId", 398),
            Attr::optional(NS_W, "fieldCodes", 398),
            Attr::required(NS_W, "updateMode", 77),
            Attr::optional(NS_W, "lockedField", 396),
        ],
        content: Content::Empty,
    },
    // 82: CT_Drawing
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_WP, "anchor", C(526), 0, B(1)),
                    Term::el(NS_WP, "inline", C(517), 0, B(1)),
                ],
                1, U,
            )
        ),
    },
    // 83: CT_SimpleField
    Complex {
        attributes: &[
            Attr::required(NS_W, "instr", 398),
            Attr::optional(NS_W, "fldLock", 396),
            Attr::optional(NS_W, "dirty", 396),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "fldData", C(118), 0, B(1)),
                    Term::choice(
                        &[
                            Term::choice(
                                &[
                                    Term::el(NS_W, "customXml", C(157), 1, B(1)),
                                    Term::el(NS_W, "smartTag", C(158), 1, B(1)),
                                    Term::el(NS_W, "sdt", C(153), 1, B(1)),
                                    Term::el(NS_W, "dir", C(146), 1, B(1)),
                                    Term::el(NS_W, "bdo", C(147), 1, B(1)),
                                    Term::el(NS_W, "r", C(119), 1, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                            Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                            Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                                    Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                                    Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                                    Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                                    Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                                ],
                                                0, U,
                                            ),
                                            Term::el(NS_W, "ins", C(67), 0, B(1)),
                                            Term::el(NS_W, "del", C(67), 0, B(1)),
                                            Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                            Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                                    Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                                ],
                                                0, U,
                                            ),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                            Term::el(NS_W, "fldSimple", C(83), 0, U),
                            Term::el(NS_W, "hyperlink", C(87), 1, B(1)),
                            Term::el(NS_W, "subDoc", C(77), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 84: CT_FFTextType
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 83),
        ],
        content: Content::Empty,
    },
    // 85: CT_FFName
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 82),
        ],
        content: Content::Empty,
    },
    // 86: CT_FldChar
    Complex {
        attributes: &[
            Attr::required(NS_W, "fldCharType", 78),
            Attr::optional(NS_W, "fldLock", 396),
            Attr::optional(NS_W, "dirty", 396),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_W, "fldData", C(118), 0, B(1)),
                    Term::el(NS_W, "ffData", C(88), 0, B(1)),
                    Term::el(NS_W, "numberingChange", C(57), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 87: CT_Hyperlink
    Complex {
        attributes: &[
            Attr::optional(NS_W, "tgtFrame", 398),
            Attr::optional(NS_W, "tooltip", 398),
            Attr::optional(NS_W, "docLocation", 398),
            Attr::optional(NS_W, "history", 396),
            Attr::optional(NS_W, "anchor", 398),
            Attr::optional(NS_R, "id", 386),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_W, "customXml", C(157), 1, B(1)),
                            Term::el(NS_W, "smartTag", C(158), 1, B(1)),
                            Term::el(NS_W, "sdt", C(153), 1, B(1)),
                            Term::el(NS_W, "dir", C(146), 1, B(1)),
                            Term::el(NS_W, "bdo", C(147), 1, B(1)),
                            Term::el(NS_W, "r", C(119), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                    Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                    Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                    Term::el(NS_W, "ins", C(67), 0, B(1)),
                                    Term::el(NS_W, "del", C(67), 0, B(1)),
                                    Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                    Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                            Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                        ],
                        0, U,
                    ),
                    Term::el(NS_W, "fldSimple", C(83), 0, U),
                    Term::el(NS_W, "hyperlink", C(87), 1, B(1)),
                    Term::el(NS_W, "subDoc", C(77), 1, B(1)),
                ],
                0, U,
            )
        ),
    },
    // 88: CT_FFData
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_W, "name", C(85), 1, B(1)),
                    Term::el(NS_W, "label", C(4), 0, B(1)),
                    Term::el(NS_W, "tabIndex", C(5), 0, B(1)),
                    Term::el(NS_W, "enabled", C(1), 1, B(1)),
                    Term::el(NS_W, "calcOnExit", C(1), 1, B(1)),
                    Term::el(NS_W, "entryMacro", C(12), 0, B(1)),
                    Term::el(NS_W, "exitMacro", C(12), 0, B(1)),
                    Term::el(NS_W, "helpText", C(89), 0, B(1)),
                    Term::el(NS_W, "statusText", C(90), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_W, "checkBox", C(91), 1, B(1)),
                            Term::el(NS_W, "ddList", C(92), 1, B(1)),
                            Term::el(NS_W, "textInput", C(93), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, U,
            )
        ),
    },
    // 89: CT_FFHelpText
    Complex {
        attributes: &[
            Attr::optional(NS_W, "type", 79),
            Attr::optional(NS_W, "val", 80),
        ],
        content: Content::Empty,
    },
    // 90: CT_FFStatusText
    Complex {
        attributes: &[
            Attr::optional(NS_W, "type", 79),
            Attr::optional(NS_W, "val", 81),
        ],
        content: Content::Empty,
    },
    // 91: CT_FFCheckBox
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_W, "size", C(10), 1, B(1)),
                            Term::el(NS_W, "sizeAuto", C(1), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_W, "default", C(1), 0, B(1)),
                    Term::el(NS_W, "checked", C(1), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 92: CT_FFDDList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "result", C(4), 0, B(1)),
                    Term::el(NS_W, "default", C(4), 0, B(1)),
                    Term::el(NS_W, "listEntry", C(13), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 93: CT_FFTextInput
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "type", C(84), 0, B(1)),
                    Term::el(NS_W, "default", C(13), 0, B(1)),
                    Term::el(NS_W, "maxLength", C(4), 0, B(1)),
                    Term::el(NS_W, "format", C(13), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 94: CT_SectType
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 84),
        ],
        content: Content::Empty,
    },
    // 95: CT_PaperSource
    Complex {
        attributes: &[
            Attr::optional(NS_W, "first", 31),
            Attr::optional(NS_W, "other", 31),
        ],
        content: Content::Empty,
    },
    // 96: CT_PageSz
    Complex {
        attributes: &[
            Attr::optional(NS_W, "w", 403),
            Attr::optional(NS_W, "h", 403),
            Attr::optional(NS_W, "orient", 86),
            Attr::optional(NS_W, "code", 31),
        ],
        content: Content::Empty,
    },
    // 97: CT_PageMar
    Complex {
        attributes: &[
            Attr::required(NS_W, "top", 32),
            Attr::required(NS_W, "right", 403),
            Attr::required(NS_W, "bottom", 32),
            Attr::required(NS_W, "left", 403),
            Attr::required(NS_W, "header", 403),
            Attr::required(NS_W, "footer", 403),
            Attr::required(NS_W, "gutter", 403),
        ],
        content: Content::Empty,
    },
    // 98: CT_PageBorders
    Complex {
        attributes: &[
            Attr::optional(NS_W, "zOrder", 87),
            Attr::optional(NS_W, "display", 88),
            Attr::optional(NS_W, "offsetFrom", 89),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "top", C(101), 0, B(1)),
                    Term::el(NS_W, "left", C(99), 0, B(1)),
                    Term::el(NS_W, "bottom", C(100), 0, B(1)),
                    Term::el(NS_W, "right", C(99), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 99: CT_PageBorder
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 48),
            Attr::optional(NS_W, "color", 45),
            Attr::optional(NS_W, "themeColor", 131),
            Attr::optional(NS_W, "themeTint", 28),
            Attr::optional(NS_W, "themeShade", 28),
            Attr::optional(NS_W, "sz", 38),
            Attr::optional(NS_W, "space", 39),
            Attr::optional(NS_W, "shadow", 396),
            Attr::optional(NS_W, "frame", 396),
            Attr::optional(NS_R, "id", 386),
        ],
        content: Content::Empty,
    },
    // 100: CT_BottomPageBorder
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 48),
            Attr::optional(NS_W, "color", 45),
            Attr::optional(NS_W, "themeColor", 131),
            Attr::optional(NS_W, "themeTint", 28),
            Attr::optional(NS_W, "themeShade", 28),
            Attr::optional(NS_W, "sz", 38),
            Attr::optional(NS_W, "space", 39),
            Attr::optional(NS_W, "shadow", 396),
            Attr::optional(NS_W, "frame", 396),
            Attr::optional(NS_R, "id", 386),
            Attr::optional(NS_R, "bottomLeft", 386),
            Attr::optional(NS_R, "bottomRight", 386),
        ],
        content: Content::Empty,
    },
    // 101: CT_TopPageBorder
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 48),
            Attr::optional(NS_W, "color", 45),
            Attr::optional(NS_W, "themeColor", 131),
            Attr::optional(NS_W, "themeTint", 28),
            Attr::optional(NS_W, "themeShade", 28),
            Attr::optional(NS_W, "sz", 38),
            Attr::optional(NS_W, "space", 39),
            Attr::optional(NS_W, "shadow", 396),
            Attr::optional(NS_W, "frame", 396),
            Attr::optional(NS_R, "id", 386),
            Attr::optional(NS_R, "topLeft", 386),
            Attr::optional(NS_R, "topRight", 386),
        ],
        content: Content::Empty,
    },
    // 102: CT_LineNumber
    Complex {
        attributes: &[
            Attr::optional(NS_W, "countBy", 31),
            Attr::optional(NS_W, "start", 31),
            Attr::optional(NS_W, "distance", 403),
            Attr::optional(NS_W, "restart", 91),
        ],
        content: Content::Empty,
    },
    // 103: CT_PageNumber
    Complex {
        attributes: &[
            Attr::optional(NS_W, "fmt", 85),
            Attr::optional(NS_W, "start", 31),
            Attr::optional(NS_W, "chapStyle", 31),
            Attr::optional(NS_W, "chapSep", 90),
        ],
        content: Content::Empty,
    },
    // 104: CT_Column
    Complex {
        attributes: &[
            Attr::optional(NS_W, "w", 403),
            Attr::optional(NS_W, "space", 403),
        ],
        content: Content::Empty,
    },
    // 105: CT_Columns
    Complex {
        attributes: &[
            Attr::optional(NS_W, "equalWidth", 396),
            Attr::optional(NS_W, "space", 403),
            Attr::optional(NS_W, "num", 31),
            Attr::optional(NS_W, "sep", 396),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "col", C(104), 1, B(45)),
                ],
                0, B(1),
            )
        ),
    },
    // 106: CT_VerticalJc
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 92),
        ],
        content: Content::Empty,
    },
    // 107: CT_DocGrid
    Complex {
        attributes: &[
            Attr::optional(NS_W, "type", 93),
            Attr::optional(NS_W, "linePitch", 31),
            Attr::optional(NS_W, "charSpace", 31),
        ],
        content: Content::Empty,
    },
    // 108: CT_HdrFtrRef
    Complex {
        attributes: &[
            Attr::required(NS_R, "id", 386),
            Attr::required(NS_W, "type", 94),
        ],
        content: Content::Empty,
    },
    // 109: CT_HdrFtr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::choice(
                        &[
                            Term::choice(
                                &[
                                    Term::el(NS_W, "customXml", C(159), 1, B(1)),
                                    Term::el(NS_W, "sdt", C(152), 1, B(1)),
                                    Term::el(NS_W, "p", C(164), 0, U),
                                    Term::el(NS_W, "tbl", C(192), 0, U),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                            Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                            Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                                    Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                                    Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                                    Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                                    Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                                ],
                                                0, U,
                                            ),
                                            Term::el(NS_W, "ins", C(67), 0, B(1)),
                                            Term::el(NS_W, "del", C(67), 0, B(1)),
                                            Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                            Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                                    Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                                ],
                                                0, U,
                                            ),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                        ],
                        0, U,
                    ),
                    Term::el(NS_W, "altChunk", C(127), 0, U),
                ],
                1, U,
            )
        ),
    },
    // 110: CT_SectPrBase
    Complex {
        attributes: &[
            Attr::optional(NS_W, "rsidRPr", 26),
            Attr::optional(NS_W, "rsidDel", 26),
            Attr::optional(NS_W, "rsidR", 26),
            Attr::optional(NS_W, "rsidSect", 26),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_W, "footnotePr", C(201), 0, B(1)),
                            Term::el(NS_W, "endnotePr", C(202), 0, B(1)),
                            Term::el(NS_W, "type", C(94), 0, B(1)),
                            Term::el(NS_W, "pgSz", C(96), 0, B(1)),
                            Term::el(NS_W, "pgMar", C(97), 0, B(1)),
                            Term::el(NS_W, "paperSrc", C(95), 0, B(1)),
                            Term::el(NS_W, "pgBorders", C(98), 0, B(1)),
                            Term::el(NS_W, "lnNumType", C(102), 0, B(1)),
                            Term::el(NS_W, "pgNumType", C(103), 0, B(1)),
                            Term::el(NS_W, "cols", C(105), 0, B(1)),
                            Term::el(NS_W, "formProt", C(1), 0, B(1)),
                            Term::el(NS_W, "vAlign", C(106), 0, B(1)),
                            Term::el(NS_W, "noEndnote", C(1), 0, B(1)),
                            Term::el(NS_W, "titlePg", C(1), 0, B(1)),
                            Term::el(NS_W, "textDirection", C(46), 0, B(1)),
                            Term::el(NS_W, "bidi", C(1), 0, B(1)),
                            Term::el(NS_W, "rtlGutter", C(1), 0, B(1)),
                            Term::el(NS_W, "docGrid", C(107), 0, B(1)),
                            Term::el(NS_W, "printerSettings", C(77), 0, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 111: CT_SectPr
    Complex {
        attributes: &[
            Attr::optional(NS_W, "rsidRPr", 26),
            Attr::optional(NS_W, "rsidDel", 26),
            Attr::optional(NS_W, "rsidR", 26),
            Attr::optional(NS_W, "rsidSect", 26),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_W, "headerReference", C(108), 0, B(1)),
                            Term::el(NS_W, "footerReference", C(108), 0, B(1)),
                        ],
                        0, B(6),
                    ),
                    Term::seq(
                        &[
                            Term::el(NS_W, "footnotePr", C(201), 0, B(1)),
                            Term::el(NS_W, "endnotePr", C(202), 0, B(1)),
                            Term::el(NS_W, "type", C(94), 0, B(1)),
                            Term::el(NS_W, "pgSz", C(96), 0, B(1)),
                            Term::el(NS_W, "pgMar", C(97), 0, B(1)),
                            Term::el(NS_W, "paperSrc", C(95), 0, B(1)),
                            Term::el(NS_W, "pgBorders", C(98), 0, B(1)),
                            Term::el(NS_W, "lnNumType", C(102), 0, B(1)),
                            Term::el(NS_W, "pgNumType", C(103), 0, B(1)),
                            Term::el(NS_W, "cols", C(105), 0, B(1)),
                            Term::el(NS_W, "formProt", C(1), 0, B(1)),
                            Term::el(NS_W, "vAlign", C(106), 0, B(1)),
                            Term::el(NS_W, "noEndnote", C(1), 0, B(1)),
                            Term::el(NS_W, "titlePg", C(1), 0, B(1)),
                            Term::el(NS_W, "textDirection", C(46), 0, B(1)),
                            Term::el(NS_W, "bidi", C(1), 0, B(1)),
                            Term::el(NS_W, "rtlGutter", C(1), 0, B(1)),
                            Term::el(NS_W, "docGrid", C(107), 0, B(1)),
                            Term::el(NS_W, "printerSettings", C(77), 0, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_W, "sectPrChange", C(63), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 112: CT_Br
    Complex {
        attributes: &[
            Attr::optional(NS_W, "type", 96),
            Attr::optional(NS_W, "clear", 97),
        ],
        content: Content::Empty,
    },
    // 113: CT_PTab
    Complex {
        attributes: &[
            Attr::required(NS_W, "alignment", 98),
            Attr::required(NS_W, "relativeTo", 99),
            Attr::required(NS_W, "leader", 100),
        ],
        content: Content::Empty,
    },
    // 114: CT_Sym
    Complex {
        attributes: &[
            Attr::optional(NS_W, "font", 398),
            Attr::optional(NS_W, "char", 27),
        ],
        content: Content::Empty,
    },
    // 115: CT_ProofErr
    Complex {
        attributes: &[
            Attr::required(NS_W, "type", 101),
        ],
        content: Content::Empty,
    },
    // 116: CT_Perm
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 398),
            Attr::optional(NS_W, "displacedByCustomXml", 73),
        ],
        content: Content::Empty,
    },
    // 117: CT_PermStart
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 398),
            Attr::optional(NS_W, "displacedByCustomXml", 73),
            Attr::optional(NS_W, "edGrp", 102),
            Attr::optional(NS_W, "ed", 398),
            Attr::optional(NS_W, "colFirst", 31),
            Attr::optional(NS_W, "colLast", 31),
        ],
        content: Content::Empty,
    },
    // 118: CT_Text
    Complex {
        attributes: &[
            Attr::optional(NS_XML, "space", 25),
        ],
        content: Content::Text(398),
    },
    // 119: CT_R
    Complex {
        attributes: &[
            Attr::optional(NS_W, "rsidRPr", 26),
            Attr::optional(NS_W, "rsidDel", 26),
            Attr::optional(NS_W, "rsidR", 26),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_W, "rPr", C(121), 0, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_W, "br", C(112), 1, B(1)),
                            Term::el(NS_W, "t", C(118), 1, B(1)),
                            Term::el(NS_W, "contentPart", C(77), 1, B(1)),
                            Term::el(NS_W, "delText", C(118), 1, B(1)),
                            Term::el(NS_W, "instrText", C(118), 1, B(1)),
                            Term::el(NS_W, "delInstrText", C(118), 1, B(1)),
                            Term::el(NS_W, "noBreakHyphen", C(0), 1, B(1)),
                            Term::el(NS_W, "softHyphen", C(0), 0, B(1)),
                            Term::el(NS_W, "dayShort", C(0), 0, B(1)),
                            Term::el(NS_W, "monthShort", C(0), 0, B(1)),
                            Term::el(NS_W, "yearShort", C(0), 0, B(1)),
                            Term::el(NS_W, "dayLong", C(0), 0, B(1)),
                            Term::el(NS_W, "monthLong", C(0), 0, B(1)),
                            Term::el(NS_W, "yearLong", C(0), 0, B(1)),
                            Term::el(NS_W, "annotationRef", C(0), 0, B(1)),
                            Term::el(NS_W, "footnoteRef", C(0), 0, B(1)),
                            Term::el(NS_W, "endnoteRef", C(0), 0, B(1)),
                            Term::el(NS_W, "separator", C(0), 0, B(1)),
                            Term::el(NS_W, "continuationSeparator", C(0), 0, B(1)),
                            Term::el(NS_W, "sym", C(114), 0, B(1)),
                            Term::el(NS_W, "pgNum", C(0), 0, B(1)),
                            Term::el(NS_W, "cr", C(0), 0, B(1)),
                            Term::el(NS_W, "tab", C(0), 0, B(1)),
                            Term::el(NS_W, "object", C(78), 1, B(1)),
                            Term::el(NS_W, "pict", C(79), 1, B(1)),
                            Term::el(NS_W, "fldChar", C(86), 1, B(1)),
                            Term::el(NS_W, "ruby", C(132), 1, B(1)),
                            Term::el(NS_W, "footnoteReference", C(198), 1, B(1)),
                            Term::el(NS_W, "endnoteReference", C(198), 1, B(1)),
                            Term::el(NS_W, "commentReference", C(48), 1, B(1)),
                            Term::el(NS_W, "drawing", C(82), 1, B(1)),
                            Term::el(NS_W, "ptab", C(113), 0, B(1)),
                            Term::el(NS_W, "lastRenderedPageBreak", C(0), 0, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 120: CT_Fonts
    Complex {
        attributes: &[
            Attr::optional(NS_W, "hint", 103),
            Attr::optional(NS_W, "ascii", 398),
            Attr::optional(NS_W, "hAnsi", 398),
            Attr::optional(NS_W, "eastAsia", 398),
            Attr::optional(NS_W, "cs", 398),
            Attr::optional(NS_W, "asciiTheme", 104),
            Attr::optional(NS_W, "hAnsiTheme", 104),
            Attr::optional(NS_W, "eastAsiaTheme", 104),
            Attr::optional(NS_W, "cstheme", 104),
        ],
        content: Content::Empty,
    },
    // 121: CT_RPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::choice(
                                &[
                                    Term::el(NS_W, "rStyle", C(13), 1, B(1)),
                                    Term::el(NS_W, "rFonts", C(120), 1, B(1)),
                                    Term::el(NS_W, "b", C(1), 1, B(1)),
                                    Term::el(NS_W, "bCs", C(1), 1, B(1)),
                                    Term::el(NS_W, "i", C(1), 1, B(1)),
                                    Term::el(NS_W, "iCs", C(1), 1, B(1)),
                                    Term::el(NS_W, "caps", C(1), 1, B(1)),
                                    Term::el(NS_W, "smallCaps", C(1), 1, B(1)),
                                    Term::el(NS_W, "strike", C(1), 1, B(1)),
                                    Term::el(NS_W, "dstrike", C(1), 1, B(1)),
                                    Term::el(NS_W, "outline", C(1), 1, B(1)),
                                    Term::el(NS_W, "shadow", C(1), 1, B(1)),
                                    Term::el(NS_W, "emboss", C(1), 1, B(1)),
                                    Term::el(NS_W, "imprint", C(1), 1, B(1)),
                                    Term::el(NS_W, "noProof", C(1), 1, B(1)),
                                    Term::el(NS_W, "snapToGrid", C(1), 1, B(1)),
                                    Term::el(NS_W, "vanish", C(1), 1, B(1)),
                                    Term::el(NS_W, "webHidden", C(1), 1, B(1)),
                                    Term::el(NS_W, "color", C(16), 1, B(1)),
                                    Term::el(NS_W, "spacing", C(8), 1, B(1)),
                                    Term::el(NS_W, "w", C(14), 1, B(1)),
                                    Term::el(NS_W, "kern", C(10), 1, B(1)),
                                    Term::el(NS_W, "position", C(11), 1, B(1)),
                                    Term::el(NS_W, "sz", C(10), 1, B(1)),
                                    Term::el(NS_W, "szCs", C(10), 1, B(1)),
                                    Term::el(NS_W, "highlight", C(15), 1, B(1)),
                                    Term::el(NS_W, "u", C(19), 1, B(1)),
                                    Term::el(NS_W, "effect", C(20), 1, B(1)),
                                    Term::el(NS_W, "bdr", C(21), 1, B(1)),
                                    Term::el(NS_W, "shd", C(22), 1, B(1)),
                                    Term::el(NS_W, "fitText", C(24), 1, B(1)),
                                    Term::el(NS_W, "vertAlign", C(23), 1, B(1)),
                                    Term::el(NS_W, "rtl", C(1), 1, B(1)),
                                    Term::el(NS_W, "cs", C(1), 1, B(1)),
                                    Term::el(NS_W, "em", C(25), 1, B(1)),
                                    Term::el(NS_W, "lang", C(26), 1, B(1)),
                                    Term::el(NS_W, "eastAsianLayout", C(27), 1, B(1)),
                                    Term::el(NS_W, "specVanish", C(1), 1, B(1)),
                                    Term::el(NS_W, "oMath", C(1), 1, B(1)),
                                ],
                                0, U,
                            ),
                            Term::el(NS_W, "rPrChange", C(65), 0, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 122: CT_MathCtrlIns
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::required(NS_W, "author", 398),
            Attr::optional(NS_W, "date", 36),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_W, "del", C(65), 1, B(1)),
                    Term::el(NS_W, "rPr", C(121), 1, B(1)),
                ],
                0, B(1),
            )
        ),
    },
    // 123: CT_MathCtrlDel
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
            Attr::required(NS_W, "author", 398),
            Attr::optional(NS_W, "date", 36),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_W, "rPr", C(121), 1, B(1)),
                ],
                0, B(1),
            )
        ),
    },
    // 124: CT_RPrOriginal
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_W, "rStyle", C(13), 1, B(1)),
                            Term::el(NS_W, "rFonts", C(120), 1, B(1)),
                            Term::el(NS_W, "b", C(1), 1, B(1)),
                            Term::el(NS_W, "bCs", C(1), 1, B(1)),
                            Term::el(NS_W, "i", C(1), 1, B(1)),
                            Term::el(NS_W, "iCs", C(1), 1, B(1)),
                            Term::el(NS_W, "caps", C(1), 1, B(1)),
                            Term::el(NS_W, "smallCaps", C(1), 1, B(1)),
                            Term::el(NS_W, "strike", C(1), 1, B(1)),
                            Term::el(NS_W, "dstrike", C(1), 1, B(1)),
                            Term::el(NS_W, "outline", C(1), 1, B(1)),
                            Term::el(NS_W, "shadow", C(1), 1, B(1)),
                            Term::el(NS_W, "emboss", C(1), 1, B(1)),
                            Term::el(NS_W, "imprint", C(1), 1, B(1)),
                            Term::el(NS_W, "noProof", C(1), 1, B(1)),
                            Term::el(NS_W, "snapToGrid", C(1), 1, B(1)),
                            Term::el(NS_W, "vanish", C(1), 1, B(1)),
                            Term::el(NS_W, "webHidden", C(1), 1, B(1)),
                            Term::el(NS_W, "color", C(16), 1, B(1)),
                            Term::el(NS_W, "spacing", C(8), 1, B(1)),
                            Term::el(NS_W, "w", C(14), 1, B(1)),
                            Term::el(NS_W, "kern", C(10), 1, B(1)),
                            Term::el(NS_W, "position", C(11), 1, B(1)),
                            Term::el(NS_W, "sz", C(10), 1, B(1)),
                            Term::el(NS_W, "szCs", C(10), 1, B(1)),
                            Term::el(NS_W, "highlight", C(15), 1, B(1)),
                            Term::el(NS_W, "u", C(19), 1, B(1)),
                            Term::el(NS_W, "effect", C(20), 1, B(1)),
                            Term::el(NS_W, "bdr", C(21), 1, B(1)),
                            Term::el(NS_W, "shd", C(22), 1, B(1)),
                            Term::el(NS_W, "fitText", C(24), 1, B(1)),
                            Term::el(NS_W, "vertAlign", C(23), 1, B(1)),
                            Term::el(NS_W, "rtl", C(1), 1, B(1)),
                            Term::el(NS_W, "cs", C(1), 1, B(1)),
                            Term::el(NS_W, "em", C(25), 1, B(1)),
                            Term::el(NS_W, "lang", C(26), 1, B(1)),
                            Term::el(NS_W, "eastAsianLayout", C(27), 1, B(1)),
                            Term::el(NS_W, "specVanish", C(1), 1, B(1)),
                            Term::el(NS_W, "oMath", C(1), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 125: CT_ParaRPrOriginal
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_W, "ins", C(49), 0, B(1)),
                            Term::el(NS_W, "del", C(49), 0, B(1)),
                            Term::el(NS_W, "moveFrom", C(49), 0, B(1)),
                            Term::el(NS_W, "moveTo", C(49), 0, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_W, "rStyle", C(13), 1, B(1)),
                            Term::el(NS_W, "rFonts", C(120), 1, B(1)),
                            Term::el(NS_W, "b", C(1), 1, B(1)),
                            Term::el(NS_W, "bCs", C(1), 1, B(1)),
                            Term::el(NS_W, "i", C(1), 1, B(1)),
                            Term::el(NS_W, "iCs", C(1), 1, B(1)),
                            Term::el(NS_W, "caps", C(1), 1, B(1)),
                            Term::el(NS_W, "smallCaps", C(1), 1, B(1)),
                            Term::el(NS_W, "strike", C(1), 1, B(1)),
                            Term::el(NS_W, "dstrike", C(1), 1, B(1)),
                            Term::el(NS_W, "outline", C(1), 1, B(1)),
                            Term::el(NS_W, "shadow", C(1), 1, B(1)),
                            Term::el(NS_W, "emboss", C(1), 1, B(1)),
                            Term::el(NS_W, "imprint", C(1), 1, B(1)),
                            Term::el(NS_W, "noProof", C(1), 1, B(1)),
                            Term::el(NS_W, "snapToGrid", C(1), 1, B(1)),
                            Term::el(NS_W, "vanish", C(1), 1, B(1)),
                            Term::el(NS_W, "webHidden", C(1), 1, B(1)),
                            Term::el(NS_W, "color", C(16), 1, B(1)),
                            Term::el(NS_W, "spacing", C(8), 1, B(1)),
                            Term::el(NS_W, "w", C(14), 1, B(1)),
                            Term::el(NS_W, "kern", C(10), 1, B(1)),
                            Term::el(NS_W, "position", C(11), 1, B(1)),
                            Term::el(NS_W, "sz", C(10), 1, B(1)),
                            Term::el(NS_W, "szCs", C(10), 1, B(1)),
                            Term::el(NS_W, "highlight", C(15), 1, B(1)),
                            Term::el(NS_W, "u", C(19), 1, B(1)),
                            Term::el(NS_W, "effect", C(20), 1, B(1)),
                            Term::el(NS_W, "bdr", C(21), 1, B(1)),
                            Term::el(NS_W, "shd", C(22), 1, B(1)),
                            Term::el(NS_W, "fitText", C(24), 1, B(1)),
                            Term::el(NS_W, "vertAlign", C(23), 1, B(1)),
                            Term::el(NS_W, "rtl", C(1), 1, B(1)),
                            Term::el(NS_W, "cs", C(1), 1, B(1)),
                            Term::el(NS_W, "em", C(25), 1, B(1)),
                            Term::el(NS_W, "lang", C(26), 1, B(1)),
                            Term::el(NS_W, "eastAsianLayout", C(27), 1, B(1)),
                            Term::el(NS_W, "specVanish", C(1), 1, B(1)),
                            Term::el(NS_W, "oMath", C(1), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 126: CT_ParaRPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_W, "ins", C(49), 0, B(1)),
                            Term::el(NS_W, "del", C(49), 0, B(1)),
                            Term::el(NS_W, "moveFrom", C(49), 0, B(1)),
                            Term::el(NS_W, "moveTo", C(49), 0, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_W, "rStyle", C(13), 1, B(1)),
                            Term::el(NS_W, "rFonts", C(120), 1, B(1)),
                            Term::el(NS_W, "b", C(1), 1, B(1)),
                            Term::el(NS_W, "bCs", C(1), 1, B(1)),
                            Term::el(NS_W, "i", C(1), 1, B(1)),
                            Term::el(NS_W, "iCs", C(1), 1, B(1)),
                            Term::el(NS_W, "caps", C(1), 1, B(1)),
                            Term::el(NS_W, "smallCaps", C(1), 1, B(1)),
                            Term::el(NS_W, "strike", C(1), 1, B(1)),
                            Term::el(NS_W, "dstrike", C(1), 1, B(1)),
                            Term::el(NS_W, "outline", C(1), 1, B(1)),
                            Term::el(NS_W, "shadow", C(1), 1, B(1)),
                            Term::el(NS_W, "emboss", C(1), 1, B(1)),
                            Term::el(NS_W, "imprint", C(1), 1, B(1)),
                            Term::el(NS_W, "noProof", C(1), 1, B(1)),
                            Term::el(NS_W, "snapToGrid", C(1), 1, B(1)),
                            Term::el(NS_W, "vanish", C(1), 1, B(1)),
                            Term::el(NS_W, "webHidden", C(1), 1, B(1)),
                            Term::el(NS_W, "color", C(16), 1, B(1)),
                            Term::el(NS_W, "spacing", C(8), 1, B(1)),
                            Term::el(NS_W, "w", C(14), 1, B(1)),
                            Term::el(NS_W, "kern", C(10), 1, B(1)),
                            Term::el(NS_W, "position", C(11), 1, B(1)),
                            Term::el(NS_W, "sz", C(10), 1, B(1)),
                            Term::el(NS_W, "szCs", C(10), 1, B(1)),
                            Term::el(NS_W, "highlight", C(15), 1, B(1)),
                            Term::el(NS_W, "u", C(19), 1, B(1)),
                            Term::el(NS_W, "effect", C(20), 1, B(1)),
                            Term::el(NS_W, "bdr", C(21), 1, B(1)),
                            Term::el(NS_W, "shd", C(22), 1, B(1)),
                            Term::el(NS_W, "fitText", C(24), 1, B(1)),
                            Term::el(NS_W, "vertAlign", C(23), 1, B(1)),
                            Term::el(NS_W, "rtl", C(1), 1, B(1)),
                            Term::el(NS_W, "cs", C(1), 1, B(1)),
                            Term::el(NS_W, "em", C(25), 1, B(1)),
                            Term::el(NS_W, "lang", C(26), 1, B(1)),
                            Term::el(NS_W, "eastAsianLayout", C(27), 1, B(1)),
                            Term::el(NS_W, "specVanish", C(1), 1, B(1)),
                            Term::el(NS_W, "oMath", C(1), 1, B(1)),
                        ],
                        0, U,
                    ),
                    Term::el(NS_W, "rPrChange", C(66), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 127: CT_AltChunk
    Complex {
        attributes: &[
            Attr::optional(NS_R, "id", 386),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "altChunkPr", C(128), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 128: CT_AltChunkPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "matchSrc", C(1), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 129: CT_RubyAlign
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 105),
        ],
        content: Content::Empty,
    },
    // 130: CT_RubyPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "rubyAlign", C(129), 1, B(1)),
                    Term::el(NS_W, "hps", C(10), 1, B(1)),
                    Term::el(NS_W, "hpsRaise", C(10), 1, B(1)),
                    Term::el(NS_W, "hpsBaseText", C(10), 1, B(1)),
                    Term::el(NS_W, "lid", C(17), 1, B(1)),
                    Term::el(NS_W, "dirty", C(1), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 131: CT_RubyContent
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_W, "r", C(119), 1, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                            Term::el(NS_W, "permStart", C(117), 0, B(1)),
                            Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                    Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                    Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                    Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                    Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                    Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                    Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                    Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                    Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                    Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                    Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                    Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                    Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                    Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                    Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                    Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                ],
                                0, U,
                            ),
                            Term::el(NS_W, "ins", C(67), 0, B(1)),
                            Term::el(NS_W, "del", C(67), 0, B(1)),
                            Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                            Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                    Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                ],
                                0, U,
                            ),
                        ],
                        0, U,
                    ),
                ],
                0, U,
            )
        ),
    },
    // 132: CT_Ruby
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "rubyPr", C(130), 1, B(1)),
                    Term::el(NS_W, "rt", C(131), 1, B(1)),
                    Term::el(NS_W, "rubyBase", C(131), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 133: CT_Lock
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 106),
        ],
        content: Content::Empty,
    },
    // 134: CT_SdtListItem
    Complex {
        attributes: &[
            Attr::optional(NS_W, "displayText", 398),
            Attr::optional(NS_W, "value", 398),
        ],
        content: Content::Empty,
    },
    // 135: CT_SdtDateMappingType
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 107),
        ],
        content: Content::Empty,
    },
    // 136: CT_CalendarType
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 390),
        ],
        content: Content::Empty,
    },
    // 137: CT_SdtDate
    Complex {
        attributes: &[
            Attr::optional(NS_W, "fullDate", 36),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "dateFormat", C(13), 0, B(1)),
                    Term::el(NS_W, "lid", C(17), 0, B(1)),
                    Term::el(NS_W, "storeMappedDataAs", C(135), 0, B(1)),
                    Term::el(NS_W, "calendar", C(136), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 138: CT_SdtComboBox
    Complex {
        attributes: &[
            Attr::optional(NS_W, "lastValue", 398),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "listItem", C(134), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 139: CT_SdtDocPart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "docPartGallery", C(13), 0, B(1)),
                    Term::el(NS_W, "docPartCategory", C(13), 0, B(1)),
                    Term::el(NS_W, "docPartUnique", C(1), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 140: CT_SdtDropDownList
    Complex {
        attributes: &[
            Attr::optional(NS_W, "lastValue", 398),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "listItem", C(134), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 141: CT_Placeholder
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "docPart", C(13), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 142: CT_SdtText
    Complex {
        attributes: &[
            Attr::optional(NS_W, "multiLine", 396),
        ],
        content: Content::Empty,
    },
    // 143: CT_DataBinding
    Complex {
        attributes: &[
            Attr::optional(NS_W, "prefixMappings", 398),
            Attr::required(NS_W, "xpath", 398),
            Attr::required(NS_W, "storeItemID", 398),
        ],
        content: Content::Empty,
    },
    // 144: CT_SdtPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "rPr", C(121), 0, B(1)),
                    Term::el(NS_W, "alias", C(13), 0, B(1)),
                    Term::el(NS_W, "tag", C(13), 0, B(1)),
                    Term::el(NS_W, "id", C(4), 0, B(1)),
                    Term::el(NS_W, "lock", C(133), 0, B(1)),
                    Term::el(NS_W, "placeholder", C(141), 0, B(1)),
                    Term::el(NS_W, "temporary", C(1), 0, B(1)),
                    Term::el(NS_W, "showingPlcHdr", C(1), 0, B(1)),
                    Term::el(NS_W, "dataBinding", C(143), 0, B(1)),
                    Term::el(NS_W, "label", C(4), 0, B(1)),
                    Term::el(NS_W, "tabIndex", C(5), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_W, "equation", C(0), 1, B(1)),
                            Term::el(NS_W, "comboBox", C(138), 1, B(1)),
                            Term::el(NS_W, "date", C(137), 1, B(1)),
                            Term::el(NS_W, "docPartObj", C(139), 1, B(1)),
                            Term::el(NS_W, "docPartList", C(139), 1, B(1)),
                            Term::el(NS_W, "dropDownList", C(140), 1, B(1)),
                            Term::el(NS_W, "picture", C(0), 1, B(1)),
                            Term::el(NS_W, "richText", C(0), 1, B(1)),
                            Term::el(NS_W, "text", C(142), 1, B(1)),
                            Term::el(NS_W, "citation", C(0), 1, B(1)),
                            Term::el(NS_W, "group", C(0), 1, B(1)),
                            Term::el(NS_W, "bibliography", C(0), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 145: CT_SdtEndPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_W, "rPr", C(121), 0, B(1)),
                ],
                1, U,
            )
        ),
    },
    // 146: CT_DirContentRun
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 108),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_W, "customXml", C(157), 1, B(1)),
                            Term::el(NS_W, "smartTag", C(158), 1, B(1)),
                            Term::el(NS_W, "sdt", C(153), 1, B(1)),
                            Term::el(NS_W, "dir", C(146), 1, B(1)),
                            Term::el(NS_W, "bdo", C(147), 1, B(1)),
                            Term::el(NS_W, "r", C(119), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                    Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                    Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                    Term::el(NS_W, "ins", C(67), 0, B(1)),
                                    Term::el(NS_W, "del", C(67), 0, B(1)),
                                    Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                    Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                            Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                        ],
                        0, U,
                    ),
                    Term::el(NS_W, "fldSimple", C(83), 0, U),
                    Term::el(NS_W, "hyperlink", C(87), 1, B(1)),
                    Term::el(NS_W, "subDoc", C(77), 1, B(1)),
                ],
                0, U,
            )
        ),
    },
    // 147: CT_BdoContentRun
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 108),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_W, "customXml", C(157), 1, B(1)),
                            Term::el(NS_W, "smartTag", C(158), 1, B(1)),
                            Term::el(NS_W, "sdt", C(153), 1, B(1)),
                            Term::el(NS_W, "dir", C(146), 1, B(1)),
                            Term::el(NS_W, "bdo", C(147), 1, B(1)),
                            Term::el(NS_W, "r", C(119), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                    Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                    Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                    Term::el(NS_W, "ins", C(67), 0, B(1)),
                                    Term::el(NS_W, "del", C(67), 0, B(1)),
                                    Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                    Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                            Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                        ],
                        0, U,
                    ),
                    Term::el(NS_W, "fldSimple", C(83), 0, U),
                    Term::el(NS_W, "hyperlink", C(87), 1, B(1)),
                    Term::el(NS_W, "subDoc", C(77), 1, B(1)),
                ],
                0, U,
            )
        ),
    },
    // 148: CT_SdtContentRun
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_W, "customXml", C(157), 1, B(1)),
                            Term::el(NS_W, "smartTag", C(158), 1, B(1)),
                            Term::el(NS_W, "sdt", C(153), 1, B(1)),
                            Term::el(NS_W, "dir", C(146), 1, B(1)),
                            Term::el(NS_W, "bdo", C(147), 1, B(1)),
                            Term::el(NS_W, "r", C(119), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                    Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                    Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                    Term::el(NS_W, "ins", C(67), 0, B(1)),
                                    Term::el(NS_W, "del", C(67), 0, B(1)),
                                    Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                    Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                            Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                        ],
                        0, U,
                    ),
                    Term::el(NS_W, "fldSimple", C(83), 0, U),
                    Term::el(NS_W, "hyperlink", C(87), 1, B(1)),
                    Term::el(NS_W, "subDoc", C(77), 1, B(1)),
                ],
                0, U,
            )
        ),
    },
    // 149: CT_SdtContentBlock
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_W, "customXml", C(159), 1, B(1)),
                    Term::el(NS_W, "sdt", C(152), 1, B(1)),
                    Term::el(NS_W, "p", C(164), 0, U),
                    Term::el(NS_W, "tbl", C(192), 0, U),
                    Term::choice(
                        &[
                            Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                            Term::el(NS_W, "permStart", C(117), 0, B(1)),
                            Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                    Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                    Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                    Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                    Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                    Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                    Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                    Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                    Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                    Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                    Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                    Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                    Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                    Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                    Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                    Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                ],
                                0, U,
                            ),
                            Term::el(NS_W, "ins", C(67), 0, B(1)),
                            Term::el(NS_W, "del", C(67), 0, B(1)),
                            Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                            Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                    Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                ],
                                0, U,
                            ),
                        ],
                        0, U,
                    ),
                ],
                0, U,
            )
        ),
    },
    // 150: CT_SdtContentRow
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_W, "tr", C(182), 0, U),
                    Term::el(NS_W, "customXml", C(161), 1, B(1)),
                    Term::el(NS_W, "sdt", C(155), 1, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                            Term::el(NS_W, "permStart", C(117), 0, B(1)),
                            Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                    Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                    Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                    Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                    Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                    Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                    Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                    Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                    Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                    Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                    Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                    Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                    Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                    Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                    Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                    Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                ],
                                0, U,
                            ),
                            Term::el(NS_W, "ins", C(67), 0, B(1)),
                            Term::el(NS_W, "del", C(67), 0, B(1)),
                            Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                            Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                    Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                ],
                                0, U,
                            ),
                        ],
                        0, U,
                    ),
                ],
                0, U,
            )
        ),
    },
    // 151: CT_SdtContentCell
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_W, "tc", C(177), 0, U),
                    Term::el(NS_W, "customXml", C(162), 1, B(1)),
                    Term::el(NS_W, "sdt", C(154), 1, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                            Term::el(NS_W, "permStart", C(117), 0, B(1)),
                            Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                    Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                    Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                    Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                    Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                    Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                    Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                    Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                    Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                    Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                    Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                    Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                    Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                    Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                    Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                    Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                ],
                                0, U,
                            ),
                            Term::el(NS_W, "ins", C(67), 0, B(1)),
                            Term::el(NS_W, "del", C(67), 0, B(1)),
                            Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                            Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                    Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                ],
                                0, U,
                            ),
                        ],
                        0, U,
                    ),
                ],
                0, U,
            )
        ),
    },
    // 152: CT_SdtBlock
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "sdtPr", C(144), 0, B(1)),
                    Term::el(NS_W, "sdtEndPr", C(145), 0, B(1)),
                    Term::el(NS_W, "sdtContent", C(149), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 153: CT_SdtRun
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "sdtPr", C(144), 0, B(1)),
                    Term::el(NS_W, "sdtEndPr", C(145), 0, B(1)),
                    Term::el(NS_W, "sdtContent", C(148), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 154: CT_SdtCell
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "sdtPr", C(144), 0, B(1)),
                    Term::el(NS_W, "sdtEndPr", C(145), 0, B(1)),
                    Term::el(NS_W, "sdtContent", C(151), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 155: CT_SdtRow
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "sdtPr", C(144), 0, B(1)),
                    Term::el(NS_W, "sdtEndPr", C(145), 0, B(1)),
                    Term::el(NS_W, "sdtContent", C(150), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 156: CT_Attr
    Complex {
        attributes: &[
            Attr::optional(NS_W, "uri", 398),
            Attr::required(NS_W, "name", 398),
            Attr::required(NS_W, "val", 398),
        ],
        content: Content::Empty,
    },
    // 157: CT_CustomXmlRun
    Complex {
        attributes: &[
            Attr::optional(NS_W, "uri", 398),
            Attr::required(NS_W, "element", 399),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "customXmlPr", C(160), 0, B(1)),
                    Term::choice(
                        &[
                            Term::choice(
                                &[
                                    Term::el(NS_W, "customXml", C(157), 1, B(1)),
                                    Term::el(NS_W, "smartTag", C(158), 1, B(1)),
                                    Term::el(NS_W, "sdt", C(153), 1, B(1)),
                                    Term::el(NS_W, "dir", C(146), 1, B(1)),
                                    Term::el(NS_W, "bdo", C(147), 1, B(1)),
                                    Term::el(NS_W, "r", C(119), 1, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                            Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                            Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                                    Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                                    Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                                    Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                                    Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                                ],
                                                0, U,
                                            ),
                                            Term::el(NS_W, "ins", C(67), 0, B(1)),
                                            Term::el(NS_W, "del", C(67), 0, B(1)),
                                            Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                            Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                                    Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                                ],
                                                0, U,
                                            ),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                            Term::el(NS_W, "fldSimple", C(83), 0, U),
                            Term::el(NS_W, "hyperlink", C(87), 1, B(1)),
                            Term::el(NS_W, "subDoc", C(77), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 158: CT_SmartTagRun
    Complex {
        attributes: &[
            Attr::optional(NS_W, "uri", 398),
            Attr::required(NS_W, "element", 399),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "smartTagPr", C(163), 0, B(1)),
                    Term::choice(
                        &[
                            Term::choice(
                                &[
                                    Term::el(NS_W, "customXml", C(157), 1, B(1)),
                                    Term::el(NS_W, "smartTag", C(158), 1, B(1)),
                                    Term::el(NS_W, "sdt", C(153), 1, B(1)),
                                    Term::el(NS_W, "dir", C(146), 1, B(1)),
                                    Term::el(NS_W, "bdo", C(147), 1, B(1)),
                                    Term::el(NS_W, "r", C(119), 1, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                            Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                            Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                                    Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                                    Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                                    Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                                    Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                                ],
                                                0, U,
                                            ),
                                            Term::el(NS_W, "ins", C(67), 0, B(1)),
                                            Term::el(NS_W, "del", C(67), 0, B(1)),
                                            Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                            Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                                    Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                                ],
                                                0, U,
                                            ),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                            Term::el(NS_W, "fldSimple", C(83), 0, U),
                            Term::el(NS_W, "hyperlink", C(87), 1, B(1)),
                            Term::el(NS_W, "subDoc", C(77), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 159: CT_CustomXmlBlock
    Complex {
        attributes: &[
            Attr::optional(NS_W, "uri", 398),
            Attr::required(NS_W, "element", 399),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "customXmlPr", C(160), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_W, "customXml", C(159), 1, B(1)),
                            Term::el(NS_W, "sdt", C(152), 1, B(1)),
                            Term::el(NS_W, "p", C(164), 0, U),
                            Term::el(NS_W, "tbl", C(192), 0, U),
                            Term::choice(
                                &[
                                    Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                    Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                    Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                    Term::el(NS_W, "ins", C(67), 0, B(1)),
                                    Term::el(NS_W, "del", C(67), 0, B(1)),
                                    Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                    Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                            Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 160: CT_CustomXmlPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "placeholder", C(13), 0, B(1)),
                    Term::el(NS_W, "attr", C(156), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 161: CT_CustomXmlRow
    Complex {
        attributes: &[
            Attr::optional(NS_W, "uri", 398),
            Attr::required(NS_W, "element", 399),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "customXmlPr", C(160), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_W, "tr", C(182), 0, U),
                            Term::el(NS_W, "customXml", C(161), 1, B(1)),
                            Term::el(NS_W, "sdt", C(155), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                    Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                    Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                    Term::el(NS_W, "ins", C(67), 0, B(1)),
                                    Term::el(NS_W, "del", C(67), 0, B(1)),
                                    Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                    Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                            Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 162: CT_CustomXmlCell
    Complex {
        attributes: &[
            Attr::optional(NS_W, "uri", 398),
            Attr::required(NS_W, "element", 399),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "customXmlPr", C(160), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_W, "tc", C(177), 0, U),
                            Term::el(NS_W, "customXml", C(162), 1, B(1)),
                            Term::el(NS_W, "sdt", C(154), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                    Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                    Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                    Term::el(NS_W, "ins", C(67), 0, B(1)),
                                    Term::el(NS_W, "del", C(67), 0, B(1)),
                                    Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                    Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                            Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 163: CT_SmartTagPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "attr", C(156), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 164: CT_P
    Complex {
        attributes: &[
            Attr::optional(NS_W, "rsidRPr", 26),
            Attr::optional(NS_W, "rsidR", 26),
            Attr::optional(NS_W, "rsidDel", 26),
            Attr::optional(NS_W, "rsidP", 26),
            Attr::optional(NS_W, "rsidRDefault", 26),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "pPr", C(72), 0, B(1)),
                    Term::choice(
                        &[
                            Term::choice(
                                &[
                                    Term::el(NS_W, "customXml", C(157), 1, B(1)),
                                    Term::el(NS_W, "smartTag", C(158), 1, B(1)),
                                    Term::el(NS_W, "sdt", C(153), 1, B(1)),
                                    Term::el(NS_W, "dir", C(146), 1, B(1)),
                                    Term::el(NS_W, "bdo", C(147), 1, B(1)),
                                    Term::el(NS_W, "r", C(119), 1, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                            Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                            Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                                    Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                                    Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                                    Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                                    Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                                ],
                                                0, U,
                                            ),
                                            Term::el(NS_W, "ins", C(67), 0, B(1)),
                                            Term::el(NS_W, "del", C(67), 0, B(1)),
                                            Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                            Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                                    Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                                ],
                                                0, U,
                                            ),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                            Term::el(NS_W, "fldSimple", C(83), 0, U),
                            Term::el(NS_W, "hyperlink", C(87), 1, B(1)),
                            Term::el(NS_W, "subDoc", C(77), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 165: CT_Height
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 403),
            Attr::optional(NS_W, "hRule", 52),
        ],
        content: Content::Empty,
    },
    // 166: CT_TblWidth
    Complex {
        attributes: &[
            Attr::optional(NS_W, "w", 110),
            Attr::optional(NS_W, "type", 109),
        ],
        content: Content::Empty,
    },
    // 167: CT_TblGridCol
    Complex {
        attributes: &[
            Attr::optional(NS_W, "w", 403),
        ],
        content: Content::Empty,
    },
    // 168: CT_TblGridBase
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "gridCol", C(167), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 169: CT_TblGrid
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_W, "gridCol", C(167), 0, U),
                        ],
                        1, B(1),
                    ),
                    Term::seq(
                        &[
                            Term::el(NS_W, "tblGridChange", C(61), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 170: CT_TcBorders
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "top", C(21), 0, B(1)),
                    Term::el(NS_W, "start", C(21), 0, B(1)),
                    Term::el(NS_W, "left", C(21), 0, B(1)),
                    Term::el(NS_W, "bottom", C(21), 0, B(1)),
                    Term::el(NS_W, "end", C(21), 0, B(1)),
                    Term::el(NS_W, "right", C(21), 0, B(1)),
                    Term::el(NS_W, "insideH", C(21), 0, B(1)),
                    Term::el(NS_W, "insideV", C(21), 0, B(1)),
                    Term::el(NS_W, "tl2br", C(21), 0, B(1)),
                    Term::el(NS_W, "tr2bl", C(21), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 171: CT_TcMar
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "top", C(166), 0, B(1)),
                    Term::el(NS_W, "start", C(166), 0, B(1)),
                    Term::el(NS_W, "left", C(166), 0, B(1)),
                    Term::el(NS_W, "bottom", C(166), 0, B(1)),
                    Term::el(NS_W, "end", C(166), 0, B(1)),
                    Term::el(NS_W, "right", C(166), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 172: CT_VMerge
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 111),
        ],
        content: Content::Empty,
    },
    // 173: CT_HMerge
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 111),
        ],
        content: Content::Empty,
    },
    // 174: CT_TcPrBase
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "cnfStyle", C(178), 0, B(1)),
                    Term::el(NS_W, "tcW", C(166), 0, B(1)),
                    Term::el(NS_W, "gridSpan", C(4), 0, B(1)),
                    Term::el(NS_W, "hMerge", C(173), 0, B(1)),
                    Term::el(NS_W, "vMerge", C(172), 0, B(1)),
                    Term::el(NS_W, "tcBorders", C(170), 0, B(1)),
                    Term::el(NS_W, "shd", C(22), 0, B(1)),
                    Term::el(NS_W, "noWrap", C(1), 0, B(1)),
                    Term::el(NS_W, "tcMar", C(171), 0, B(1)),
                    Term::el(NS_W, "textDirection", C(46), 0, B(1)),
                    Term::el(NS_W, "tcFitText", C(1), 0, B(1)),
                    Term::el(NS_W, "vAlign", C(106), 0, B(1)),
                    Term::el(NS_W, "hideMark", C(1), 0, B(1)),
                    Term::el(NS_W, "headers", C(179), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 175: CT_TcPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::seq(
                                &[
                                    Term::el(NS_W, "cnfStyle", C(178), 0, B(1)),
                                    Term::el(NS_W, "tcW", C(166), 0, B(1)),
                                    Term::el(NS_W, "gridSpan", C(4), 0, B(1)),
                                    Term::el(NS_W, "hMerge", C(173), 0, B(1)),
                                    Term::el(NS_W, "vMerge", C(172), 0, B(1)),
                                    Term::el(NS_W, "tcBorders", C(170), 0, B(1)),
                                    Term::el(NS_W, "shd", C(22), 0, B(1)),
                                    Term::el(NS_W, "noWrap", C(1), 0, B(1)),
                                    Term::el(NS_W, "tcMar", C(171), 0, B(1)),
                                    Term::el(NS_W, "textDirection", C(46), 0, B(1)),
                                    Term::el(NS_W, "tcFitText", C(1), 0, B(1)),
                                    Term::el(NS_W, "vAlign", C(106), 0, B(1)),
                                    Term::el(NS_W, "hideMark", C(1), 0, B(1)),
                                    Term::el(NS_W, "headers", C(179), 0, B(1)),
                                ],
                                1, B(1),
                            ),
                            Term::seq(
                                &[
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "cellIns", C(49), 0, B(1)),
                                            Term::el(NS_W, "cellDel", C(49), 0, B(1)),
                                            Term::el(NS_W, "cellMerge", C(50), 0, B(1)),
                                        ],
                                        0, B(1),
                                    ),
                                ],
                                1, B(1),
                            ),
                        ],
                        1, B(1),
                    ),
                    Term::seq(
                        &[
                            Term::el(NS_W, "tcPrChange", C(59), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 176: CT_TcPrInner
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_W, "cnfStyle", C(178), 0, B(1)),
                            Term::el(NS_W, "tcW", C(166), 0, B(1)),
                            Term::el(NS_W, "gridSpan", C(4), 0, B(1)),
                            Term::el(NS_W, "hMerge", C(173), 0, B(1)),
                            Term::el(NS_W, "vMerge", C(172), 0, B(1)),
                            Term::el(NS_W, "tcBorders", C(170), 0, B(1)),
                            Term::el(NS_W, "shd", C(22), 0, B(1)),
                            Term::el(NS_W, "noWrap", C(1), 0, B(1)),
                            Term::el(NS_W, "tcMar", C(171), 0, B(1)),
                            Term::el(NS_W, "textDirection", C(46), 0, B(1)),
                            Term::el(NS_W, "tcFitText", C(1), 0, B(1)),
                            Term::el(NS_W, "vAlign", C(106), 0, B(1)),
                            Term::el(NS_W, "hideMark", C(1), 0, B(1)),
                            Term::el(NS_W, "headers", C(179), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::seq(
                        &[
                            Term::choice(
                                &[
                                    Term::el(NS_W, "cellIns", C(49), 0, B(1)),
                                    Term::el(NS_W, "cellDel", C(49), 0, B(1)),
                                    Term::el(NS_W, "cellMerge", C(50), 0, B(1)),
                                ],
                                0, B(1),
                            ),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 177: CT_Tc
    Complex {
        attributes: &[
            Attr::optional(NS_W, "id", 398),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "tcPr", C(175), 0, B(1)),
                    Term::choice(
                        &[
                            Term::choice(
                                &[
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "customXml", C(159), 1, B(1)),
                                            Term::el(NS_W, "sdt", C(152), 1, B(1)),
                                            Term::el(NS_W, "p", C(164), 0, U),
                                            Term::el(NS_W, "tbl", C(192), 0, U),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                                    Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                                    Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                                    Term::choice(
                                                        &[
                                                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                                        ],
                                                        0, U,
                                                    ),
                                                    Term::el(NS_W, "ins", C(67), 0, B(1)),
                                                    Term::el(NS_W, "del", C(67), 0, B(1)),
                                                    Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                                    Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                                    Term::choice(
                                                        &[
                                                            Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                                            Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                                        ],
                                                        0, U,
                                                    ),
                                                ],
                                                0, U,
                                            ),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                            Term::el(NS_W, "altChunk", C(127), 0, U),
                        ],
                        1, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 178: CT_Cnf
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 112),
            Attr::optional(NS_W, "firstRow", 396),
            Attr::optional(NS_W, "lastRow", 396),
            Attr::optional(NS_W, "firstColumn", 396),
            Attr::optional(NS_W, "lastColumn", 396),
            Attr::optional(NS_W, "oddVBand", 396),
            Attr::optional(NS_W, "evenVBand", 396),
            Attr::optional(NS_W, "oddHBand", 396),
            Attr::optional(NS_W, "evenHBand", 396),
            Attr::optional(NS_W, "firstRowFirstColumn", 396),
            Attr::optional(NS_W, "firstRowLastColumn", 396),
            Attr::optional(NS_W, "lastRowFirstColumn", 396),
            Attr::optional(NS_W, "lastRowLastColumn", 396),
        ],
        content: Content::Empty,
    },
    // 179: CT_Headers
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "header", C(13), 1, B(1)),
                ],
                0, U,
            )
        ),
    },
    // 180: CT_TrPrBase
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_W, "cnfStyle", C(178), 0, B(1)),
                    Term::el(NS_W, "divId", C(4), 0, B(1)),
                    Term::el(NS_W, "gridBefore", C(4), 0, B(1)),
                    Term::el(NS_W, "gridAfter", C(4), 0, B(1)),
                    Term::el(NS_W, "wBefore", C(166), 0, B(1)),
                    Term::el(NS_W, "wAfter", C(166), 0, B(1)),
                    Term::el(NS_W, "cantSplit", C(1), 0, B(1)),
                    Term::el(NS_W, "trHeight", C(165), 0, B(1)),
                    Term::el(NS_W, "tblHeader", C(1), 0, B(1)),
                    Term::el(NS_W, "tblCellSpacing", C(166), 0, B(1)),
                    Term::el(NS_W, "jc", C(33), 0, B(1)),
                    Term::el(NS_W, "hidden", C(1), 0, B(1)),
                ],
                1, U,
            )
        ),
    },
    // 181: CT_TrPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_W, "cnfStyle", C(178), 0, B(1)),
                            Term::el(NS_W, "divId", C(4), 0, B(1)),
                            Term::el(NS_W, "gridBefore", C(4), 0, B(1)),
                            Term::el(NS_W, "gridAfter", C(4), 0, B(1)),
                            Term::el(NS_W, "wBefore", C(166), 0, B(1)),
                            Term::el(NS_W, "wAfter", C(166), 0, B(1)),
                            Term::el(NS_W, "cantSplit", C(1), 0, B(1)),
                            Term::el(NS_W, "trHeight", C(165), 0, B(1)),
                            Term::el(NS_W, "tblHeader", C(1), 0, B(1)),
                            Term::el(NS_W, "tblCellSpacing", C(166), 0, B(1)),
                            Term::el(NS_W, "jc", C(33), 0, B(1)),
                            Term::el(NS_W, "hidden", C(1), 0, B(1)),
                        ],
                        1, U,
                    ),
                    Term::seq(
                        &[
                            Term::el(NS_W, "ins", C(49), 0, B(1)),
                            Term::el(NS_W, "del", C(49), 0, B(1)),
                            Term::el(NS_W, "trPrChange", C(60), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 182: CT_Row
    Complex {
        attributes: &[
            Attr::optional(NS_W, "rsidRPr", 26),
            Attr::optional(NS_W, "rsidR", 26),
            Attr::optional(NS_W, "rsidDel", 26),
            Attr::optional(NS_W, "rsidTr", 26),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "tblPrEx", C(191), 0, B(1)),
                    Term::el(NS_W, "trPr", C(181), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_W, "tc", C(177), 0, U),
                            Term::el(NS_W, "customXml", C(162), 1, B(1)),
                            Term::el(NS_W, "sdt", C(154), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                    Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                    Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                    Term::el(NS_W, "ins", C(67), 0, B(1)),
                                    Term::el(NS_W, "del", C(67), 0, B(1)),
                                    Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                    Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                            Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 183: CT_TblLayoutType
    Complex {
        attributes: &[
            Attr::optional(NS_W, "type", 113),
        ],
        content: Content::Empty,
    },
    // 184: CT_TblOverlap
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 114),
        ],
        content: Content::Empty,
    },
    // 185: CT_TblPPr
    Complex {
        attributes: &[
            Attr::optional(NS_W, "leftFromText", 403),
            Attr::optional(NS_W, "rightFromText", 403),
            Attr::optional(NS_W, "topFromText", 403),
            Attr::optional(NS_W, "bottomFromText", 403),
            Attr::optional(NS_W, "vertAnchor", 54),
            Attr::optional(NS_W, "horzAnchor", 55),
            Attr::optional(NS_W, "tblpXSpec", 406),
            Attr::optional(NS_W, "tblpX", 32),
            Attr::optional(NS_W, "tblpYSpec", 407),
            Attr::optional(NS_W, "tblpY", 32),
        ],
        content: Content::Empty,
    },
    // 186: CT_TblCellMar
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "top", C(166), 0, B(1)),
                    Term::el(NS_W, "start", C(166), 0, B(1)),
                    Term::el(NS_W, "left", C(166), 0, B(1)),
                    Term::el(NS_W, "bottom", C(166), 0, B(1)),
                    Term::el(NS_W, "end", C(166), 0, B(1)),
                    Term::el(NS_W, "right", C(166), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 187: CT_TblBorders
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "top", C(21), 0, B(1)),
                    Term::el(NS_W, "start", C(21), 0, B(1)),
                    Term::el(NS_W, "left", C(21), 0, B(1)),
                    Term::el(NS_W, "bottom", C(21), 0, B(1)),
                    Term::el(NS_W, "end", C(21), 0, B(1)),
                    Term::el(NS_W, "right", C(21), 0, B(1)),
                    Term::el(NS_W, "insideH", C(21), 0, B(1)),
                    Term::el(NS_W, "insideV", C(21), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 188: CT_TblPrBase
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "tblStyle", C(13), 0, B(1)),
                    Term::el(NS_W, "tblpPr", C(185), 0, B(1)),
                    Term::el(NS_W, "tblOverlap", C(184), 0, B(1)),
                    Term::el(NS_W, "bidiVisual", C(1), 0, B(1)),
                    Term::el(NS_W, "tblStyleRowBandSize", C(4), 0, B(1)),
                    Term::el(NS_W, "tblStyleColBandSize", C(4), 0, B(1)),
                    Term::el(NS_W, "tblW", C(166), 0, B(1)),
                    Term::el(NS_W, "jc", C(33), 0, B(1)),
                    Term::el(NS_W, "tblCellSpacing", C(166), 0, B(1)),
                    Term::el(NS_W, "tblInd", C(166), 0, B(1)),
                    Term::el(NS_W, "tblBorders", C(187), 0, B(1)),
                    Term::el(NS_W, "shd", C(22), 0, B(1)),
                    Term::el(NS_W, "tblLayout", C(183), 0, B(1)),
                    Term::el(NS_W, "tblCellMar", C(186), 0, B(1)),
                    Term::el(NS_W, "tblLook", C(193), 0, B(1)),
                    Term::el(NS_W, "tblCaption", C(13), 0, B(1)),
                    Term::el(NS_W, "tblDescription", C(13), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 189: CT_TblPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_W, "tblStyle", C(13), 0, B(1)),
                            Term::el(NS_W, "tblpPr", C(185), 0, B(1)),
                            Term::el(NS_W, "tblOverlap", C(184), 0, B(1)),
                            Term::el(NS_W, "bidiVisual", C(1), 0, B(1)),
                            Term::el(NS_W, "tblStyleRowBandSize", C(4), 0, B(1)),
                            Term::el(NS_W, "tblStyleColBandSize", C(4), 0, B(1)),
                            Term::el(NS_W, "tblW", C(166), 0, B(1)),
                            Term::el(NS_W, "jc", C(33), 0, B(1)),
                            Term::el(NS_W, "tblCellSpacing", C(166), 0, B(1)),
                            Term::el(NS_W, "tblInd", C(166), 0, B(1)),
                            Term::el(NS_W, "tblBorders", C(187), 0, B(1)),
                            Term::el(NS_W, "shd", C(22), 0, B(1)),
                            Term::el(NS_W, "tblLayout", C(183), 0, B(1)),
                            Term::el(NS_W, "tblCellMar", C(186), 0, B(1)),
                            Term::el(NS_W, "tblLook", C(193), 0, B(1)),
                            Term::el(NS_W, "tblCaption", C(13), 0, B(1)),
                            Term::el(NS_W, "tblDescription", C(13), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::seq(
                        &[
                            Term::el(NS_W, "tblPrChange", C(62), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 190: CT_TblPrExBase
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "tblW", C(166), 0, B(1)),
                    Term::el(NS_W, "jc", C(33), 0, B(1)),
                    Term::el(NS_W, "tblCellSpacing", C(166), 0, B(1)),
                    Term::el(NS_W, "tblInd", C(166), 0, B(1)),
                    Term::el(NS_W, "tblBorders", C(187), 0, B(1)),
                    Term::el(NS_W, "shd", C(22), 0, B(1)),
                    Term::el(NS_W, "tblLayout", C(183), 0, B(1)),
                    Term::el(NS_W, "tblCellMar", C(186), 0, B(1)),
                    Term::el(NS_W, "tblLook", C(193), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 191: CT_TblPrEx
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_W, "tblW", C(166), 0, B(1)),
                            Term::el(NS_W, "jc", C(33), 0, B(1)),
                            Term::el(NS_W, "tblCellSpacing", C(166), 0, B(1)),
                            Term::el(NS_W, "tblInd", C(166), 0, B(1)),
                            Term::el(NS_W, "tblBorders", C(187), 0, B(1)),
                            Term::el(NS_W, "shd", C(22), 0, B(1)),
                            Term::el(NS_W, "tblLayout", C(183), 0, B(1)),
                            Term::el(NS_W, "tblCellMar", C(186), 0, B(1)),
                            Term::el(NS_W, "tblLook", C(193), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::seq(
                        &[
                            Term::el(NS_W, "tblPrExChange", C(58), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 192: CT_Tbl
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                        ],
                        0, U,
                    ),
                    Term::el(NS_W, "tblPr", C(189), 1, B(1)),
                    Term::el(NS_W, "tblGrid", C(169), 1, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_W, "tr", C(182), 0, U),
                            Term::el(NS_W, "customXml", C(161), 1, B(1)),
                            Term::el(NS_W, "sdt", C(155), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                    Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                    Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                    Term::el(NS_W, "ins", C(67), 0, B(1)),
                                    Term::el(NS_W, "del", C(67), 0, B(1)),
                                    Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                    Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                    Term::choice(
                                        &[
                                            Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                            Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 193: CT_TblLook
    Complex {
        attributes: &[
            Attr::optional(NS_W, "firstRow", 396),
            Attr::optional(NS_W, "lastRow", 396),
            Attr::optional(NS_W, "firstColumn", 396),
            Attr::optional(NS_W, "lastColumn", 396),
            Attr::optional(NS_W, "noHBand", 396),
            Attr::optional(NS_W, "noVBand", 396),
            Attr::optional(NS_W, "val", 27),
        ],
        content: Content::Empty,
    },
    // 194: CT_FtnPos
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 115),
        ],
        content: Content::Empty,
    },
    // 195: CT_EdnPos
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 116),
        ],
        content: Content::Empty,
    },
    // 196: CT_NumFmt
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 85),
            Attr::optional(NS_W, "format", 398),
        ],
        content: Content::Empty,
    },
    // 197: CT_NumRestart
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 117),
        ],
        content: Content::Empty,
    },
    // 198: CT_FtnEdnRef
    Complex {
        attributes: &[
            Attr::optional(NS_W, "customMarkFollows", 396),
            Attr::required(NS_W, "id", 31),
        ],
        content: Content::Empty,
    },
    // 199: CT_FtnEdnSepRef
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
        ],
        content: Content::Empty,
    },
    // 200: CT_FtnEdn
    Complex {
        attributes: &[
            Attr::optional(NS_W, "type", 95),
            Attr::required(NS_W, "id", 31),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::choice(
                                &[
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "customXml", C(159), 1, B(1)),
                                            Term::el(NS_W, "sdt", C(152), 1, B(1)),
                                            Term::el(NS_W, "p", C(164), 0, U),
                                            Term::el(NS_W, "tbl", C(192), 0, U),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                                    Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                                    Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                                    Term::choice(
                                                        &[
                                                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                                        ],
                                                        0, U,
                                                    ),
                                                    Term::el(NS_W, "ins", C(67), 0, B(1)),
                                                    Term::el(NS_W, "del", C(67), 0, B(1)),
                                                    Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                                    Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                                    Term::choice(
                                                        &[
                                                            Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                                            Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                                        ],
                                                        0, U,
                                                    ),
                                                ],
                                                0, U,
                                            ),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                            Term::el(NS_W, "altChunk", C(127), 0, U),
                        ],
                        1, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 201: CT_FtnProps
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "pos", C(194), 0, B(1)),
                    Term::el(NS_W, "numFmt", C(196), 0, B(1)),
                    Term::seq(
                        &[
                            Term::el(NS_W, "numStart", C(4), 0, B(1)),
                            Term::el(NS_W, "numRestart", C(197), 0, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 202: CT_EdnProps
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "pos", C(195), 0, B(1)),
                    Term::el(NS_W, "numFmt", C(196), 0, B(1)),
                    Term::seq(
                        &[
                            Term::el(NS_W, "numStart", C(4), 0, B(1)),
                            Term::el(NS_W, "numRestart", C(197), 0, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 203: CT_FtnDocProps
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_W, "pos", C(194), 0, B(1)),
                            Term::el(NS_W, "numFmt", C(196), 0, B(1)),
                            Term::seq(
                                &[
                                    Term::el(NS_W, "numStart", C(4), 0, B(1)),
                                    Term::el(NS_W, "numRestart", C(197), 0, B(1)),
                                ],
                                0, B(1),
                            ),
                        ],
                        1, B(1),
                    ),
                    Term::seq(
                        &[
                            Term::el(NS_W, "footnote", C(199), 0, B(3)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 204: CT_EdnDocProps
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_W, "pos", C(195), 0, B(1)),
                            Term::el(NS_W, "numFmt", C(196), 0, B(1)),
                            Term::seq(
                                &[
                                    Term::el(NS_W, "numStart", C(4), 0, B(1)),
                                    Term::el(NS_W, "numRestart", C(197), 0, B(1)),
                                ],
                                0, B(1),
                            ),
                        ],
                        1, B(1),
                    ),
                    Term::seq(
                        &[
                            Term::el(NS_W, "endnote", C(199), 0, B(3)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 205: CT_RecipientData
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "active", C(1), 0, B(1)),
                    Term::el(NS_W, "column", C(4), 1, B(1)),
                    Term::el(NS_W, "uniqueTag", C(206), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 206: CT_Base64Binary
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 23),
        ],
        content: Content::Empty,
    },
    // 207: CT_Recipients
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "recipientData", C(205), 1, U),
                ],
                1, B(1),
            )
        ),
    },
    // 208: CT_OdsoFieldMapData
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "type", C(43), 0, B(1)),
                    Term::el(NS_W, "name", C(13), 0, B(1)),
                    Term::el(NS_W, "mappedName", C(13), 0, B(1)),
                    Term::el(NS_W, "column", C(4), 0, B(1)),
                    Term::el(NS_W, "lid", C(17), 0, B(1)),
                    Term::el(NS_W, "dynamicAddress", C(1), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 209: CT_MailMergeSourceType
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 118),
        ],
        content: Content::Empty,
    },
    // 210: CT_Odso
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "udl", C(13), 0, B(1)),
                    Term::el(NS_W, "table", C(13), 0, B(1)),
                    Term::el(NS_W, "src", C(77), 0, B(1)),
                    Term::el(NS_W, "colDelim", C(4), 0, B(1)),
                    Term::el(NS_W, "type", C(209), 0, B(1)),
                    Term::el(NS_W, "fHdr", C(1), 0, B(1)),
                    Term::el(NS_W, "fieldMapData", C(208), 0, U),
                    Term::el(NS_W, "recipientData", C(77), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 211: CT_MailMerge
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "mainDocumentType", C(40), 1, B(1)),
                    Term::el(NS_W, "linkToQuery", C(1), 0, B(1)),
                    Term::el(NS_W, "dataType", C(41), 1, B(1)),
                    Term::el(NS_W, "connectString", C(13), 0, B(1)),
                    Term::el(NS_W, "query", C(13), 0, B(1)),
                    Term::el(NS_W, "dataSource", C(77), 0, B(1)),
                    Term::el(NS_W, "headerSource", C(77), 0, B(1)),
                    Term::el(NS_W, "doNotSuppressBlankLines", C(1), 0, B(1)),
                    Term::el(NS_W, "destination", C(42), 0, B(1)),
                    Term::el(NS_W, "addressFieldName", C(13), 0, B(1)),
                    Term::el(NS_W, "mailSubject", C(13), 0, B(1)),
                    Term::el(NS_W, "mailAsAttachment", C(1), 0, B(1)),
                    Term::el(NS_W, "viewMergedData", C(1), 0, B(1)),
                    Term::el(NS_W, "activeRecord", C(4), 0, B(1)),
                    Term::el(NS_W, "checkErrors", C(4), 0, B(1)),
                    Term::el(NS_W, "odso", C(210), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 212: CT_TargetScreenSz
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 119),
        ],
        content: Content::Empty,
    },
    // 213: CT_Compat
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "useSingleBorderforContiguousCells", C(1), 0, B(1)),
                    Term::el(NS_W, "wpJustification", C(1), 0, B(1)),
                    Term::el(NS_W, "noTabHangInd", C(1), 0, B(1)),
                    Term::el(NS_W, "noLeading", C(1), 0, B(1)),
                    Term::el(NS_W, "spaceForUL", C(1), 0, B(1)),
                    Term::el(NS_W, "noColumnBalance", C(1), 0, B(1)),
                    Term::el(NS_W, "balanceSingleByteDoubleByteWidth", C(1), 0, B(1)),
                    Term::el(NS_W, "noExtraLineSpacing", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotLeaveBackslashAlone", C(1), 0, B(1)),
                    Term::el(NS_W, "ulTrailSpace", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotExpandShiftReturn", C(1), 0, B(1)),
                    Term::el(NS_W, "spacingInWholePoints", C(1), 0, B(1)),
                    Term::el(NS_W, "lineWrapLikeWord6", C(1), 0, B(1)),
                    Term::el(NS_W, "printBodyTextBeforeHeader", C(1), 0, B(1)),
                    Term::el(NS_W, "printColBlack", C(1), 0, B(1)),
                    Term::el(NS_W, "wpSpaceWidth", C(1), 0, B(1)),
                    Term::el(NS_W, "showBreaksInFrames", C(1), 0, B(1)),
                    Term::el(NS_W, "subFontBySize", C(1), 0, B(1)),
                    Term::el(NS_W, "suppressBottomSpacing", C(1), 0, B(1)),
                    Term::el(NS_W, "suppressTopSpacing", C(1), 0, B(1)),
                    Term::el(NS_W, "suppressSpacingAtTopOfPage", C(1), 0, B(1)),
                    Term::el(NS_W, "suppressTopSpacingWP", C(1), 0, B(1)),
                    Term::el(NS_W, "suppressSpBfAfterPgBrk", C(1), 0, B(1)),
                    Term::el(NS_W, "swapBordersFacingPages", C(1), 0, B(1)),
                    Term::el(NS_W, "convMailMergeEsc", C(1), 0, B(1)),
                    Term::el(NS_W, "truncateFontHeightsLikeWP6", C(1), 0, B(1)),
                    Term::el(NS_W, "mwSmallCaps", C(1), 0, B(1)),
                    Term::el(NS_W, "usePrinterMetrics", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotSuppressParagraphBorders", C(1), 0, B(1)),
                    Term::el(NS_W, "wrapTrailSpaces", C(1), 0, B(1)),
                    Term::el(NS_W, "footnoteLayoutLikeWW8", C(1), 0, B(1)),
                    Term::el(NS_W, "shapeLayoutLikeWW8", C(1), 0, B(1)),
                    Term::el(NS_W, "alignTablesRowByRow", C(1), 0, B(1)),
                    Term::el(NS_W, "forgetLastTabAlignment", C(1), 0, B(1)),
                    Term::el(NS_W, "adjustLineHeightInTable", C(1), 0, B(1)),
                    Term::el(NS_W, "autoSpaceLikeWord95", C(1), 0, B(1)),
                    Term::el(NS_W, "noSpaceRaiseLower", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotUseHTMLParagraphAutoSpacing", C(1), 0, B(1)),
                    Term::el(NS_W, "layoutRawTableWidth", C(1), 0, B(1)),
                    Term::el(NS_W, "layoutTableRowsApart", C(1), 0, B(1)),
                    Term::el(NS_W, "useWord97LineBreakRules", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotBreakWrappedTables", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotSnapToGridInCell", C(1), 0, B(1)),
                    Term::el(NS_W, "selectFldWithFirstOrLastChar", C(1), 0, B(1)),
                    Term::el(NS_W, "applyBreakingRules", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotWrapTextWithPunct", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotUseEastAsianBreakRules", C(1), 0, B(1)),
                    Term::el(NS_W, "useWord2002TableStyleRules", C(1), 0, B(1)),
                    Term::el(NS_W, "growAutofit", C(1), 0, B(1)),
                    Term::el(NS_W, "useFELayout", C(1), 0, B(1)),
                    Term::el(NS_W, "useNormalStyleForList", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotUseIndentAsNumberingTabStop", C(1), 0, B(1)),
                    Term::el(NS_W, "useAltKinsokuLineBreakRules", C(1), 0, B(1)),
                    Term::el(NS_W, "allowSpaceOfSameStyleInTable", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotSuppressIndentation", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotAutofitConstrainedTables", C(1), 0, B(1)),
                    Term::el(NS_W, "autofitToFirstFixedWidthCell", C(1), 0, B(1)),
                    Term::el(NS_W, "underlineTabInNumList", C(1), 0, B(1)),
                    Term::el(NS_W, "displayHangulFixedWidth", C(1), 0, B(1)),
                    Term::el(NS_W, "splitPgBreakAndParaMark", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotVertAlignCellWithSp", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotBreakConstrainedForcedTable", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotVertAlignInTxbx", C(1), 0, B(1)),
                    Term::el(NS_W, "useAnsiKerningPairs", C(1), 0, B(1)),
                    Term::el(NS_W, "cachedColBalance", C(1), 0, B(1)),
                    Term::el(NS_W, "compatSetting", C(214), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 214: CT_CompatSetting
    Complex {
        attributes: &[
            Attr::optional(NS_W, "name", 398),
            Attr::optional(NS_W, "uri", 398),
            Attr::optional(NS_W, "val", 398),
        ],
        content: Content::Empty,
    },
    // 215: CT_DocVar
    Complex {
        attributes: &[
            Attr::required(NS_W, "name", 398),
            Attr::required(NS_W, "val", 398),
        ],
        content: Content::Empty,
    },
    // 216: CT_DocVars
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "docVar", C(215), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 217: CT_DocRsids
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "rsidRoot", C(2), 0, B(1)),
                    Term::el(NS_W, "rsid", C(2), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 218: CT_CharacterSpacing
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 120),
        ],
        content: Content::Empty,
    },
    // 219: CT_SaveThroughXslt
    Complex {
        attributes: &[
            Attr::optional(NS_R, "id", 386),
            Attr::optional(NS_W, "solutionID", 398),
        ],
        content: Content::Empty,
    },
    // 220: CT_RPrDefault
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "rPr", C(121), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 221: CT_PPrDefault
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "pPr", C(74), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 222: CT_DocDefaults
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "rPrDefault", C(220), 0, B(1)),
                    Term::el(NS_W, "pPrDefault", C(221), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 223: CT_ColorSchemeMapping
    Complex {
        attributes: &[
            Attr::optional(NS_W, "bg1", 121),
            Attr::optional(NS_W, "t1", 121),
            Attr::optional(NS_W, "bg2", 121),
            Attr::optional(NS_W, "t2", 121),
            Attr::optional(NS_W, "accent1", 121),
            Attr::optional(NS_W, "accent2", 121),
            Attr::optional(NS_W, "accent3", 121),
            Attr::optional(NS_W, "accent4", 121),
            Attr::optional(NS_W, "accent5", 121),
            Attr::optional(NS_W, "accent6", 121),
            Attr::optional(NS_W, "hyperlink", 121),
            Attr::optional(NS_W, "followedHyperlink", 121),
        ],
        content: Content::Empty,
    },
    // 224: CT_ReadingModeInkLockDown
    Complex {
        attributes: &[
            Attr::required(NS_W, "actualPg", 396),
            Attr::required(NS_W, "w", 33),
            Attr::required(NS_W, "h", 33),
            Attr::required(NS_W, "fontSz", 29),
        ],
        content: Content::Empty,
    },
    // 225: CT_WriteProtection
    Complex {
        attributes: &[
            Attr::optional(NS_W, "recommended", 396),
            Attr::optional(NS_W, "algorithmName", 398),
            Attr::optional(NS_W, "hashValue", 23),
            Attr::optional(NS_W, "saltValue", 23),
            Attr::optional(NS_W, "spinCount", 31),
            Attr::optional(NS_W, "cryptProviderType", 392),
            Attr::optional(NS_W, "cryptAlgorithmClass", 391),
            Attr::optional(NS_W, "cryptAlgorithmType", 393),
            Attr::optional(NS_W, "cryptAlgorithmSid", 31),
            Attr::optional(NS_W, "cryptSpinCount", 31),
            Attr::optional(NS_W, "cryptProvider", 398),
            Attr::optional(NS_W, "algIdExt", 26),
            Attr::optional(NS_W, "algIdExtSource", 398),
            Attr::optional(NS_W, "cryptProviderTypeExt", 26),
            Attr::optional(NS_W, "cryptProviderTypeExtSource", 398),
            Attr::optional(NS_W, "hash", 23),
            Attr::optional(NS_W, "salt", 23),
        ],
        content: Content::Empty,
    },
    // 226: CT_Settings
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "writeProtection", C(225), 0, B(1)),
                    Term::el(NS_W, "view", C(34), 0, B(1)),
                    Term::el(NS_W, "zoom", C(35), 0, B(1)),
                    Term::el(NS_W, "removePersonalInformation", C(1), 0, B(1)),
                    Term::el(NS_W, "removeDateAndTime", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotDisplayPageBoundaries", C(1), 0, B(1)),
                    Term::el(NS_W, "displayBackgroundShape", C(1), 0, B(1)),
                    Term::el(NS_W, "printPostScriptOverText", C(1), 0, B(1)),
                    Term::el(NS_W, "printFractionalCharacterWidth", C(1), 0, B(1)),
                    Term::el(NS_W, "printFormsData", C(1), 0, B(1)),
                    Term::el(NS_W, "embedTrueTypeFonts", C(1), 0, B(1)),
                    Term::el(NS_W, "embedSystemFonts", C(1), 0, B(1)),
                    Term::el(NS_W, "saveSubsetFonts", C(1), 0, B(1)),
                    Term::el(NS_W, "saveFormsData", C(1), 0, B(1)),
                    Term::el(NS_W, "mirrorMargins", C(1), 0, B(1)),
                    Term::el(NS_W, "alignBordersAndEdges", C(1), 0, B(1)),
                    Term::el(NS_W, "bordersDoNotSurroundHeader", C(1), 0, B(1)),
                    Term::el(NS_W, "bordersDoNotSurroundFooter", C(1), 0, B(1)),
                    Term::el(NS_W, "gutterAtTop", C(1), 0, B(1)),
                    Term::el(NS_W, "hideSpellingErrors", C(1), 0, B(1)),
                    Term::el(NS_W, "hideGrammaticalErrors", C(1), 0, B(1)),
                    Term::el(NS_W, "activeWritingStyle", C(36), 0, U),
                    Term::el(NS_W, "proofState", C(37), 0, B(1)),
                    Term::el(NS_W, "formsDesign", C(1), 0, B(1)),
                    Term::el(NS_W, "attachedTemplate", C(77), 0, B(1)),
                    Term::el(NS_W, "linkStyles", C(1), 0, B(1)),
                    Term::el(NS_W, "stylePaneFormatFilter", C(228), 0, B(1)),
                    Term::el(NS_W, "stylePaneSortMethod", C(227), 0, B(1)),
                    Term::el(NS_W, "documentType", C(38), 0, B(1)),
                    Term::el(NS_W, "mailMerge", C(211), 0, B(1)),
                    Term::el(NS_W, "revisionView", C(44), 0, B(1)),
                    Term::el(NS_W, "trackRevisions", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotTrackMoves", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotTrackFormatting", C(1), 0, B(1)),
                    Term::el(NS_W, "documentProtection", C(39), 0, B(1)),
                    Term::el(NS_W, "autoFormatOverride", C(1), 0, B(1)),
                    Term::el(NS_W, "styleLockTheme", C(1), 0, B(1)),
                    Term::el(NS_W, "styleLockQFSet", C(1), 0, B(1)),
                    Term::el(NS_W, "defaultTabStop", C(7), 0, B(1)),
                    Term::el(NS_W, "autoHyphenation", C(1), 0, B(1)),
                    Term::el(NS_W, "consecutiveHyphenLimit", C(4), 0, B(1)),
                    Term::el(NS_W, "hyphenationZone", C(7), 0, B(1)),
                    Term::el(NS_W, "doNotHyphenateCaps", C(1), 0, B(1)),
                    Term::el(NS_W, "showEnvelope", C(1), 0, B(1)),
                    Term::el(NS_W, "summaryLength", C(6), 0, B(1)),
                    Term::el(NS_W, "clickAndTypeStyle", C(13), 0, B(1)),
                    Term::el(NS_W, "defaultTableStyle", C(13), 0, B(1)),
                    Term::el(NS_W, "evenAndOddHeaders", C(1), 0, B(1)),
                    Term::el(NS_W, "bookFoldRevPrinting", C(1), 0, B(1)),
                    Term::el(NS_W, "bookFoldPrinting", C(1), 0, B(1)),
                    Term::el(NS_W, "bookFoldPrintingSheets", C(4), 0, B(1)),
                    Term::el(NS_W, "drawingGridHorizontalSpacing", C(7), 0, B(1)),
                    Term::el(NS_W, "drawingGridVerticalSpacing", C(7), 0, B(1)),
                    Term::el(NS_W, "displayHorizontalDrawingGridEvery", C(4), 0, B(1)),
                    Term::el(NS_W, "displayVerticalDrawingGridEvery", C(4), 0, B(1)),
                    Term::el(NS_W, "doNotUseMarginsForDrawingGridOrigin", C(1), 0, B(1)),
                    Term::el(NS_W, "drawingGridHorizontalOrigin", C(7), 0, B(1)),
                    Term::el(NS_W, "drawingGridVerticalOrigin", C(7), 0, B(1)),
                    Term::el(NS_W, "doNotShadeFormData", C(1), 0, B(1)),
                    Term::el(NS_W, "noPunctuationKerning", C(1), 0, B(1)),
                    Term::el(NS_W, "characterSpacingControl", C(218), 0, B(1)),
                    Term::el(NS_W, "printTwoOnOne", C(1), 0, B(1)),
                    Term::el(NS_W, "strictFirstAndLastChars", C(1), 0, B(1)),
                    Term::el(NS_W, "noLineBreaksAfter", C(45), 0, B(1)),
                    Term::el(NS_W, "noLineBreaksBefore", C(45), 0, B(1)),
                    Term::el(NS_W, "savePreviewPicture", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotValidateAgainstSchema", C(1), 0, B(1)),
                    Term::el(NS_W, "saveInvalidXml", C(1), 0, B(1)),
                    Term::el(NS_W, "ignoreMixedContent", C(1), 0, B(1)),
                    Term::el(NS_W, "alwaysShowPlaceholderText", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotDemarcateInvalidXml", C(1), 0, B(1)),
                    Term::el(NS_W, "saveXmlDataOnly", C(1), 0, B(1)),
                    Term::el(NS_W, "useXSLTWhenSaving", C(1), 0, B(1)),
                    Term::el(NS_W, "saveThroughXslt", C(219), 0, B(1)),
                    Term::el(NS_W, "showXMLTags", C(1), 0, B(1)),
                    Term::el(NS_W, "alwaysMergeEmptyNamespace", C(1), 0, B(1)),
                    Term::el(NS_W, "updateFields", C(1), 0, B(1)),
                    Term::el(NS_W, "hdrShapeDefaults", C(263), 0, B(1)),
                    Term::el(NS_W, "footnotePr", C(203), 0, B(1)),
                    Term::el(NS_W, "endnotePr", C(204), 0, B(1)),
                    Term::el(NS_W, "compat", C(213), 0, B(1)),
                    Term::el(NS_W, "docVars", C(216), 0, B(1)),
                    Term::el(NS_W, "rsids", C(217), 0, B(1)),
                    Term::el(NS_M, "mathPr", C(815), 0, B(1)),
                    Term::el(NS_W, "attachedSchema", C(13), 0, U),
                    Term::el(NS_W, "themeFontLang", C(26), 0, B(1)),
                    Term::el(NS_W, "clrSchemeMapping", C(223), 0, B(1)),
                    Term::el(NS_W, "doNotIncludeSubdocsInStats", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotAutoCompressPictures", C(1), 0, B(1)),
                    Term::el(NS_W, "forceUpgrade", C(0), 0, B(1)),
                    Term::el(NS_W, "captions", C(281), 0, B(1)),
                    Term::el(NS_W, "readModeInkLockDown", C(224), 0, B(1)),
                    Term::el(NS_W, "smartTagType", C(267), 0, U),
                    Term::el(NS_SL, "schemaLibrary", C(834), 0, B(1)),
                    Term::el(NS_W, "shapeDefaults", C(263), 0, B(1)),
                    Term::el(NS_W, "doNotEmbedSmartTags", C(1), 0, B(1)),
                    Term::el(NS_W, "decimalSymbol", C(13), 0, B(1)),
                    Term::el(NS_W, "listSeparator", C(13), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 227: CT_StyleSort
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 122),
        ],
        content: Content::Empty,
    },
    // 228: CT_StylePaneFilter
    Complex {
        attributes: &[
            Attr::optional(NS_W, "allStyles", 396),
            Attr::optional(NS_W, "customStyles", 396),
            Attr::optional(NS_W, "latentStyles", 396),
            Attr::optional(NS_W, "stylesInUse", 396),
            Attr::optional(NS_W, "headingStyles", 396),
            Attr::optional(NS_W, "numberingStyles", 396),
            Attr::optional(NS_W, "tableStyles", 396),
            Attr::optional(NS_W, "directFormattingOnRuns", 396),
            Attr::optional(NS_W, "directFormattingOnParagraphs", 396),
            Attr::optional(NS_W, "directFormattingOnNumbering", 396),
            Attr::optional(NS_W, "directFormattingOnTables", 396),
            Attr::optional(NS_W, "clearFormatting", 396),
            Attr::optional(NS_W, "top3HeadingStyles", 396),
            Attr::optional(NS_W, "visibleStyles", 396),
            Attr::optional(NS_W, "alternateStyleNames", 396),
            Attr::optional(NS_W, "val", 27),
        ],
        content: Content::Empty,
    },
    // 229: CT_WebSettings
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "frameset", C(235), 0, B(1)),
                    Term::el(NS_W, "divs", C(260), 0, B(1)),
                    Term::el(NS_W, "encoding", C(13), 0, B(1)),
                    Term::el(NS_W, "optimizeForBrowser", C(231), 0, B(1)),
                    Term::el(NS_W, "relyOnVML", C(1), 0, B(1)),
                    Term::el(NS_W, "allowPNG", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotRelyOnCSS", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotSaveAsSingleFile", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotOrganizeInFolder", C(1), 0, B(1)),
                    Term::el(NS_W, "doNotUseLongFileNames", C(1), 0, B(1)),
                    Term::el(NS_W, "pixelsPerInch", C(4), 0, B(1)),
                    Term::el(NS_W, "targetScreenSz", C(212), 0, B(1)),
                    Term::el(NS_W, "saveSmartTagsAsXml", C(1), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 230: CT_FrameScrollbar
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 123),
        ],
        content: Content::Empty,
    },
    // 231: CT_OptimizeForBrowser
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 396),
            Attr::optional(NS_W, "target", 398),
        ],
        content: Content::Empty,
    },
    // 232: CT_Frame
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "sz", C(13), 0, B(1)),
                    Term::el(NS_W, "name", C(13), 0, B(1)),
                    Term::el(NS_W, "title", C(13), 0, B(1)),
                    Term::el(NS_W, "longDesc", C(77), 0, B(1)),
                    Term::el(NS_W, "sourceFileName", C(77), 0, B(1)),
                    Term::el(NS_W, "marW", C(9), 0, B(1)),
                    Term::el(NS_W, "marH", C(9), 0, B(1)),
                    Term::el(NS_W, "scrollbar", C(230), 0, B(1)),
                    Term::el(NS_W, "noResizeAllowed", C(1), 0, B(1)),
                    Term::el(NS_W, "linkedToFile", C(1), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 233: CT_FrameLayout
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 124),
        ],
        content: Content::Empty,
    },
    // 234: CT_FramesetSplitbar
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "w", C(7), 0, B(1)),
                    Term::el(NS_W, "color", C(16), 0, B(1)),
                    Term::el(NS_W, "noBorder", C(1), 0, B(1)),
                    Term::el(NS_W, "flatBorders", C(1), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 235: CT_Frameset
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "sz", C(13), 0, B(1)),
                    Term::el(NS_W, "framesetSplitbar", C(234), 0, B(1)),
                    Term::el(NS_W, "frameLayout", C(233), 0, B(1)),
                    Term::el(NS_W, "title", C(13), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_W, "frameset", C(235), 0, U),
                            Term::el(NS_W, "frame", C(232), 0, U),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 236: CT_NumPicBullet
    Complex {
        attributes: &[
            Attr::required(NS_W, "numPicBulletId", 31),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_W, "pict", C(79), 1, B(1)),
                    Term::el(NS_W, "drawing", C(82), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 237: CT_LevelSuffix
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 125),
        ],
        content: Content::Empty,
    },
    // 238: CT_LevelText
    Complex {
        attributes: &[
            Attr::optional(NS_W, "val", 398),
            Attr::optional(NS_W, "null", 396),
        ],
        content: Content::Empty,
    },
    // 239: CT_LvlLegacy
    Complex {
        attributes: &[
            Attr::optional(NS_W, "legacy", 396),
            Attr::optional(NS_W, "legacySpace", 403),
            Attr::optional(NS_W, "legacyIndent", 32),
        ],
        content: Content::Empty,
    },
    // 240: CT_Lvl
    Complex {
        attributes: &[
            Attr::required(NS_W, "ilvl", 31),
            Attr::optional(NS_W, "tplc", 26),
            Attr::optional(NS_W, "tentative", 396),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "start", C(4), 0, B(1)),
                    Term::el(NS_W, "numFmt", C(196), 0, B(1)),
                    Term::el(NS_W, "lvlRestart", C(4), 0, B(1)),
                    Term::el(NS_W, "pStyle", C(13), 0, B(1)),
                    Term::el(NS_W, "isLgl", C(1), 0, B(1)),
                    Term::el(NS_W, "suff", C(237), 0, B(1)),
                    Term::el(NS_W, "lvlText", C(238), 0, B(1)),
                    Term::el(NS_W, "lvlPicBulletId", C(4), 0, B(1)),
                    Term::el(NS_W, "legacy", C(239), 0, B(1)),
                    Term::el(NS_W, "lvlJc", C(32), 0, B(1)),
                    Term::el(NS_W, "pPr", C(74), 0, B(1)),
                    Term::el(NS_W, "rPr", C(121), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 241: CT_MultiLevelType
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 126),
        ],
        content: Content::Empty,
    },
    // 242: CT_AbstractNum
    Complex {
        attributes: &[
            Attr::required(NS_W, "abstractNumId", 31),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "nsid", C(2), 0, B(1)),
                    Term::el(NS_W, "multiLevelType", C(241), 0, B(1)),
                    Term::el(NS_W, "tmpl", C(2), 0, B(1)),
                    Term::el(NS_W, "name", C(13), 0, B(1)),
                    Term::el(NS_W, "styleLink", C(13), 0, B(1)),
                    Term::el(NS_W, "numStyleLink", C(13), 0, B(1)),
                    Term::el(NS_W, "lvl", C(240), 0, B(9)),
                ],
                1, B(1),
            )
        ),
    },
    // 243: CT_NumLvl
    Complex {
        attributes: &[
            Attr::required(NS_W, "ilvl", 31),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "startOverride", C(4), 0, B(1)),
                    Term::el(NS_W, "lvl", C(240), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 244: CT_Num
    Complex {
        attributes: &[
            Attr::required(NS_W, "numId", 31),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "abstractNumId", C(4), 1, B(1)),
                    Term::el(NS_W, "lvlOverride", C(243), 0, B(9)),
                ],
                1, B(1),
            )
        ),
    },
    // 245: CT_Numbering
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "numPicBullet", C(236), 0, U),
                    Term::el(NS_W, "abstractNum", C(242), 0, U),
                    Term::el(NS_W, "num", C(244), 0, U),
                    Term::el(NS_W, "numIdMacAtCleanup", C(4), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 246: CT_TblStylePr
    Complex {
        attributes: &[
            Attr::required(NS_W, "type", 127),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "pPr", C(74), 0, B(1)),
                    Term::el(NS_W, "rPr", C(121), 0, B(1)),
                    Term::el(NS_W, "tblPr", C(188), 0, B(1)),
                    Term::el(NS_W, "trPr", C(181), 0, B(1)),
                    Term::el(NS_W, "tcPr", C(175), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 247: CT_Style
    Complex {
        attributes: &[
            Attr::optional(NS_W, "type", 128),
            Attr::optional(NS_W, "styleId", 398),
            Attr::optional(NS_W, "default", 396),
            Attr::optional(NS_W, "customStyle", 396),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "name", C(13), 0, B(1)),
                    Term::el(NS_W, "aliases", C(13), 0, B(1)),
                    Term::el(NS_W, "basedOn", C(13), 0, B(1)),
                    Term::el(NS_W, "next", C(13), 0, B(1)),
                    Term::el(NS_W, "link", C(13), 0, B(1)),
                    Term::el(NS_W, "autoRedefine", C(1), 0, B(1)),
                    Term::el(NS_W, "hidden", C(1), 0, B(1)),
                    Term::el(NS_W, "uiPriority", C(4), 0, B(1)),
                    Term::el(NS_W, "semiHidden", C(1), 0, B(1)),
                    Term::el(NS_W, "unhideWhenUsed", C(1), 0, B(1)),
                    Term::el(NS_W, "qFormat", C(1), 0, B(1)),
                    Term::el(NS_W, "locked", C(1), 0, B(1)),
                    Term::el(NS_W, "personal", C(1), 0, B(1)),
                    Term::el(NS_W, "personalCompose", C(1), 0, B(1)),
                    Term::el(NS_W, "personalReply", C(1), 0, B(1)),
                    Term::el(NS_W, "rsid", C(2), 0, B(1)),
                    Term::el(NS_W, "pPr", C(74), 0, B(1)),
                    Term::el(NS_W, "rPr", C(121), 0, B(1)),
                    Term::el(NS_W, "tblPr", C(188), 0, B(1)),
                    Term::el(NS_W, "trPr", C(181), 0, B(1)),
                    Term::el(NS_W, "tcPr", C(175), 0, B(1)),
                    Term::el(NS_W, "tblStylePr", C(246), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 248: CT_LsdException
    Complex {
        attributes: &[
            Attr::required(NS_W, "name", 398),
            Attr::optional(NS_W, "locked", 396),
            Attr::optional(NS_W, "uiPriority", 31),
            Attr::optional(NS_W, "semiHidden", 396),
            Attr::optional(NS_W, "unhideWhenUsed", 396),
            Attr::optional(NS_W, "qFormat", 396),
        ],
        content: Content::Empty,
    },
    // 249: CT_LatentStyles
    Complex {
        attributes: &[
            Attr::optional(NS_W, "defLockedState", 396),
            Attr::optional(NS_W, "defUIPriority", 31),
            Attr::optional(NS_W, "defSemiHidden", 396),
            Attr::optional(NS_W, "defUnhideWhenUsed", 396),
            Attr::optional(NS_W, "defQFormat", 396),
            Attr::optional(NS_W, "count", 31),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "lsdException", C(248), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 250: CT_Styles
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "docDefaults", C(222), 0, B(1)),
                    Term::el(NS_W, "latentStyles", C(249), 0, B(1)),
                    Term::el(NS_W, "style", C(247), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 251: CT_Panose
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 389),
        ],
        content: Content::Empty,
    },
    // 252: CT_FontFamily
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 129),
        ],
        content: Content::Empty,
    },
    // 253: CT_Pitch
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 130),
        ],
        content: Content::Empty,
    },
    // 254: CT_FontSig
    Complex {
        attributes: &[
            Attr::required(NS_W, "usb0", 26),
            Attr::required(NS_W, "usb1", 26),
            Attr::required(NS_W, "usb2", 26),
            Attr::required(NS_W, "usb3", 26),
            Attr::required(NS_W, "csb0", 26),
            Attr::required(NS_W, "csb1", 26),
        ],
        content: Content::Empty,
    },
    // 255: CT_FontRel
    Complex {
        attributes: &[
            Attr::required(NS_R, "id", 386),
            Attr::optional(NS_W, "fontKey", 395),
            Attr::optional(NS_W, "subsetted", 396),
        ],
        content: Content::Empty,
    },
    // 256: CT_Font
    Complex {
        attributes: &[
            Attr::required(NS_W, "name", 398),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "altName", C(13), 0, B(1)),
                    Term::el(NS_W, "panose1", C(251), 0, B(1)),
                    Term::el(NS_W, "charset", C(3), 0, B(1)),
                    Term::el(NS_W, "family", C(252), 0, B(1)),
                    Term::el(NS_W, "notTrueType", C(1), 0, B(1)),
                    Term::el(NS_W, "pitch", C(253), 0, B(1)),
                    Term::el(NS_W, "sig", C(254), 0, B(1)),
                    Term::el(NS_W, "embedRegular", C(255), 0, B(1)),
                    Term::el(NS_W, "embedBold", C(255), 0, B(1)),
                    Term::el(NS_W, "embedItalic", C(255), 0, B(1)),
                    Term::el(NS_W, "embedBoldItalic", C(255), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 257: CT_FontsList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "font", C(256), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 258: CT_DivBdr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "top", C(21), 0, B(1)),
                    Term::el(NS_W, "left", C(21), 0, B(1)),
                    Term::el(NS_W, "bottom", C(21), 0, B(1)),
                    Term::el(NS_W, "right", C(21), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 259: CT_Div
    Complex {
        attributes: &[
            Attr::required(NS_W, "id", 31),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "blockQuote", C(1), 0, B(1)),
                    Term::el(NS_W, "bodyDiv", C(1), 0, B(1)),
                    Term::el(NS_W, "marLeft", C(8), 1, B(1)),
                    Term::el(NS_W, "marRight", C(8), 1, B(1)),
                    Term::el(NS_W, "marTop", C(8), 1, B(1)),
                    Term::el(NS_W, "marBottom", C(8), 1, B(1)),
                    Term::el(NS_W, "divBdr", C(258), 0, B(1)),
                    Term::el(NS_W, "divsChild", C(260), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 260: CT_Divs
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "div", C(259), 1, B(1)),
                ],
                1, U,
            )
        ),
    },
    // 261: CT_TxbxContent
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::choice(
                        &[
                            Term::choice(
                                &[
                                    Term::el(NS_W, "customXml", C(159), 1, B(1)),
                                    Term::el(NS_W, "sdt", C(152), 1, B(1)),
                                    Term::el(NS_W, "p", C(164), 0, U),
                                    Term::el(NS_W, "tbl", C(192), 0, U),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                            Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                            Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                                    Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                                    Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                                    Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                                    Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                                ],
                                                0, U,
                                            ),
                                            Term::el(NS_W, "ins", C(67), 0, B(1)),
                                            Term::el(NS_W, "del", C(67), 0, B(1)),
                                            Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                            Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                                    Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                                ],
                                                0, U,
                                            ),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                        ],
                        0, U,
                    ),
                    Term::el(NS_W, "altChunk", C(127), 0, U),
                ],
                1, U,
            )
        ),
    },
    // 262: CT_Body
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::choice(
                                &[
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "customXml", C(159), 1, B(1)),
                                            Term::el(NS_W, "sdt", C(152), 1, B(1)),
                                            Term::el(NS_W, "p", C(164), 0, U),
                                            Term::el(NS_W, "tbl", C(192), 0, U),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                                    Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                                    Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                                    Term::choice(
                                                        &[
                                                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                                        ],
                                                        0, U,
                                                    ),
                                                    Term::el(NS_W, "ins", C(67), 0, B(1)),
                                                    Term::el(NS_W, "del", C(67), 0, B(1)),
                                                    Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                                    Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                                    Term::choice(
                                                        &[
                                                            Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                                            Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                                        ],
                                                        0, U,
                                                    ),
                                                ],
                                                0, U,
                                            ),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                            Term::el(NS_W, "altChunk", C(127), 0, U),
                        ],
                        0, U,
                    ),
                    Term::el(NS_W, "sectPr", C(111), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 263: CT_ShapeDefaults
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::any(Namespaces::Listed(&["urn:schemas-microsoft-com:office:office"]), Process::Lax, 0, U),
                ],
                1, U,
            )
        ),
    },
    // 264: CT_Comments
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "comment", C(56), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 265: CT_Footnotes
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "footnote", C(200), 0, B(1)),
                ],
                1, U,
            )
        ),
    },
    // 266: CT_Endnotes
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "endnote", C(200), 0, B(1)),
                ],
                1, U,
            )
        ),
    },
    // 267: CT_SmartTagType
    Complex {
        attributes: &[
            Attr::optional(NS_W, "namespaceuri", 398),
            Attr::optional(NS_W, "name", 398),
            Attr::optional(NS_W, "url", 398),
        ],
        content: Content::Empty,
    },
    // 268: CT_DocPartBehavior
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 132),
        ],
        content: Content::Empty,
    },
    // 269: CT_DocPartBehaviors
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_W, "behavior", C(268), 1, U),
                ],
                1, B(1),
            )
        ),
    },
    // 270: CT_DocPartType
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 133),
        ],
        content: Content::Empty,
    },
    // 271: CT_DocPartTypes
    Complex {
        attributes: &[
            Attr::optional(NS_W, "all", 396),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_W, "type", C(270), 1, U),
                ],
                1, B(1),
            )
        ),
    },
    // 272: CT_DocPartGallery
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 134),
        ],
        content: Content::Empty,
    },
    // 273: CT_DocPartCategory
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "name", C(13), 1, B(1)),
                    Term::el(NS_W, "gallery", C(272), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 274: CT_DocPartName
    Complex {
        attributes: &[
            Attr::required(NS_W, "val", 398),
            Attr::optional(NS_W, "decorated", 396),
        ],
        content: Content::Empty,
    },
    // 275: CT_DocPartPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::all(
                &[
                    Term::el(NS_W, "name", C(274), 1, B(1)),
                    Term::el(NS_W, "style", C(13), 0, B(1)),
                    Term::el(NS_W, "category", C(273), 0, B(1)),
                    Term::el(NS_W, "types", C(271), 0, B(1)),
                    Term::el(NS_W, "behaviors", C(269), 0, B(1)),
                    Term::el(NS_W, "description", C(13), 0, B(1)),
                    Term::el(NS_W, "guid", C(18), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 276: CT_DocPart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "docPartPr", C(275), 0, B(1)),
                    Term::el(NS_W, "docPartBody", C(262), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 277: CT_DocParts
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_W, "docPart", C(276), 1, U),
                ],
                1, B(1),
            )
        ),
    },
    // 278: CT_Caption
    Complex {
        attributes: &[
            Attr::required(NS_W, "name", 398),
            Attr::optional(NS_W, "pos", 135),
            Attr::optional(NS_W, "chapNum", 396),
            Attr::optional(NS_W, "heading", 31),
            Attr::optional(NS_W, "noLabel", 396),
            Attr::optional(NS_W, "numFmt", 85),
            Attr::optional(NS_W, "sep", 90),
        ],
        content: Content::Empty,
    },
    // 279: CT_AutoCaption
    Complex {
        attributes: &[
            Attr::required(NS_W, "name", 398),
            Attr::required(NS_W, "caption", 398),
        ],
        content: Content::Empty,
    },
    // 280: CT_AutoCaptions
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "autoCaption", C(279), 1, U),
                ],
                1, B(1),
            )
        ),
    },
    // 281: CT_Captions
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "caption", C(278), 1, U),
                    Term::el(NS_W, "autoCaptions", C(280), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 282: CT_DocumentBase
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_W, "background", C(76), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 283: CT_Document
    Complex {
        attributes: &[
            Attr::optional(NS_W, "conformance", 408),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_W, "background", C(76), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::seq(
                        &[
                            Term::el(NS_W, "body", C(262), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 284: CT_GlossaryDocument
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_W, "background", C(76), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::seq(
                        &[
                            Term::el(NS_W, "docParts", C(277), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 285: CT_AudioFile
    Complex {
        attributes: &[
            Attr::required(NS_R, "link", 386),
            Attr::optional(None, "contentType", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 286: CT_VideoFile
    Complex {
        attributes: &[
            Attr::required(NS_R, "link", 386),
            Attr::optional(None, "contentType", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 287: CT_QuickTimeFile
    Complex {
        attributes: &[
            Attr::required(NS_R, "link", 386),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 288: CT_AudioCDTime
    Complex {
        attributes: &[
            Attr::required(None, "track", 18),
            Attr::optional(None, "time", 16),
        ],
        content: Content::Empty,
    },
    // 289: CT_AudioCD
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "st", C(288), 1, B(1)),
                    Term::el(NS_A, "end", C(288), 1, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 290: CT_ColorScheme
    Complex {
        attributes: &[
            Attr::required(None, "name", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "dk1", C(332), 1, B(1)),
                    Term::el(NS_A, "lt1", C(332), 1, B(1)),
                    Term::el(NS_A, "dk2", C(332), 1, B(1)),
                    Term::el(NS_A, "lt2", C(332), 1, B(1)),
                    Term::el(NS_A, "accent1", C(332), 1, B(1)),
                    Term::el(NS_A, "accent2", C(332), 1, B(1)),
                    Term::el(NS_A, "accent3", C(332), 1, B(1)),
                    Term::el(NS_A, "accent4", C(332), 1, B(1)),
                    Term::el(NS_A, "accent5", C(332), 1, B(1)),
                    Term::el(NS_A, "accent6", C(332), 1, B(1)),
                    Term::el(NS_A, "hlink", C(332), 1, B(1)),
                    Term::el(NS_A, "folHlink", C(332), 1, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 291: CT_CustomColor
    Complex {
        attributes: &[
            Attr::optional(None, "name", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "scrgbClr", C(318), 1, B(1)),
                            Term::el(NS_A, "srgbClr", C(319), 1, B(1)),
                            Term::el(NS_A, "hslClr", C(320), 1, B(1)),
                            Term::el(NS_A, "sysClr", C(321), 1, B(1)),
                            Term::el(NS_A, "schemeClr", C(322), 1, B(1)),
                            Term::el(NS_A, "prstClr", C(323), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 292: CT_SupplementalFont
    Complex {
        attributes: &[
            Attr::required(None, "script", 1),
            Attr::required(None, "typeface", 216),
        ],
        content: Content::Empty,
    },
    // 293: CT_CustomColorList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "custClr", C(291), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 294: CT_FontCollection
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "latin", C(501), 1, B(1)),
                    Term::el(NS_A, "ea", C(501), 1, B(1)),
                    Term::el(NS_A, "cs", C(501), 1, B(1)),
                    Term::el(NS_A, "font", C(292), 0, U),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 295: CT_EffectStyleItem
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "effectLst", C(422), 1, B(1)),
                            Term::el(NS_A, "effectDag", C(419), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_A, "scene3d", C(373), 0, B(1)),
                    Term::el(NS_A, "sp3d", C(376), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 296: CT_FontScheme
    Complex {
        attributes: &[
            Attr::required(None, "name", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "majorFont", C(294), 1, B(1)),
                    Term::el(NS_A, "minorFont", C(294), 1, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 297: CT_FillStyleList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "noFill", C(402), 1, B(1)),
                            Term::el(NS_A, "solidFill", C(403), 1, B(1)),
                            Term::el(NS_A, "gradFill", C(408), 1, B(1)),
                            Term::el(NS_A, "blipFill", C(412), 1, B(1)),
                            Term::el(NS_A, "pattFill", C(413), 1, B(1)),
                            Term::el(NS_A, "grpFill", C(414), 1, B(1)),
                        ],
                        3, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 298: CT_LineStyleList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "ln", C(452), 3, U),
                ],
                1, B(1),
            )
        ),
    },
    // 299: CT_EffectStyleList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "effectStyle", C(295), 3, U),
                ],
                1, B(1),
            )
        ),
    },
    // 300: CT_BackgroundFillStyleList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "noFill", C(402), 1, B(1)),
                            Term::el(NS_A, "solidFill", C(403), 1, B(1)),
                            Term::el(NS_A, "gradFill", C(408), 1, B(1)),
                            Term::el(NS_A, "blipFill", C(412), 1, B(1)),
                            Term::el(NS_A, "pattFill", C(413), 1, B(1)),
                            Term::el(NS_A, "grpFill", C(414), 1, B(1)),
                        ],
                        3, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 301: CT_StyleMatrix
    Complex {
        attributes: &[
            Attr::optional(None, "name", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "fillStyleLst", C(297), 1, B(1)),
                    Term::el(NS_A, "lnStyleLst", C(298), 1, B(1)),
                    Term::el(NS_A, "effectStyleLst", C(299), 1, B(1)),
                    Term::el(NS_A, "bgFillStyleLst", C(300), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 302: CT_BaseStyles
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "clrScheme", C(290), 1, B(1)),
                    Term::el(NS_A, "fontScheme", C(296), 1, B(1)),
                    Term::el(NS_A, "fmtScheme", C(301), 1, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 303: CT_OfficeArtExtension
    Complex {
        attributes: &[
            Attr::required(None, "uri", 2),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::any(Namespaces::Any, Process::Lax, 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 304: CT_Angle
    Complex {
        attributes: &[
            Attr::required(None, "val", 145),
        ],
        content: Content::Empty,
    },
    // 305: CT_PositiveFixedAngle
    Complex {
        attributes: &[
            Attr::required(None, "val", 147),
        ],
        content: Content::Empty,
    },
    // 306: CT_Percentage
    Complex {
        attributes: &[
            Attr::required(None, "val", 148),
        ],
        content: Content::Empty,
    },
    // 307: CT_PositivePercentage
    Complex {
        attributes: &[
            Attr::required(None, "val", 150),
        ],
        content: Content::Empty,
    },
    // 308: CT_FixedPercentage
    Complex {
        attributes: &[
            Attr::required(None, "val", 152),
        ],
        content: Content::Empty,
    },
    // 309: CT_PositiveFixedPercentage
    Complex {
        attributes: &[
            Attr::required(None, "val", 154),
        ],
        content: Content::Empty,
    },
    // 310: CT_Ratio
    Complex {
        attributes: &[
            Attr::required(None, "n", 11),
            Attr::required(None, "d", 11),
        ],
        content: Content::Empty,
    },
    // 311: CT_Point2D
    Complex {
        attributes: &[
            Attr::required(None, "x", 139),
            Attr::required(None, "y", 139),
        ],
        content: Content::Empty,
    },
    // 312: CT_PositiveSize2D
    Complex {
        attributes: &[
            Attr::required(None, "cx", 143),
            Attr::required(None, "cy", 143),
        ],
        content: Content::Empty,
    },
    // 313: CT_ComplementTransform
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 314: CT_InverseTransform
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 315: CT_GrayscaleTransform
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 316: CT_GammaTransform
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 317: CT_InverseGammaTransform
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 318: CT_ScRgbColor
    Complex {
        attributes: &[
            Attr::required(None, "r", 148),
            Attr::required(None, "g", 148),
            Attr::required(None, "b", 148),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "tint", C(309), 1, B(1)),
                            Term::el(NS_A, "shade", C(309), 1, B(1)),
                            Term::el(NS_A, "comp", C(313), 1, B(1)),
                            Term::el(NS_A, "inv", C(314), 1, B(1)),
                            Term::el(NS_A, "gray", C(315), 1, B(1)),
                            Term::el(NS_A, "alpha", C(309), 1, B(1)),
                            Term::el(NS_A, "alphaOff", C(308), 1, B(1)),
                            Term::el(NS_A, "alphaMod", C(307), 1, B(1)),
                            Term::el(NS_A, "hue", C(305), 1, B(1)),
                            Term::el(NS_A, "hueOff", C(304), 1, B(1)),
                            Term::el(NS_A, "hueMod", C(307), 1, B(1)),
                            Term::el(NS_A, "sat", C(306), 1, B(1)),
                            Term::el(NS_A, "satOff", C(306), 1, B(1)),
                            Term::el(NS_A, "satMod", C(306), 1, B(1)),
                            Term::el(NS_A, "lum", C(306), 1, B(1)),
                            Term::el(NS_A, "lumOff", C(306), 1, B(1)),
                            Term::el(NS_A, "lumMod", C(306), 1, B(1)),
                            Term::el(NS_A, "red", C(306), 1, B(1)),
                            Term::el(NS_A, "redOff", C(306), 1, B(1)),
                            Term::el(NS_A, "redMod", C(306), 1, B(1)),
                            Term::el(NS_A, "green", C(306), 1, B(1)),
                            Term::el(NS_A, "greenOff", C(306), 1, B(1)),
                            Term::el(NS_A, "greenMod", C(306), 1, B(1)),
                            Term::el(NS_A, "blue", C(306), 1, B(1)),
                            Term::el(NS_A, "blueOff", C(306), 1, B(1)),
                            Term::el(NS_A, "blueMod", C(306), 1, B(1)),
                            Term::el(NS_A, "gamma", C(316), 1, B(1)),
                            Term::el(NS_A, "invGamma", C(317), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 319: CT_SRgbColor
    Complex {
        attributes: &[
            Attr::required(None, "val", 388),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "tint", C(309), 1, B(1)),
                            Term::el(NS_A, "shade", C(309), 1, B(1)),
                            Term::el(NS_A, "comp", C(313), 1, B(1)),
                            Term::el(NS_A, "inv", C(314), 1, B(1)),
                            Term::el(NS_A, "gray", C(315), 1, B(1)),
                            Term::el(NS_A, "alpha", C(309), 1, B(1)),
                            Term::el(NS_A, "alphaOff", C(308), 1, B(1)),
                            Term::el(NS_A, "alphaMod", C(307), 1, B(1)),
                            Term::el(NS_A, "hue", C(305), 1, B(1)),
                            Term::el(NS_A, "hueOff", C(304), 1, B(1)),
                            Term::el(NS_A, "hueMod", C(307), 1, B(1)),
                            Term::el(NS_A, "sat", C(306), 1, B(1)),
                            Term::el(NS_A, "satOff", C(306), 1, B(1)),
                            Term::el(NS_A, "satMod", C(306), 1, B(1)),
                            Term::el(NS_A, "lum", C(306), 1, B(1)),
                            Term::el(NS_A, "lumOff", C(306), 1, B(1)),
                            Term::el(NS_A, "lumMod", C(306), 1, B(1)),
                            Term::el(NS_A, "red", C(306), 1, B(1)),
                            Term::el(NS_A, "redOff", C(306), 1, B(1)),
                            Term::el(NS_A, "redMod", C(306), 1, B(1)),
                            Term::el(NS_A, "green", C(306), 1, B(1)),
                            Term::el(NS_A, "greenOff", C(306), 1, B(1)),
                            Term::el(NS_A, "greenMod", C(306), 1, B(1)),
                            Term::el(NS_A, "blue", C(306), 1, B(1)),
                            Term::el(NS_A, "blueOff", C(306), 1, B(1)),
                            Term::el(NS_A, "blueMod", C(306), 1, B(1)),
                            Term::el(NS_A, "gamma", C(316), 1, B(1)),
                            Term::el(NS_A, "invGamma", C(317), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 320: CT_HslColor
    Complex {
        attributes: &[
            Attr::required(None, "hue", 147),
            Attr::required(None, "sat", 148),
            Attr::required(None, "lum", 148),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "tint", C(309), 1, B(1)),
                            Term::el(NS_A, "shade", C(309), 1, B(1)),
                            Term::el(NS_A, "comp", C(313), 1, B(1)),
                            Term::el(NS_A, "inv", C(314), 1, B(1)),
                            Term::el(NS_A, "gray", C(315), 1, B(1)),
                            Term::el(NS_A, "alpha", C(309), 1, B(1)),
                            Term::el(NS_A, "alphaOff", C(308), 1, B(1)),
                            Term::el(NS_A, "alphaMod", C(307), 1, B(1)),
                            Term::el(NS_A, "hue", C(305), 1, B(1)),
                            Term::el(NS_A, "hueOff", C(304), 1, B(1)),
                            Term::el(NS_A, "hueMod", C(307), 1, B(1)),
                            Term::el(NS_A, "sat", C(306), 1, B(1)),
                            Term::el(NS_A, "satOff", C(306), 1, B(1)),
                            Term::el(NS_A, "satMod", C(306), 1, B(1)),
                            Term::el(NS_A, "lum", C(306), 1, B(1)),
                            Term::el(NS_A, "lumOff", C(306), 1, B(1)),
                            Term::el(NS_A, "lumMod", C(306), 1, B(1)),
                            Term::el(NS_A, "red", C(306), 1, B(1)),
                            Term::el(NS_A, "redOff", C(306), 1, B(1)),
                            Term::el(NS_A, "redMod", C(306), 1, B(1)),
                            Term::el(NS_A, "green", C(306), 1, B(1)),
                            Term::el(NS_A, "greenOff", C(306), 1, B(1)),
                            Term::el(NS_A, "greenMod", C(306), 1, B(1)),
                            Term::el(NS_A, "blue", C(306), 1, B(1)),
                            Term::el(NS_A, "blueOff", C(306), 1, B(1)),
                            Term::el(NS_A, "blueMod", C(306), 1, B(1)),
                            Term::el(NS_A, "gamma", C(316), 1, B(1)),
                            Term::el(NS_A, "invGamma", C(317), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 321: CT_SystemColor
    Complex {
        attributes: &[
            Attr::required(None, "val", 156),
            Attr::optional(None, "lastClr", 388),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "tint", C(309), 1, B(1)),
                            Term::el(NS_A, "shade", C(309), 1, B(1)),
                            Term::el(NS_A, "comp", C(313), 1, B(1)),
                            Term::el(NS_A, "inv", C(314), 1, B(1)),
                            Term::el(NS_A, "gray", C(315), 1, B(1)),
                            Term::el(NS_A, "alpha", C(309), 1, B(1)),
                            Term::el(NS_A, "alphaOff", C(308), 1, B(1)),
                            Term::el(NS_A, "alphaMod", C(307), 1, B(1)),
                            Term::el(NS_A, "hue", C(305), 1, B(1)),
                            Term::el(NS_A, "hueOff", C(304), 1, B(1)),
                            Term::el(NS_A, "hueMod", C(307), 1, B(1)),
                            Term::el(NS_A, "sat", C(306), 1, B(1)),
                            Term::el(NS_A, "satOff", C(306), 1, B(1)),
                            Term::el(NS_A, "satMod", C(306), 1, B(1)),
                            Term::el(NS_A, "lum", C(306), 1, B(1)),
                            Term::el(NS_A, "lumOff", C(306), 1, B(1)),
                            Term::el(NS_A, "lumMod", C(306), 1, B(1)),
                            Term::el(NS_A, "red", C(306), 1, B(1)),
                            Term::el(NS_A, "redOff", C(306), 1, B(1)),
                            Term::el(NS_A, "redMod", C(306), 1, B(1)),
                            Term::el(NS_A, "green", C(306), 1, B(1)),
                            Term::el(NS_A, "greenOff", C(306), 1, B(1)),
                            Term::el(NS_A, "greenMod", C(306), 1, B(1)),
                            Term::el(NS_A, "blue", C(306), 1, B(1)),
                            Term::el(NS_A, "blueOff", C(306), 1, B(1)),
                            Term::el(NS_A, "blueMod", C(306), 1, B(1)),
                            Term::el(NS_A, "gamma", C(316), 1, B(1)),
                            Term::el(NS_A, "invGamma", C(317), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 322: CT_SchemeColor
    Complex {
        attributes: &[
            Attr::required(None, "val", 157),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "tint", C(309), 1, B(1)),
                            Term::el(NS_A, "shade", C(309), 1, B(1)),
                            Term::el(NS_A, "comp", C(313), 1, B(1)),
                            Term::el(NS_A, "inv", C(314), 1, B(1)),
                            Term::el(NS_A, "gray", C(315), 1, B(1)),
                            Term::el(NS_A, "alpha", C(309), 1, B(1)),
                            Term::el(NS_A, "alphaOff", C(308), 1, B(1)),
                            Term::el(NS_A, "alphaMod", C(307), 1, B(1)),
                            Term::el(NS_A, "hue", C(305), 1, B(1)),
                            Term::el(NS_A, "hueOff", C(304), 1, B(1)),
                            Term::el(NS_A, "hueMod", C(307), 1, B(1)),
                            Term::el(NS_A, "sat", C(306), 1, B(1)),
                            Term::el(NS_A, "satOff", C(306), 1, B(1)),
                            Term::el(NS_A, "satMod", C(306), 1, B(1)),
                            Term::el(NS_A, "lum", C(306), 1, B(1)),
                            Term::el(NS_A, "lumOff", C(306), 1, B(1)),
                            Term::el(NS_A, "lumMod", C(306), 1, B(1)),
                            Term::el(NS_A, "red", C(306), 1, B(1)),
                            Term::el(NS_A, "redOff", C(306), 1, B(1)),
                            Term::el(NS_A, "redMod", C(306), 1, B(1)),
                            Term::el(NS_A, "green", C(306), 1, B(1)),
                            Term::el(NS_A, "greenOff", C(306), 1, B(1)),
                            Term::el(NS_A, "greenMod", C(306), 1, B(1)),
                            Term::el(NS_A, "blue", C(306), 1, B(1)),
                            Term::el(NS_A, "blueOff", C(306), 1, B(1)),
                            Term::el(NS_A, "blueMod", C(306), 1, B(1)),
                            Term::el(NS_A, "gamma", C(316), 1, B(1)),
                            Term::el(NS_A, "invGamma", C(317), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 323: CT_PresetColor
    Complex {
        attributes: &[
            Attr::required(None, "val", 158),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "tint", C(309), 1, B(1)),
                            Term::el(NS_A, "shade", C(309), 1, B(1)),
                            Term::el(NS_A, "comp", C(313), 1, B(1)),
                            Term::el(NS_A, "inv", C(314), 1, B(1)),
                            Term::el(NS_A, "gray", C(315), 1, B(1)),
                            Term::el(NS_A, "alpha", C(309), 1, B(1)),
                            Term::el(NS_A, "alphaOff", C(308), 1, B(1)),
                            Term::el(NS_A, "alphaMod", C(307), 1, B(1)),
                            Term::el(NS_A, "hue", C(305), 1, B(1)),
                            Term::el(NS_A, "hueOff", C(304), 1, B(1)),
                            Term::el(NS_A, "hueMod", C(307), 1, B(1)),
                            Term::el(NS_A, "sat", C(306), 1, B(1)),
                            Term::el(NS_A, "satOff", C(306), 1, B(1)),
                            Term::el(NS_A, "satMod", C(306), 1, B(1)),
                            Term::el(NS_A, "lum", C(306), 1, B(1)),
                            Term::el(NS_A, "lumOff", C(306), 1, B(1)),
                            Term::el(NS_A, "lumMod", C(306), 1, B(1)),
                            Term::el(NS_A, "red", C(306), 1, B(1)),
                            Term::el(NS_A, "redOff", C(306), 1, B(1)),
                            Term::el(NS_A, "redMod", C(306), 1, B(1)),
                            Term::el(NS_A, "green", C(306), 1, B(1)),
                            Term::el(NS_A, "greenOff", C(306), 1, B(1)),
                            Term::el(NS_A, "greenMod", C(306), 1, B(1)),
                            Term::el(NS_A, "blue", C(306), 1, B(1)),
                            Term::el(NS_A, "blueOff", C(306), 1, B(1)),
                            Term::el(NS_A, "blueMod", C(306), 1, B(1)),
                            Term::el(NS_A, "gamma", C(316), 1, B(1)),
                            Term::el(NS_A, "invGamma", C(317), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 324: CT_OfficeArtExtensionList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_A, "ext", C(303), 0, U),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 325: CT_Scale2D
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "sx", C(310), 1, B(1)),
                    Term::el(NS_A, "sy", C(310), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 326: CT_Transform2D
    Complex {
        attributes: &[
            Attr::optional(None, "rot", 145),
            Attr::optional(None, "flipH", 7),
            Attr::optional(None, "flipV", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "off", C(311), 0, B(1)),
                    Term::el(NS_A, "ext", C(312), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 327: CT_GroupTransform2D
    Complex {
        attributes: &[
            Attr::optional(None, "rot", 145),
            Attr::optional(None, "flipH", 7),
            Attr::optional(None, "flipV", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "off", C(311), 0, B(1)),
                    Term::el(NS_A, "ext", C(312), 0, B(1)),
                    Term::el(NS_A, "chOff", C(311), 0, B(1)),
                    Term::el(NS_A, "chExt", C(312), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 328: CT_Point3D
    Complex {
        attributes: &[
            Attr::required(None, "x", 139),
            Attr::required(None, "y", 139),
            Attr::required(None, "z", 139),
        ],
        content: Content::Empty,
    },
    // 329: CT_Vector3D
    Complex {
        attributes: &[
            Attr::required(None, "dx", 139),
            Attr::required(None, "dy", 139),
            Attr::required(None, "dz", 139),
        ],
        content: Content::Empty,
    },
    // 330: CT_SphereCoords
    Complex {
        attributes: &[
            Attr::required(None, "lat", 147),
            Attr::required(None, "lon", 147),
            Attr::required(None, "rev", 147),
        ],
        content: Content::Empty,
    },
    // 331: CT_RelativeRect
    Complex {
        attributes: &[
            Attr::optional(None, "l", 148),
            Attr::optional(None, "t", 148),
            Attr::optional(None, "r", 148),
            Attr::optional(None, "b", 148),
        ],
        content: Content::Empty,
    },
    // 332: CT_Color
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "scrgbClr", C(318), 1, B(1)),
                            Term::el(NS_A, "srgbClr", C(319), 1, B(1)),
                            Term::el(NS_A, "hslClr", C(320), 1, B(1)),
                            Term::el(NS_A, "sysClr", C(321), 1, B(1)),
                            Term::el(NS_A, "schemeClr", C(322), 1, B(1)),
                            Term::el(NS_A, "prstClr", C(323), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 333: CT_ColorMRU
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "scrgbClr", C(318), 1, B(1)),
                            Term::el(NS_A, "srgbClr", C(319), 1, B(1)),
                            Term::el(NS_A, "hslClr", C(320), 1, B(1)),
                            Term::el(NS_A, "sysClr", C(321), 1, B(1)),
                            Term::el(NS_A, "schemeClr", C(322), 1, B(1)),
                            Term::el(NS_A, "prstClr", C(323), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 334: CT_EmbeddedWAVAudioFile
    Complex {
        attributes: &[
            Attr::required(NS_R, "embed", 386),
            Attr::optional(None, "name", 1),
        ],
        content: Content::Empty,
    },
    // 335: CT_Hyperlink
    Complex {
        attributes: &[
            Attr::optional(NS_R, "id", 386),
            Attr::optional(None, "invalidUrl", 1),
            Attr::optional(None, "action", 1),
            Attr::optional(None, "tgtFrame", 1),
            Attr::optional(None, "tooltip", 1),
            Attr::optional(None, "history", 7),
            Attr::optional(None, "highlightClick", 7),
            Attr::optional(None, "endSnd", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "snd", C(334), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 336: CT_ConnectorLocking
    Complex {
        attributes: &[
            Attr::optional(None, "noGrp", 7),
            Attr::optional(None, "noSelect", 7),
            Attr::optional(None, "noRot", 7),
            Attr::optional(None, "noChangeAspect", 7),
            Attr::optional(None, "noMove", 7),
            Attr::optional(None, "noResize", 7),
            Attr::optional(None, "noEditPoints", 7),
            Attr::optional(None, "noAdjustHandles", 7),
            Attr::optional(None, "noChangeArrowheads", 7),
            Attr::optional(None, "noChangeShapeType", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 337: CT_ShapeLocking
    Complex {
        attributes: &[
            Attr::optional(None, "noGrp", 7),
            Attr::optional(None, "noSelect", 7),
            Attr::optional(None, "noRot", 7),
            Attr::optional(None, "noChangeAspect", 7),
            Attr::optional(None, "noMove", 7),
            Attr::optional(None, "noResize", 7),
            Attr::optional(None, "noEditPoints", 7),
            Attr::optional(None, "noAdjustHandles", 7),
            Attr::optional(None, "noChangeArrowheads", 7),
            Attr::optional(None, "noChangeShapeType", 7),
            Attr::optional(None, "noTextEdit", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 338: CT_PictureLocking
    Complex {
        attributes: &[
            Attr::optional(None, "noGrp", 7),
            Attr::optional(None, "noSelect", 7),
            Attr::optional(None, "noRot", 7),
            Attr::optional(None, "noChangeAspect", 7),
            Attr::optional(None, "noMove", 7),
            Attr::optional(None, "noResize", 7),
            Attr::optional(None, "noEditPoints", 7),
            Attr::optional(None, "noAdjustHandles", 7),
            Attr::optional(None, "noChangeArrowheads", 7),
            Attr::optional(None, "noChangeShapeType", 7),
            Attr::optional(None, "noCrop", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 339: CT_GroupLocking
    Complex {
        attributes: &[
            Attr::optional(None, "noGrp", 7),
            Attr::optional(None, "noUngrp", 7),
            Attr::optional(None, "noSelect", 7),
            Attr::optional(None, "noRot", 7),
            Attr::optional(None, "noChangeAspect", 7),
            Attr::optional(None, "noMove", 7),
            Attr::optional(None, "noResize", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 340: CT_GraphicalObjectFrameLocking
    Complex {
        attributes: &[
            Attr::optional(None, "noGrp", 7),
            Attr::optional(None, "noDrilldown", 7),
            Attr::optional(None, "noSelect", 7),
            Attr::optional(None, "noChangeAspect", 7),
            Attr::optional(None, "noMove", 7),
            Attr::optional(None, "noResize", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 341: CT_ContentPartLocking
    Complex {
        attributes: &[
            Attr::optional(None, "noGrp", 7),
            Attr::optional(None, "noSelect", 7),
            Attr::optional(None, "noRot", 7),
            Attr::optional(None, "noChangeAspect", 7),
            Attr::optional(None, "noMove", 7),
            Attr::optional(None, "noResize", 7),
            Attr::optional(None, "noEditPoints", 7),
            Attr::optional(None, "noAdjustHandles", 7),
            Attr::optional(None, "noChangeArrowheads", 7),
            Attr::optional(None, "noChangeShapeType", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 342: CT_NonVisualDrawingProps
    Complex {
        attributes: &[
            Attr::required(None, "id", 161),
            Attr::required(None, "name", 1),
            Attr::optional(None, "descr", 1),
            Attr::optional(None, "hidden", 7),
            Attr::optional(None, "title", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "hlinkClick", C(335), 0, B(1)),
                    Term::el(NS_A, "hlinkHover", C(335), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 343: CT_NonVisualDrawingShapeProps
    Complex {
        attributes: &[
            Attr::optional(None, "txBox", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "spLocks", C(337), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 344: CT_NonVisualConnectorProperties
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "cxnSpLocks", C(336), 0, B(1)),
                    Term::el(NS_A, "stCxn", C(433), 0, B(1)),
                    Term::el(NS_A, "endCxn", C(433), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 345: CT_NonVisualPictureProperties
    Complex {
        attributes: &[
            Attr::optional(None, "preferRelativeResize", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "picLocks", C(338), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 346: CT_NonVisualGroupDrawingShapeProps
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "grpSpLocks", C(339), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 347: CT_NonVisualGraphicFrameProperties
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "graphicFrameLocks", C(340), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 348: CT_NonVisualContentPartProperties
    Complex {
        attributes: &[
            Attr::optional(None, "isComment", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "cpLocks", C(341), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 349: CT_GraphicalObjectData
    Complex {
        attributes: &[
            Attr::required(None, "uri", 2),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::any(Namespaces::Any, Process::Strict, 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 350: CT_GraphicalObject
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "graphicData", C(349), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 351: CT_AnimationDgmElement
    Complex {
        attributes: &[
            Attr::optional(None, "id", 395),
            Attr::optional(None, "bldStep", 163),
        ],
        content: Content::Empty,
    },
    // 352: CT_AnimationChartElement
    Complex {
        attributes: &[
            Attr::optional(None, "seriesIdx", 12),
            Attr::optional(None, "categoryIdx", 12),
            Attr::required(None, "bldStep", 162),
        ],
        content: Content::Empty,
    },
    // 353: CT_AnimationElementChoice
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_A, "dgm", C(351), 1, B(1)),
                    Term::el(NS_A, "chart", C(352), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 354: CT_AnimationDgmBuildProperties
    Complex {
        attributes: &[
            Attr::optional(None, "bld", 166),
            Attr::optional(None, "rev", 7),
        ],
        content: Content::Empty,
    },
    // 355: CT_AnimationChartBuildProperties
    Complex {
        attributes: &[
            Attr::optional(None, "bld", 168),
            Attr::optional(None, "animBg", 7),
        ],
        content: Content::Empty,
    },
    // 356: CT_AnimationGraphicalObjectBuildProperties
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_A, "bldDgm", C(354), 1, B(1)),
                    Term::el(NS_A, "bldChart", C(355), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 357: CT_BackgroundFormatting
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "noFill", C(402), 1, B(1)),
                            Term::el(NS_A, "solidFill", C(403), 1, B(1)),
                            Term::el(NS_A, "gradFill", C(408), 1, B(1)),
                            Term::el(NS_A, "blipFill", C(412), 1, B(1)),
                            Term::el(NS_A, "pattFill", C(413), 1, B(1)),
                            Term::el(NS_A, "grpFill", C(414), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_A, "effectLst", C(422), 1, B(1)),
                            Term::el(NS_A, "effectDag", C(419), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 358: CT_WholeE2oFormatting
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "ln", C(452), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_A, "effectLst", C(422), 1, B(1)),
                            Term::el(NS_A, "effectDag", C(419), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 359: CT_GvmlUseShapeRectangle
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 360: CT_GvmlTextShape
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "txBody", C(491), 1, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_A, "useSpRect", C(359), 1, B(1)),
                            Term::el(NS_A, "xfrm", C(326), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 361: CT_GvmlShapeNonVisual
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "cNvPr", C(342), 1, B(1)),
                    Term::el(NS_A, "cNvSpPr", C(343), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 362: CT_GvmlShape
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "nvSpPr", C(361), 1, B(1)),
                    Term::el(NS_A, "spPr", C(453), 1, B(1)),
                    Term::el(NS_A, "txSp", C(360), 0, B(1)),
                    Term::el(NS_A, "style", C(457), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 363: CT_GvmlConnectorNonVisual
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "cNvPr", C(342), 1, B(1)),
                    Term::el(NS_A, "cNvCxnSpPr", C(344), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 364: CT_GvmlConnector
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "nvCxnSpPr", C(363), 1, B(1)),
                    Term::el(NS_A, "spPr", C(453), 1, B(1)),
                    Term::el(NS_A, "style", C(457), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 365: CT_GvmlPictureNonVisual
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "cNvPr", C(342), 1, B(1)),
                    Term::el(NS_A, "cNvPicPr", C(345), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 366: CT_GvmlPicture
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "nvPicPr", C(365), 1, B(1)),
                    Term::el(NS_A, "blipFill", C(412), 1, B(1)),
                    Term::el(NS_A, "spPr", C(453), 1, B(1)),
                    Term::el(NS_A, "style", C(457), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 367: CT_GvmlGraphicFrameNonVisual
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "cNvPr", C(342), 1, B(1)),
                    Term::el(NS_A, "cNvGraphicFramePr", C(347), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 368: CT_GvmlGraphicalObjectFrame
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "nvGraphicFramePr", C(367), 1, B(1)),
                    Term::el(NS_A, "graphic", C(350), 1, B(1)),
                    Term::el(NS_A, "xfrm", C(326), 1, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 369: CT_GvmlGroupShapeNonVisual
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "cNvPr", C(342), 1, B(1)),
                    Term::el(NS_A, "cNvGrpSpPr", C(346), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 370: CT_GvmlGroupShape
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "nvGrpSpPr", C(369), 1, B(1)),
                    Term::el(NS_A, "grpSpPr", C(454), 1, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_A, "txSp", C(360), 1, B(1)),
                            Term::el(NS_A, "sp", C(362), 1, B(1)),
                            Term::el(NS_A, "cxnSp", C(364), 1, B(1)),
                            Term::el(NS_A, "pic", C(366), 1, B(1)),
                            Term::el(NS_A, "graphicFrame", C(368), 1, B(1)),
                            Term::el(NS_A, "grpSp", C(370), 1, B(1)),
                        ],
                        0, U,
                    ),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 371: CT_Camera
    Complex {
        attributes: &[
            Attr::required(None, "prst", 169),
            Attr::optional(None, "fov", 170),
            Attr::optional(None, "zoom", 150),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "rot", C(330), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 372: CT_LightRig
    Complex {
        attributes: &[
            Attr::required(None, "rig", 172),
            Attr::required(None, "dir", 171),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "rot", C(330), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 373: CT_Scene3D
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "camera", C(371), 1, B(1)),
                    Term::el(NS_A, "lightRig", C(372), 1, B(1)),
                    Term::el(NS_A, "backdrop", C(374), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 374: CT_Backdrop
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "anchor", C(328), 1, B(1)),
                    Term::el(NS_A, "norm", C(329), 1, B(1)),
                    Term::el(NS_A, "up", C(329), 1, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 375: CT_Bevel
    Complex {
        attributes: &[
            Attr::optional(None, "w", 143),
            Attr::optional(None, "h", 143),
            Attr::optional(None, "prst", 173),
        ],
        content: Content::Empty,
    },
    // 376: CT_Shape3D
    Complex {
        attributes: &[
            Attr::optional(None, "z", 139),
            Attr::optional(None, "extrusionH", 143),
            Attr::optional(None, "contourW", 143),
            Attr::optional(None, "prstMaterial", 174),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "bevelT", C(375), 0, B(1)),
                    Term::el(NS_A, "bevelB", C(375), 0, B(1)),
                    Term::el(NS_A, "extrusionClr", C(332), 0, B(1)),
                    Term::el(NS_A, "contourClr", C(332), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 377: CT_FlatText
    Complex {
        attributes: &[
            Attr::optional(None, "z", 139),
        ],
        content: Content::Empty,
    },
    // 378: CT_AlphaBiLevelEffect
    Complex {
        attributes: &[
            Attr::required(None, "thresh", 154),
        ],
        content: Content::Empty,
    },
    // 379: CT_AlphaCeilingEffect
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 380: CT_AlphaFloorEffect
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 381: CT_AlphaInverseEffect
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "scrgbClr", C(318), 1, B(1)),
                            Term::el(NS_A, "srgbClr", C(319), 1, B(1)),
                            Term::el(NS_A, "hslClr", C(320), 1, B(1)),
                            Term::el(NS_A, "sysClr", C(321), 1, B(1)),
                            Term::el(NS_A, "schemeClr", C(322), 1, B(1)),
                            Term::el(NS_A, "prstClr", C(323), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 382: CT_AlphaModulateFixedEffect
    Complex {
        attributes: &[
            Attr::optional(None, "amt", 150),
        ],
        content: Content::Empty,
    },
    // 383: CT_AlphaOutsetEffect
    Complex {
        attributes: &[
            Attr::optional(None, "rad", 139),
        ],
        content: Content::Empty,
    },
    // 384: CT_AlphaReplaceEffect
    Complex {
        attributes: &[
            Attr::required(None, "a", 154),
        ],
        content: Content::Empty,
    },
    // 385: CT_BiLevelEffect
    Complex {
        attributes: &[
            Attr::required(None, "thresh", 154),
        ],
        content: Content::Empty,
    },
    // 386: CT_BlurEffect
    Complex {
        attributes: &[
            Attr::optional(None, "rad", 143),
            Attr::optional(None, "grow", 7),
        ],
        content: Content::Empty,
    },
    // 387: CT_ColorChangeEffect
    Complex {
        attributes: &[
            Attr::optional(None, "useA", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "clrFrom", C(332), 1, B(1)),
                    Term::el(NS_A, "clrTo", C(332), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 388: CT_ColorReplaceEffect
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "scrgbClr", C(318), 1, B(1)),
                            Term::el(NS_A, "srgbClr", C(319), 1, B(1)),
                            Term::el(NS_A, "hslClr", C(320), 1, B(1)),
                            Term::el(NS_A, "sysClr", C(321), 1, B(1)),
                            Term::el(NS_A, "schemeClr", C(322), 1, B(1)),
                            Term::el(NS_A, "prstClr", C(323), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 389: CT_DuotoneEffect
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "scrgbClr", C(318), 1, B(1)),
                            Term::el(NS_A, "srgbClr", C(319), 1, B(1)),
                            Term::el(NS_A, "hslClr", C(320), 1, B(1)),
                            Term::el(NS_A, "sysClr", C(321), 1, B(1)),
                            Term::el(NS_A, "schemeClr", C(322), 1, B(1)),
                            Term::el(NS_A, "prstClr", C(323), 1, B(1)),
                        ],
                        2, B(2),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 390: CT_GlowEffect
    Complex {
        attributes: &[
            Attr::optional(None, "rad", 143),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "scrgbClr", C(318), 1, B(1)),
                            Term::el(NS_A, "srgbClr", C(319), 1, B(1)),
                            Term::el(NS_A, "hslClr", C(320), 1, B(1)),
                            Term::el(NS_A, "sysClr", C(321), 1, B(1)),
                            Term::el(NS_A, "schemeClr", C(322), 1, B(1)),
                            Term::el(NS_A, "prstClr", C(323), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 391: CT_GrayscaleEffect
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 392: CT_HSLEffect
    Complex {
        attributes: &[
            Attr::optional(None, "hue", 147),
            Attr::optional(None, "sat", 152),
            Attr::optional(None, "lum", 152),
        ],
        content: Content::Empty,
    },
    // 393: CT_InnerShadowEffect
    Complex {
        attributes: &[
            Attr::optional(None, "blurRad", 143),
            Attr::optional(None, "dist", 143),
            Attr::optional(None, "dir", 147),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "scrgbClr", C(318), 1, B(1)),
                            Term::el(NS_A, "srgbClr", C(319), 1, B(1)),
                            Term::el(NS_A, "hslClr", C(320), 1, B(1)),
                            Term::el(NS_A, "sysClr", C(321), 1, B(1)),
                            Term::el(NS_A, "schemeClr", C(322), 1, B(1)),
                            Term::el(NS_A, "prstClr", C(323), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 394: CT_LuminanceEffect
    Complex {
        attributes: &[
            Attr::optional(None, "bright", 152),
            Attr::optional(None, "contrast", 152),
        ],
        content: Content::Empty,
    },
    // 395: CT_OuterShadowEffect
    Complex {
        attributes: &[
            Attr::optional(None, "blurRad", 143),
            Attr::optional(None, "dist", 143),
            Attr::optional(None, "dir", 147),
            Attr::optional(None, "sx", 148),
            Attr::optional(None, "sy", 148),
            Attr::optional(None, "kx", 146),
            Attr::optional(None, "ky", 146),
            Attr::optional(None, "algn", 159),
            Attr::optional(None, "rotWithShape", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "scrgbClr", C(318), 1, B(1)),
                            Term::el(NS_A, "srgbClr", C(319), 1, B(1)),
                            Term::el(NS_A, "hslClr", C(320), 1, B(1)),
                            Term::el(NS_A, "sysClr", C(321), 1, B(1)),
                            Term::el(NS_A, "schemeClr", C(322), 1, B(1)),
                            Term::el(NS_A, "prstClr", C(323), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 396: CT_PresetShadowEffect
    Complex {
        attributes: &[
            Attr::required(None, "prst", 175),
            Attr::optional(None, "dist", 143),
            Attr::optional(None, "dir", 147),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "scrgbClr", C(318), 1, B(1)),
                            Term::el(NS_A, "srgbClr", C(319), 1, B(1)),
                            Term::el(NS_A, "hslClr", C(320), 1, B(1)),
                            Term::el(NS_A, "sysClr", C(321), 1, B(1)),
                            Term::el(NS_A, "schemeClr", C(322), 1, B(1)),
                            Term::el(NS_A, "prstClr", C(323), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 397: CT_ReflectionEffect
    Complex {
        attributes: &[
            Attr::optional(None, "blurRad", 143),
            Attr::optional(None, "stA", 154),
            Attr::optional(None, "stPos", 154),
            Attr::optional(None, "endA", 154),
            Attr::optional(None, "endPos", 154),
            Attr::optional(None, "dist", 143),
            Attr::optional(None, "dir", 147),
            Attr::optional(None, "fadeDir", 147),
            Attr::optional(None, "sx", 148),
            Attr::optional(None, "sy", 148),
            Attr::optional(None, "kx", 146),
            Attr::optional(None, "ky", 146),
            Attr::optional(None, "algn", 159),
            Attr::optional(None, "rotWithShape", 7),
        ],
        content: Content::Empty,
    },
    // 398: CT_RelativeOffsetEffect
    Complex {
        attributes: &[
            Attr::optional(None, "tx", 148),
            Attr::optional(None, "ty", 148),
        ],
        content: Content::Empty,
    },
    // 399: CT_SoftEdgesEffect
    Complex {
        attributes: &[
            Attr::required(None, "rad", 143),
        ],
        content: Content::Empty,
    },
    // 400: CT_TintEffect
    Complex {
        attributes: &[
            Attr::optional(None, "hue", 147),
            Attr::optional(None, "amt", 152),
        ],
        content: Content::Empty,
    },
    // 401: CT_TransformEffect
    Complex {
        attributes: &[
            Attr::optional(None, "sx", 148),
            Attr::optional(None, "sy", 148),
            Attr::optional(None, "kx", 146),
            Attr::optional(None, "ky", 146),
            Attr::optional(None, "tx", 139),
            Attr::optional(None, "ty", 139),
        ],
        content: Content::Empty,
    },
    // 402: CT_NoFillProperties
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 403: CT_SolidColorFillProperties
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "scrgbClr", C(318), 1, B(1)),
                            Term::el(NS_A, "srgbClr", C(319), 1, B(1)),
                            Term::el(NS_A, "hslClr", C(320), 1, B(1)),
                            Term::el(NS_A, "sysClr", C(321), 1, B(1)),
                            Term::el(NS_A, "schemeClr", C(322), 1, B(1)),
                            Term::el(NS_A, "prstClr", C(323), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 404: CT_LinearShadeProperties
    Complex {
        attributes: &[
            Attr::optional(None, "ang", 147),
            Attr::optional(None, "scaled", 7),
        ],
        content: Content::Empty,
    },
    // 405: CT_PathShadeProperties
    Complex {
        attributes: &[
            Attr::optional(None, "path", 176),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "fillToRect", C(331), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 406: CT_GradientStop
    Complex {
        attributes: &[
            Attr::required(None, "pos", 154),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "scrgbClr", C(318), 1, B(1)),
                            Term::el(NS_A, "srgbClr", C(319), 1, B(1)),
                            Term::el(NS_A, "hslClr", C(320), 1, B(1)),
                            Term::el(NS_A, "sysClr", C(321), 1, B(1)),
                            Term::el(NS_A, "schemeClr", C(322), 1, B(1)),
                            Term::el(NS_A, "prstClr", C(323), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 407: CT_GradientStopList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "gs", C(406), 2, U),
                ],
                1, B(1),
            )
        ),
    },
    // 408: CT_GradientFillProperties
    Complex {
        attributes: &[
            Attr::optional(None, "flip", 177),
            Attr::optional(None, "rotWithShape", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "gsLst", C(407), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_A, "lin", C(404), 1, B(1)),
                            Term::el(NS_A, "path", C(405), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_A, "tileRect", C(331), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 409: CT_TileInfoProperties
    Complex {
        attributes: &[
            Attr::optional(None, "tx", 139),
            Attr::optional(None, "ty", 139),
            Attr::optional(None, "sx", 148),
            Attr::optional(None, "sy", 148),
            Attr::optional(None, "flip", 177),
            Attr::optional(None, "algn", 159),
        ],
        content: Content::Empty,
    },
    // 410: CT_StretchInfoProperties
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "fillRect", C(331), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 411: CT_Blip
    Complex {
        attributes: &[
            Attr::optional(NS_R, "embed", 386),
            Attr::optional(NS_R, "link", 386),
            Attr::optional(None, "cstate", 178),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "alphaBiLevel", C(378), 1, B(1)),
                            Term::el(NS_A, "alphaCeiling", C(379), 1, B(1)),
                            Term::el(NS_A, "alphaFloor", C(380), 1, B(1)),
                            Term::el(NS_A, "alphaInv", C(381), 1, B(1)),
                            Term::el(NS_A, "alphaMod", C(420), 1, B(1)),
                            Term::el(NS_A, "alphaModFix", C(382), 1, B(1)),
                            Term::el(NS_A, "alphaRepl", C(384), 1, B(1)),
                            Term::el(NS_A, "biLevel", C(385), 1, B(1)),
                            Term::el(NS_A, "blur", C(386), 1, B(1)),
                            Term::el(NS_A, "clrChange", C(387), 1, B(1)),
                            Term::el(NS_A, "clrRepl", C(388), 1, B(1)),
                            Term::el(NS_A, "duotone", C(389), 1, B(1)),
                            Term::el(NS_A, "fillOverlay", C(417), 1, B(1)),
                            Term::el(NS_A, "grayscl", C(391), 1, B(1)),
                            Term::el(NS_A, "hsl", C(392), 1, B(1)),
                            Term::el(NS_A, "lum", C(394), 1, B(1)),
                            Term::el(NS_A, "tint", C(400), 1, B(1)),
                        ],
                        0, U,
                    ),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 412: CT_BlipFillProperties
    Complex {
        attributes: &[
            Attr::optional(None, "dpi", 16),
            Attr::optional(None, "rotWithShape", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "blip", C(411), 0, B(1)),
                    Term::el(NS_A, "srcRect", C(331), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_A, "tile", C(409), 1, B(1)),
                            Term::el(NS_A, "stretch", C(410), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 413: CT_PatternFillProperties
    Complex {
        attributes: &[
            Attr::optional(None, "prst", 179),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "fgClr", C(332), 0, B(1)),
                    Term::el(NS_A, "bgClr", C(332), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 414: CT_GroupFillProperties
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 415: CT_FillProperties
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "noFill", C(402), 1, B(1)),
                            Term::el(NS_A, "solidFill", C(403), 1, B(1)),
                            Term::el(NS_A, "gradFill", C(408), 1, B(1)),
                            Term::el(NS_A, "blipFill", C(412), 1, B(1)),
                            Term::el(NS_A, "pattFill", C(413), 1, B(1)),
                            Term::el(NS_A, "grpFill", C(414), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 416: CT_FillEffect
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "noFill", C(402), 1, B(1)),
                            Term::el(NS_A, "solidFill", C(403), 1, B(1)),
                            Term::el(NS_A, "gradFill", C(408), 1, B(1)),
                            Term::el(NS_A, "blipFill", C(412), 1, B(1)),
                            Term::el(NS_A, "pattFill", C(413), 1, B(1)),
                            Term::el(NS_A, "grpFill", C(414), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 417: CT_FillOverlayEffect
    Complex {
        attributes: &[
            Attr::required(None, "blend", 180),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "noFill", C(402), 1, B(1)),
                            Term::el(NS_A, "solidFill", C(403), 1, B(1)),
                            Term::el(NS_A, "gradFill", C(408), 1, B(1)),
                            Term::el(NS_A, "blipFill", C(412), 1, B(1)),
                            Term::el(NS_A, "pattFill", C(413), 1, B(1)),
                            Term::el(NS_A, "grpFill", C(414), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 418: CT_EffectReference
    Complex {
        attributes: &[
            Attr::required(None, "ref", 2),
        ],
        content: Content::Empty,
    },
    // 419: CT_EffectContainer
    Complex {
        attributes: &[
            Attr::optional(None, "type", 181),
            Attr::optional(None, "name", 2),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_A, "cont", C(419), 1, B(1)),
                    Term::el(NS_A, "effect", C(418), 1, B(1)),
                    Term::el(NS_A, "alphaBiLevel", C(378), 1, B(1)),
                    Term::el(NS_A, "alphaCeiling", C(379), 1, B(1)),
                    Term::el(NS_A, "alphaFloor", C(380), 1, B(1)),
                    Term::el(NS_A, "alphaInv", C(381), 1, B(1)),
                    Term::el(NS_A, "alphaMod", C(420), 1, B(1)),
                    Term::el(NS_A, "alphaModFix", C(382), 1, B(1)),
                    Term::el(NS_A, "alphaOutset", C(383), 1, B(1)),
                    Term::el(NS_A, "alphaRepl", C(384), 1, B(1)),
                    Term::el(NS_A, "biLevel", C(385), 1, B(1)),
                    Term::el(NS_A, "blend", C(421), 1, B(1)),
                    Term::el(NS_A, "blur", C(386), 1, B(1)),
                    Term::el(NS_A, "clrChange", C(387), 1, B(1)),
                    Term::el(NS_A, "clrRepl", C(388), 1, B(1)),
                    Term::el(NS_A, "duotone", C(389), 1, B(1)),
                    Term::el(NS_A, "fill", C(416), 1, B(1)),
                    Term::el(NS_A, "fillOverlay", C(417), 1, B(1)),
                    Term::el(NS_A, "glow", C(390), 1, B(1)),
                    Term::el(NS_A, "grayscl", C(391), 1, B(1)),
                    Term::el(NS_A, "hsl", C(392), 1, B(1)),
                    Term::el(NS_A, "innerShdw", C(393), 1, B(1)),
                    Term::el(NS_A, "lum", C(394), 1, B(1)),
                    Term::el(NS_A, "outerShdw", C(395), 1, B(1)),
                    Term::el(NS_A, "prstShdw", C(396), 1, B(1)),
                    Term::el(NS_A, "reflection", C(397), 1, B(1)),
                    Term::el(NS_A, "relOff", C(398), 1, B(1)),
                    Term::el(NS_A, "softEdge", C(399), 1, B(1)),
                    Term::el(NS_A, "tint", C(400), 1, B(1)),
                    Term::el(NS_A, "xfrm", C(401), 1, B(1)),
                ],
                0, U,
            )
        ),
    },
    // 420: CT_AlphaModulateEffect
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "cont", C(419), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 421: CT_BlendEffect
    Complex {
        attributes: &[
            Attr::required(None, "blend", 180),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "cont", C(419), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 422: CT_EffectList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "blur", C(386), 0, B(1)),
                    Term::el(NS_A, "fillOverlay", C(417), 0, B(1)),
                    Term::el(NS_A, "glow", C(390), 0, B(1)),
                    Term::el(NS_A, "innerShdw", C(393), 0, B(1)),
                    Term::el(NS_A, "outerShdw", C(395), 0, B(1)),
                    Term::el(NS_A, "prstShdw", C(396), 0, B(1)),
                    Term::el(NS_A, "reflection", C(397), 0, B(1)),
                    Term::el(NS_A, "softEdge", C(399), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 423: CT_EffectProperties
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "effectLst", C(422), 1, B(1)),
                            Term::el(NS_A, "effectDag", C(419), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 424: CT_GeomGuide
    Complex {
        attributes: &[
            Attr::required(None, "name", 184),
            Attr::required(None, "fmla", 185),
        ],
        content: Content::Empty,
    },
    // 425: CT_GeomGuideList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "gd", C(424), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 426: CT_AdjPoint2D
    Complex {
        attributes: &[
            Attr::required(None, "x", 186),
            Attr::required(None, "y", 186),
        ],
        content: Content::Empty,
    },
    // 427: CT_GeomRect
    Complex {
        attributes: &[
            Attr::required(None, "l", 186),
            Attr::required(None, "t", 186),
            Attr::required(None, "r", 186),
            Attr::required(None, "b", 186),
        ],
        content: Content::Empty,
    },
    // 428: CT_XYAdjustHandle
    Complex {
        attributes: &[
            Attr::optional(None, "gdRefX", 184),
            Attr::optional(None, "minX", 186),
            Attr::optional(None, "maxX", 186),
            Attr::optional(None, "gdRefY", 184),
            Attr::optional(None, "minY", 186),
            Attr::optional(None, "maxY", 186),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "pos", C(426), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 429: CT_PolarAdjustHandle
    Complex {
        attributes: &[
            Attr::optional(None, "gdRefR", 184),
            Attr::optional(None, "minR", 186),
            Attr::optional(None, "maxR", 186),
            Attr::optional(None, "gdRefAng", 184),
            Attr::optional(None, "minAng", 187),
            Attr::optional(None, "maxAng", 187),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "pos", C(426), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 430: CT_ConnectionSite
    Complex {
        attributes: &[
            Attr::required(None, "ang", 187),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "pos", C(426), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 431: CT_AdjustHandleList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_A, "ahXY", C(428), 1, B(1)),
                    Term::el(NS_A, "ahPolar", C(429), 1, B(1)),
                ],
                0, U,
            )
        ),
    },
    // 432: CT_ConnectionSiteList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "cxn", C(430), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 433: CT_Connection
    Complex {
        attributes: &[
            Attr::required(None, "id", 161),
            Attr::required(None, "idx", 16),
        ],
        content: Content::Empty,
    },
    // 434: CT_Path2DMoveTo
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "pt", C(426), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 435: CT_Path2DLineTo
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "pt", C(426), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 436: CT_Path2DArcTo
    Complex {
        attributes: &[
            Attr::required(None, "wR", 186),
            Attr::required(None, "hR", 186),
            Attr::required(None, "stAng", 187),
            Attr::required(None, "swAng", 187),
        ],
        content: Content::Empty,
    },
    // 437: CT_Path2DQuadBezierTo
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "pt", C(426), 2, B(2)),
                ],
                1, B(1),
            )
        ),
    },
    // 438: CT_Path2DCubicBezierTo
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "pt", C(426), 3, B(3)),
                ],
                1, B(1),
            )
        ),
    },
    // 439: CT_Path2DClose
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 440: CT_Path2D
    Complex {
        attributes: &[
            Attr::optional(None, "w", 143),
            Attr::optional(None, "h", 143),
            Attr::optional(None, "fill", 188),
            Attr::optional(None, "stroke", 7),
            Attr::optional(None, "extrusionOk", 7),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_A, "close", C(439), 1, B(1)),
                    Term::el(NS_A, "moveTo", C(434), 1, B(1)),
                    Term::el(NS_A, "lnTo", C(435), 1, B(1)),
                    Term::el(NS_A, "arcTo", C(436), 1, B(1)),
                    Term::el(NS_A, "quadBezTo", C(437), 1, B(1)),
                    Term::el(NS_A, "cubicBezTo", C(438), 1, B(1)),
                ],
                0, U,
            )
        ),
    },
    // 441: CT_Path2DList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "path", C(440), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 442: CT_PresetGeometry2D
    Complex {
        attributes: &[
            Attr::required(None, "prst", 182),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "avLst", C(425), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 443: CT_PresetTextShape
    Complex {
        attributes: &[
            Attr::required(None, "prst", 183),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "avLst", C(425), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 444: CT_CustomGeometry2D
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "avLst", C(425), 0, B(1)),
                    Term::el(NS_A, "gdLst", C(425), 0, B(1)),
                    Term::el(NS_A, "ahLst", C(431), 0, B(1)),
                    Term::el(NS_A, "cxnLst", C(432), 0, B(1)),
                    Term::el(NS_A, "rect", C(427), 0, B(1)),
                    Term::el(NS_A, "pathLst", C(441), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 445: CT_LineEndProperties
    Complex {
        attributes: &[
            Attr::optional(None, "type", 189),
            Attr::optional(None, "w", 190),
            Attr::optional(None, "len", 191),
        ],
        content: Content::Empty,
    },
    // 446: CT_LineJoinBevel
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 447: CT_LineJoinRound
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 448: CT_LineJoinMiterProperties
    Complex {
        attributes: &[
            Attr::optional(None, "lim", 150),
        ],
        content: Content::Empty,
    },
    // 449: CT_PresetLineDashProperties
    Complex {
        attributes: &[
            Attr::optional(None, "val", 192),
        ],
        content: Content::Empty,
    },
    // 450: CT_DashStop
    Complex {
        attributes: &[
            Attr::required(None, "d", 150),
            Attr::required(None, "sp", 150),
        ],
        content: Content::Empty,
    },
    // 451: CT_DashStopList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "ds", C(450), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 452: CT_LineProperties
    Complex {
        attributes: &[
            Attr::optional(None, "w", 194),
            Attr::optional(None, "cap", 193),
            Attr::optional(None, "cmpd", 196),
            Attr::optional(None, "algn", 195),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "noFill", C(402), 1, B(1)),
                            Term::el(NS_A, "solidFill", C(403), 1, B(1)),
                            Term::el(NS_A, "gradFill", C(408), 1, B(1)),
                            Term::el(NS_A, "pattFill", C(413), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_A, "prstDash", C(449), 1, B(1)),
                            Term::el(NS_A, "custDash", C(451), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_A, "round", C(447), 1, B(1)),
                            Term::el(NS_A, "bevel", C(446), 1, B(1)),
                            Term::el(NS_A, "miter", C(448), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_A, "headEnd", C(445), 0, B(1)),
                    Term::el(NS_A, "tailEnd", C(445), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 453: CT_ShapeProperties
    Complex {
        attributes: &[
            Attr::optional(None, "bwMode", 160),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "xfrm", C(326), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_A, "custGeom", C(444), 1, B(1)),
                            Term::el(NS_A, "prstGeom", C(442), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_A, "noFill", C(402), 1, B(1)),
                            Term::el(NS_A, "solidFill", C(403), 1, B(1)),
                            Term::el(NS_A, "gradFill", C(408), 1, B(1)),
                            Term::el(NS_A, "blipFill", C(412), 1, B(1)),
                            Term::el(NS_A, "pattFill", C(413), 1, B(1)),
                            Term::el(NS_A, "grpFill", C(414), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_A, "ln", C(452), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_A, "effectLst", C(422), 1, B(1)),
                            Term::el(NS_A, "effectDag", C(419), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_A, "scene3d", C(373), 0, B(1)),
                    Term::el(NS_A, "sp3d", C(376), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 454: CT_GroupShapeProperties
    Complex {
        attributes: &[
            Attr::optional(None, "bwMode", 160),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "xfrm", C(327), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_A, "noFill", C(402), 1, B(1)),
                            Term::el(NS_A, "solidFill", C(403), 1, B(1)),
                            Term::el(NS_A, "gradFill", C(408), 1, B(1)),
                            Term::el(NS_A, "blipFill", C(412), 1, B(1)),
                            Term::el(NS_A, "pattFill", C(413), 1, B(1)),
                            Term::el(NS_A, "grpFill", C(414), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_A, "effectLst", C(422), 1, B(1)),
                            Term::el(NS_A, "effectDag", C(419), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_A, "scene3d", C(373), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 455: CT_StyleMatrixReference
    Complex {
        attributes: &[
            Attr::required(None, "idx", 136),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "scrgbClr", C(318), 1, B(1)),
                            Term::el(NS_A, "srgbClr", C(319), 1, B(1)),
                            Term::el(NS_A, "hslClr", C(320), 1, B(1)),
                            Term::el(NS_A, "sysClr", C(321), 1, B(1)),
                            Term::el(NS_A, "schemeClr", C(322), 1, B(1)),
                            Term::el(NS_A, "prstClr", C(323), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 456: CT_FontReference
    Complex {
        attributes: &[
            Attr::required(None, "idx", 137),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "scrgbClr", C(318), 1, B(1)),
                            Term::el(NS_A, "srgbClr", C(319), 1, B(1)),
                            Term::el(NS_A, "hslClr", C(320), 1, B(1)),
                            Term::el(NS_A, "sysClr", C(321), 1, B(1)),
                            Term::el(NS_A, "schemeClr", C(322), 1, B(1)),
                            Term::el(NS_A, "prstClr", C(323), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 457: CT_ShapeStyle
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "lnRef", C(455), 1, B(1)),
                    Term::el(NS_A, "fillRef", C(455), 1, B(1)),
                    Term::el(NS_A, "effectRef", C(455), 1, B(1)),
                    Term::el(NS_A, "fontRef", C(456), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 458: CT_DefaultShapeDefinition
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "spPr", C(453), 1, B(1)),
                    Term::el(NS_A, "bodyPr", C(490), 1, B(1)),
                    Term::el(NS_A, "lstStyle", C(486), 1, B(1)),
                    Term::el(NS_A, "style", C(457), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 459: CT_ObjectStyleDefaults
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "spDef", C(458), 0, B(1)),
                    Term::el(NS_A, "lnDef", C(458), 0, B(1)),
                    Term::el(NS_A, "txDef", C(458), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 460: CT_EmptyElement
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 461: CT_ColorMapping
    Complex {
        attributes: &[
            Attr::required(None, "bg1", 138),
            Attr::required(None, "tx1", 138),
            Attr::required(None, "bg2", 138),
            Attr::required(None, "tx2", 138),
            Attr::required(None, "accent1", 138),
            Attr::required(None, "accent2", 138),
            Attr::required(None, "accent3", 138),
            Attr::required(None, "accent4", 138),
            Attr::required(None, "accent5", 138),
            Attr::required(None, "accent6", 138),
            Attr::required(None, "hlink", 138),
            Attr::required(None, "folHlink", 138),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 462: CT_ColorMappingOverride
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "masterClrMapping", C(460), 1, B(1)),
                            Term::el(NS_A, "overrideClrMapping", C(461), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 463: CT_ColorSchemeAndMapping
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "clrScheme", C(290), 1, B(1)),
                    Term::el(NS_A, "clrMap", C(461), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 464: CT_ColorSchemeList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "extraClrScheme", C(463), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 465: CT_OfficeStyleSheet
    Complex {
        attributes: &[
            Attr::optional(None, "name", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "themeElements", C(302), 1, B(1)),
                    Term::el(NS_A, "objectDefaults", C(459), 0, B(1)),
                    Term::el(NS_A, "extraClrSchemeLst", C(464), 0, B(1)),
                    Term::el(NS_A, "custClrLst", C(293), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 466: CT_BaseStylesOverride
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "clrScheme", C(290), 0, B(1)),
                    Term::el(NS_A, "fontScheme", C(296), 0, B(1)),
                    Term::el(NS_A, "fmtScheme", C(301), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 467: CT_ClipboardStyleSheet
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "themeElements", C(302), 1, B(1)),
                    Term::el(NS_A, "clrMap", C(461), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 468: CT_TableCellProperties
    Complex {
        attributes: &[
            Attr::optional(None, "marL", 141),
            Attr::optional(None, "marR", 141),
            Attr::optional(None, "marT", 141),
            Attr::optional(None, "marB", 141),
            Attr::optional(None, "vert", 202),
            Attr::optional(None, "anchor", 199),
            Attr::optional(None, "anchorCtr", 7),
            Attr::optional(None, "horzOverflow", 201),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "lnL", C(452), 0, B(1)),
                    Term::el(NS_A, "lnR", C(452), 0, B(1)),
                    Term::el(NS_A, "lnT", C(452), 0, B(1)),
                    Term::el(NS_A, "lnB", C(452), 0, B(1)),
                    Term::el(NS_A, "lnTlToBr", C(452), 0, B(1)),
                    Term::el(NS_A, "lnBlToTr", C(452), 0, B(1)),
                    Term::el(NS_A, "cell3D", C(476), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_A, "noFill", C(402), 1, B(1)),
                            Term::el(NS_A, "solidFill", C(403), 1, B(1)),
                            Term::el(NS_A, "gradFill", C(408), 1, B(1)),
                            Term::el(NS_A, "blipFill", C(412), 1, B(1)),
                            Term::el(NS_A, "pattFill", C(413), 1, B(1)),
                            Term::el(NS_A, "grpFill", C(414), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_A, "headers", C(469), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 469: CT_Headers
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "header", S(1), 1, B(1)),
                ],
                0, U,
            )
        ),
    },
    // 470: CT_TableCol
    Complex {
        attributes: &[
            Attr::required(None, "w", 139),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 471: CT_TableGrid
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "gridCol", C(470), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 472: CT_TableCell
    Complex {
        attributes: &[
            Attr::optional(None, "rowSpan", 12),
            Attr::optional(None, "gridSpan", 12),
            Attr::optional(None, "hMerge", 7),
            Attr::optional(None, "vMerge", 7),
            Attr::optional(None, "id", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "txBody", C(491), 0, B(1)),
                    Term::el(NS_A, "tcPr", C(468), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 473: CT_TableRow
    Complex {
        attributes: &[
            Attr::required(None, "h", 139),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "tc", C(472), 0, U),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 474: CT_TableProperties
    Complex {
        attributes: &[
            Attr::optional(None, "rtl", 7),
            Attr::optional(None, "firstRow", 7),
            Attr::optional(None, "firstCol", 7),
            Attr::optional(None, "lastRow", 7),
            Attr::optional(None, "lastCol", 7),
            Attr::optional(None, "bandRow", 7),
            Attr::optional(None, "bandCol", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "noFill", C(402), 1, B(1)),
                            Term::el(NS_A, "solidFill", C(403), 1, B(1)),
                            Term::el(NS_A, "gradFill", C(408), 1, B(1)),
                            Term::el(NS_A, "blipFill", C(412), 1, B(1)),
                            Term::el(NS_A, "pattFill", C(413), 1, B(1)),
                            Term::el(NS_A, "grpFill", C(414), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_A, "effectLst", C(422), 1, B(1)),
                            Term::el(NS_A, "effectDag", C(419), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_A, "tableStyle", C(483), 1, B(1)),
                            Term::el(NS_A, "tableStyleId", S(395), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 475: CT_Table
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "tblPr", C(474), 0, B(1)),
                    Term::el(NS_A, "tblGrid", C(471), 1, B(1)),
                    Term::el(NS_A, "tr", C(473), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 476: CT_Cell3D
    Complex {
        attributes: &[
            Attr::optional(None, "prstMaterial", 174),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "bevel", C(375), 1, B(1)),
                    Term::el(NS_A, "lightRig", C(372), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 477: CT_ThemeableLineStyle
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_A, "ln", C(452), 1, B(1)),
                    Term::el(NS_A, "lnRef", C(455), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 478: CT_TableStyleTextStyle
    Complex {
        attributes: &[
            Attr::optional(None, "b", 198),
            Attr::optional(None, "i", 198),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "font", C(294), 1, B(1)),
                            Term::el(NS_A, "fontRef", C(456), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_A, "scrgbClr", C(318), 1, B(1)),
                            Term::el(NS_A, "srgbClr", C(319), 1, B(1)),
                            Term::el(NS_A, "hslClr", C(320), 1, B(1)),
                            Term::el(NS_A, "sysClr", C(321), 1, B(1)),
                            Term::el(NS_A, "schemeClr", C(322), 1, B(1)),
                            Term::el(NS_A, "prstClr", C(323), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 479: CT_TableCellBorderStyle
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "left", C(477), 0, B(1)),
                    Term::el(NS_A, "right", C(477), 0, B(1)),
                    Term::el(NS_A, "top", C(477), 0, B(1)),
                    Term::el(NS_A, "bottom", C(477), 0, B(1)),
                    Term::el(NS_A, "insideH", C(477), 0, B(1)),
                    Term::el(NS_A, "insideV", C(477), 0, B(1)),
                    Term::el(NS_A, "tl2br", C(477), 0, B(1)),
                    Term::el(NS_A, "tr2bl", C(477), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 480: CT_TableBackgroundStyle
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "fill", C(415), 1, B(1)),
                            Term::el(NS_A, "fillRef", C(455), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_A, "effect", C(423), 1, B(1)),
                            Term::el(NS_A, "effectRef", C(455), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 481: CT_TableStyleCellStyle
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "tcBdr", C(479), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_A, "fill", C(415), 1, B(1)),
                            Term::el(NS_A, "fillRef", C(455), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_A, "cell3D", C(476), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 482: CT_TablePartStyle
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "tcTxStyle", C(478), 0, B(1)),
                    Term::el(NS_A, "tcStyle", C(481), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 483: CT_TableStyle
    Complex {
        attributes: &[
            Attr::required(None, "styleId", 395),
            Attr::required(None, "styleName", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "tblBg", C(480), 0, B(1)),
                    Term::el(NS_A, "wholeTbl", C(482), 0, B(1)),
                    Term::el(NS_A, "band1H", C(482), 0, B(1)),
                    Term::el(NS_A, "band2H", C(482), 0, B(1)),
                    Term::el(NS_A, "band1V", C(482), 0, B(1)),
                    Term::el(NS_A, "band2V", C(482), 0, B(1)),
                    Term::el(NS_A, "lastCol", C(482), 0, B(1)),
                    Term::el(NS_A, "firstCol", C(482), 0, B(1)),
                    Term::el(NS_A, "lastRow", C(482), 0, B(1)),
                    Term::el(NS_A, "seCell", C(482), 0, B(1)),
                    Term::el(NS_A, "swCell", C(482), 0, B(1)),
                    Term::el(NS_A, "firstRow", C(482), 0, B(1)),
                    Term::el(NS_A, "neCell", C(482), 0, B(1)),
                    Term::el(NS_A, "nwCell", C(482), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 484: CT_TableStyleList
    Complex {
        attributes: &[
            Attr::required(None, "def", 395),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "tblStyle", C(483), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 485: CT_TextParagraph
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "pPr", C(513), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_A, "r", C(515), 1, B(1)),
                            Term::el(NS_A, "br", C(511), 1, B(1)),
                            Term::el(NS_A, "fld", C(514), 1, B(1)),
                        ],
                        0, U,
                    ),
                    Term::el(NS_A, "endParaRPr", C(505), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 486: CT_TextListStyle
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "defPPr", C(513), 0, B(1)),
                    Term::el(NS_A, "lvl1pPr", C(513), 0, B(1)),
                    Term::el(NS_A, "lvl2pPr", C(513), 0, B(1)),
                    Term::el(NS_A, "lvl3pPr", C(513), 0, B(1)),
                    Term::el(NS_A, "lvl4pPr", C(513), 0, B(1)),
                    Term::el(NS_A, "lvl5pPr", C(513), 0, B(1)),
                    Term::el(NS_A, "lvl6pPr", C(513), 0, B(1)),
                    Term::el(NS_A, "lvl7pPr", C(513), 0, B(1)),
                    Term::el(NS_A, "lvl8pPr", C(513), 0, B(1)),
                    Term::el(NS_A, "lvl9pPr", C(513), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 487: CT_TextNormalAutofit
    Complex {
        attributes: &[
            Attr::optional(None, "fontScale", 205),
            Attr::optional(None, "lnSpcReduction", 222),
        ],
        content: Content::Empty,
    },
    // 488: CT_TextShapeAutofit
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 489: CT_TextNoAutofit
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 490: CT_TextBodyProperties
    Complex {
        attributes: &[
            Attr::optional(None, "rot", 145),
            Attr::optional(None, "spcFirstLastPara", 7),
            Attr::optional(None, "vertOverflow", 200),
            Attr::optional(None, "horzOverflow", 201),
            Attr::optional(None, "vert", 202),
            Attr::optional(None, "wrap", 203),
            Attr::optional(None, "lIns", 141),
            Attr::optional(None, "tIns", 141),
            Attr::optional(None, "rIns", 141),
            Attr::optional(None, "bIns", 141),
            Attr::optional(None, "numCol", 204),
            Attr::optional(None, "spcCol", 144),
            Attr::optional(None, "rtlCol", 7),
            Attr::optional(None, "fromWordArt", 7),
            Attr::optional(None, "anchor", 199),
            Attr::optional(None, "anchorCtr", 7),
            Attr::optional(None, "forceAA", 7),
            Attr::optional(None, "upright", 7),
            Attr::optional(None, "compatLnSpc", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "prstTxWarp", C(443), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_A, "noAutofit", C(489), 1, B(1)),
                            Term::el(NS_A, "normAutofit", C(487), 1, B(1)),
                            Term::el(NS_A, "spAutoFit", C(488), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_A, "scene3d", C(373), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_A, "sp3d", C(376), 1, B(1)),
                            Term::el(NS_A, "flatTx", C(377), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 491: CT_TextBody
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "bodyPr", C(490), 1, B(1)),
                    Term::el(NS_A, "lstStyle", C(486), 0, B(1)),
                    Term::el(NS_A, "p", C(485), 1, U),
                ],
                1, B(1),
            )
        ),
    },
    // 492: CT_TextBulletColorFollowText
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 493: CT_TextBulletSizeFollowText
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 494: CT_TextBulletSizePercent
    Complex {
        attributes: &[
            Attr::required(None, "val", 210),
        ],
        content: Content::Empty,
    },
    // 495: CT_TextBulletSizePoint
    Complex {
        attributes: &[
            Attr::required(None, "val", 215),
        ],
        content: Content::Empty,
    },
    // 496: CT_TextBulletTypefaceFollowText
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 497: CT_TextAutonumberBullet
    Complex {
        attributes: &[
            Attr::required(None, "type", 208),
            Attr::optional(None, "startAt", 207),
        ],
        content: Content::Empty,
    },
    // 498: CT_TextCharBullet
    Complex {
        attributes: &[
            Attr::required(None, "char", 1),
        ],
        content: Content::Empty,
    },
    // 499: CT_TextBlipBullet
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "blip", C(411), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 500: CT_TextNoBullet
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 501: CT_TextFont
    Complex {
        attributes: &[
            Attr::required(None, "typeface", 216),
            Attr::optional(None, "panose", 389),
            Attr::optional(None, "pitchFamily", 217),
            Attr::optional(None, "charset", 14),
        ],
        content: Content::Empty,
    },
    // 502: CT_TextUnderlineLineFollowText
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 503: CT_TextUnderlineFillFollowText
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 504: CT_TextUnderlineFillGroupWrapper
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_A, "noFill", C(402), 1, B(1)),
                    Term::el(NS_A, "solidFill", C(403), 1, B(1)),
                    Term::el(NS_A, "gradFill", C(408), 1, B(1)),
                    Term::el(NS_A, "blipFill", C(412), 1, B(1)),
                    Term::el(NS_A, "pattFill", C(413), 1, B(1)),
                    Term::el(NS_A, "grpFill", C(414), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 505: CT_TextCharacterProperties
    Complex {
        attributes: &[
            Attr::optional(None, "kumimoji", 7),
            Attr::optional(None, "lang", 387),
            Attr::optional(None, "altLang", 387),
            Attr::optional(None, "sz", 215),
            Attr::optional(None, "b", 7),
            Attr::optional(None, "i", 7),
            Attr::optional(None, "u", 218),
            Attr::optional(None, "strike", 219),
            Attr::optional(None, "kern", 214),
            Attr::optional(None, "cap", 220),
            Attr::optional(None, "spc", 212),
            Attr::optional(None, "normalizeH", 7),
            Attr::optional(None, "baseline", 148),
            Attr::optional(None, "noProof", 7),
            Attr::optional(None, "dirty", 7),
            Attr::optional(None, "err", 7),
            Attr::optional(None, "smtClean", 7),
            Attr::optional(None, "smtId", 16),
            Attr::optional(None, "bmk", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "ln", C(452), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_A, "noFill", C(402), 1, B(1)),
                            Term::el(NS_A, "solidFill", C(403), 1, B(1)),
                            Term::el(NS_A, "gradFill", C(408), 1, B(1)),
                            Term::el(NS_A, "blipFill", C(412), 1, B(1)),
                            Term::el(NS_A, "pattFill", C(413), 1, B(1)),
                            Term::el(NS_A, "grpFill", C(414), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_A, "effectLst", C(422), 1, B(1)),
                            Term::el(NS_A, "effectDag", C(419), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_A, "highlight", C(332), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_A, "uLnTx", C(502), 1, B(1)),
                            Term::el(NS_A, "uLn", C(452), 0, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_A, "uFillTx", C(503), 1, B(1)),
                            Term::el(NS_A, "uFill", C(504), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_A, "latin", C(501), 0, B(1)),
                    Term::el(NS_A, "ea", C(501), 0, B(1)),
                    Term::el(NS_A, "cs", C(501), 0, B(1)),
                    Term::el(NS_A, "sym", C(501), 0, B(1)),
                    Term::el(NS_A, "hlinkClick", C(335), 0, B(1)),
                    Term::el(NS_A, "hlinkMouseOver", C(335), 0, B(1)),
                    Term::el(NS_A, "rtl", C(506), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 506: CT_Boolean
    Complex {
        attributes: &[
            Attr::optional(None, "val", 396),
        ],
        content: Content::Empty,
    },
    // 507: CT_TextSpacingPercent
    Complex {
        attributes: &[
            Attr::required(None, "val", 222),
        ],
        content: Content::Empty,
    },
    // 508: CT_TextSpacingPoint
    Complex {
        attributes: &[
            Attr::required(None, "val", 221),
        ],
        content: Content::Empty,
    },
    // 509: CT_TextTabStop
    Complex {
        attributes: &[
            Attr::optional(None, "pos", 141),
            Attr::optional(None, "algn", 226),
        ],
        content: Content::Empty,
    },
    // 510: CT_TextTabStopList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "tab", C(509), 0, B(32)),
                ],
                1, B(1),
            )
        ),
    },
    // 511: CT_TextLineBreak
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "rPr", C(505), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 512: CT_TextSpacing
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_A, "spcPct", C(507), 1, B(1)),
                    Term::el(NS_A, "spcPts", C(508), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 513: CT_TextParagraphProperties
    Complex {
        attributes: &[
            Attr::optional(None, "marL", 224),
            Attr::optional(None, "marR", 224),
            Attr::optional(None, "lvl", 229),
            Attr::optional(None, "indent", 225),
            Attr::optional(None, "algn", 227),
            Attr::optional(None, "defTabSz", 141),
            Attr::optional(None, "rtl", 7),
            Attr::optional(None, "eaLnBrk", 7),
            Attr::optional(None, "fontAlgn", 228),
            Attr::optional(None, "latinLnBrk", 7),
            Attr::optional(None, "hangingPunct", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "lnSpc", C(512), 0, B(1)),
                    Term::el(NS_A, "spcBef", C(512), 0, B(1)),
                    Term::el(NS_A, "spcAft", C(512), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_A, "buClrTx", C(492), 1, B(1)),
                            Term::el(NS_A, "buClr", C(332), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_A, "buSzTx", C(493), 1, B(1)),
                            Term::el(NS_A, "buSzPct", C(494), 1, B(1)),
                            Term::el(NS_A, "buSzPts", C(495), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_A, "buFontTx", C(496), 1, B(1)),
                            Term::el(NS_A, "buFont", C(501), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_A, "buNone", C(500), 1, B(1)),
                            Term::el(NS_A, "buAutoNum", C(497), 1, B(1)),
                            Term::el(NS_A, "buChar", C(498), 1, B(1)),
                            Term::el(NS_A, "buBlip", C(499), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_A, "tabLst", C(510), 0, B(1)),
                    Term::el(NS_A, "defRPr", C(505), 0, B(1)),
                    Term::el(NS_A, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 514: CT_TextField
    Complex {
        attributes: &[
            Attr::required(None, "id", 395),
            Attr::optional(None, "type", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "rPr", C(505), 0, B(1)),
                    Term::el(NS_A, "pPr", C(513), 0, B(1)),
                    Term::el(NS_A, "t", S(1), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 515: CT_RegularTextRun
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_A, "rPr", C(505), 0, B(1)),
                    Term::el(NS_A, "t", S(1), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 516: CT_EffectExtent
    Complex {
        attributes: &[
            Attr::required(None, "l", 139),
            Attr::required(None, "t", 139),
            Attr::required(None, "r", 139),
            Attr::required(None, "b", 139),
        ],
        content: Content::Empty,
    },
    // 517: CT_Inline
    Complex {
        attributes: &[
            Attr::optional(None, "distT", 230),
            Attr::optional(None, "distB", 230),
            Attr::optional(None, "distL", 230),
            Attr::optional(None, "distR", 230),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_WP, "extent", C(312), 1, B(1)),
                    Term::el(NS_WP, "effectExtent", C(516), 0, B(1)),
                    Term::el(NS_WP, "docPr", C(342), 1, B(1)),
                    Term::el(NS_WP, "cNvGraphicFramePr", C(347), 0, B(1)),
                    Term::el(NS_A, "graphic", C(350), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 518: CT_WrapPath
    Complex {
        attributes: &[
            Attr::optional(None, "edited", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_WP, "start", C(311), 1, B(1)),
                    Term::el(NS_WP, "lineTo", C(311), 2, U),
                ],
                1, B(1),
            )
        ),
    },
    // 519: CT_WrapNone
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 520: CT_WrapSquare
    Complex {
        attributes: &[
            Attr::required(None, "wrapText", 231),
            Attr::optional(None, "distT", 230),
            Attr::optional(None, "distB", 230),
            Attr::optional(None, "distL", 230),
            Attr::optional(None, "distR", 230),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_WP, "effectExtent", C(516), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 521: CT_WrapTight
    Complex {
        attributes: &[
            Attr::required(None, "wrapText", 231),
            Attr::optional(None, "distL", 230),
            Attr::optional(None, "distR", 230),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_WP, "wrapPolygon", C(518), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 522: CT_WrapThrough
    Complex {
        attributes: &[
            Attr::required(None, "wrapText", 231),
            Attr::optional(None, "distL", 230),
            Attr::optional(None, "distR", 230),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_WP, "wrapPolygon", C(518), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 523: CT_WrapTopBottom
    Complex {
        attributes: &[
            Attr::optional(None, "distT", 230),
            Attr::optional(None, "distB", 230),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_WP, "effectExtent", C(516), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 524: CT_PosH
    Complex {
        attributes: &[
            Attr::required(None, "relativeFrom", 234),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_WP, "align", S(233), 1, B(1)),
                            Term::el(NS_WP, "posOffset", S(232), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 525: CT_PosV
    Complex {
        attributes: &[
            Attr::required(None, "relativeFrom", 236),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_WP, "align", S(235), 1, B(1)),
                            Term::el(NS_WP, "posOffset", S(232), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 526: CT_Anchor
    Complex {
        attributes: &[
            Attr::optional(None, "distT", 230),
            Attr::optional(None, "distB", 230),
            Attr::optional(None, "distL", 230),
            Attr::optional(None, "distR", 230),
            Attr::optional(None, "simplePos", 7),
            Attr::required(None, "relativeHeight", 16),
            Attr::required(None, "behindDoc", 7),
            Attr::required(None, "locked", 7),
            Attr::required(None, "layoutInCell", 7),
            Attr::optional(None, "hidden", 7),
            Attr::required(None, "allowOverlap", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_WP, "simplePos", C(311), 1, B(1)),
                    Term::el(NS_WP, "positionH", C(524), 1, B(1)),
                    Term::el(NS_WP, "positionV", C(525), 1, B(1)),
                    Term::el(NS_WP, "extent", C(312), 1, B(1)),
                    Term::el(NS_WP, "effectExtent", C(516), 0, B(1)),
                    Term::seq(
                        &[
                            Term::choice(
                                &[
                                    Term::el(NS_WP, "wrapNone", C(519), 1, B(1)),
                                    Term::el(NS_WP, "wrapSquare", C(520), 1, B(1)),
                                    Term::el(NS_WP, "wrapTight", C(521), 1, B(1)),
                                    Term::el(NS_WP, "wrapThrough", C(522), 1, B(1)),
                                    Term::el(NS_WP, "wrapTopAndBottom", C(523), 1, B(1)),
                                ],
                                1, B(1),
                            ),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_WP, "docPr", C(342), 1, B(1)),
                    Term::el(NS_WP, "cNvGraphicFramePr", C(347), 0, B(1)),
                    Term::el(NS_A, "graphic", C(350), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 527: CT_TxbxContent
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::choice(
                        &[
                            Term::choice(
                                &[
                                    Term::el(NS_W, "customXml", C(159), 1, B(1)),
                                    Term::el(NS_W, "sdt", C(152), 1, B(1)),
                                    Term::el(NS_W, "p", C(164), 0, U),
                                    Term::el(NS_W, "tbl", C(192), 0, U),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                            Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                            Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                                    Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                                    Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                                    Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                                    Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                                    Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                                    Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                                ],
                                                0, U,
                                            ),
                                            Term::el(NS_W, "ins", C(67), 0, B(1)),
                                            Term::el(NS_W, "del", C(67), 0, B(1)),
                                            Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                            Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                                    Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                                ],
                                                0, U,
                                            ),
                                        ],
                                        0, U,
                                    ),
                                ],
                                0, U,
                            ),
                        ],
                        0, U,
                    ),
                    Term::el(NS_W, "altChunk", C(127), 0, U),
                ],
                1, U,
            )
        ),
    },
    // 528: CT_TextboxInfo
    Complex {
        attributes: &[
            Attr::optional(None, "id", 17),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_WP, "txbxContent", C(527), 1, B(1)),
                    Term::el(NS_WP, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 529: CT_LinkedTextboxInformation
    Complex {
        attributes: &[
            Attr::required(None, "id", 17),
            Attr::required(None, "seq", 17),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_WP, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 530: CT_WordprocessingShape
    Complex {
        attributes: &[
            Attr::optional(None, "normalEastAsianFlow", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_WP, "cNvPr", C(342), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_WP, "cNvSpPr", C(343), 1, B(1)),
                            Term::el(NS_WP, "cNvCnPr", C(344), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_WP, "spPr", C(453), 1, B(1)),
                    Term::el(NS_WP, "style", C(457), 0, B(1)),
                    Term::el(NS_WP, "extLst", C(324), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_WP, "txbx", C(528), 1, B(1)),
                            Term::el(NS_WP, "linkedTxbx", C(529), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_WP, "bodyPr", C(490), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 531: CT_GraphicFrame
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_WP, "cNvPr", C(342), 1, B(1)),
                    Term::el(NS_WP, "cNvFrPr", C(347), 1, B(1)),
                    Term::el(NS_WP, "xfrm", C(326), 1, B(1)),
                    Term::el(NS_A, "graphic", C(350), 1, B(1)),
                    Term::el(NS_WP, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 532: CT_WordprocessingContentPartNonVisual
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_WP, "cNvPr", C(342), 0, B(1)),
                    Term::el(NS_WP, "cNvContentPartPr", C(348), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 533: CT_WordprocessingContentPart
    Complex {
        attributes: &[
            Attr::optional(None, "bwMode", 160),
            Attr::required(NS_R, "id", 386),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_WP, "nvContentPartPr", C(532), 0, B(1)),
                    Term::el(NS_WP, "xfrm", C(326), 0, B(1)),
                    Term::el(NS_WP, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 534: CT_WordprocessingGroup
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_WP, "cNvPr", C(342), 0, B(1)),
                    Term::el(NS_WP, "cNvGrpSpPr", C(346), 1, B(1)),
                    Term::el(NS_WP, "grpSpPr", C(454), 1, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_WP, "wsp", C(530), 1, B(1)),
                            Term::el(NS_WP, "grpSp", C(534), 1, B(1)),
                            Term::el(NS_WP, "graphicFrame", C(531), 1, B(1)),
                            Term::el(NS_PIC, "pic", C(537), 1, B(1)),
                            Term::el(NS_WP, "contentPart", C(533), 1, B(1)),
                        ],
                        0, U,
                    ),
                    Term::el(NS_WP, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 535: CT_WordprocessingCanvas
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_WP, "bg", C(357), 0, B(1)),
                    Term::el(NS_WP, "whole", C(358), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_WP, "wsp", C(530), 1, B(1)),
                            Term::el(NS_PIC, "pic", C(537), 1, B(1)),
                            Term::el(NS_WP, "contentPart", C(533), 1, B(1)),
                            Term::el(NS_WP, "wgp", C(534), 1, B(1)),
                            Term::el(NS_WP, "graphicFrame", C(531), 1, B(1)),
                        ],
                        0, U,
                    ),
                    Term::el(NS_WP, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 536: CT_PictureNonVisual
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_PIC, "cNvPr", C(342), 1, B(1)),
                    Term::el(NS_PIC, "cNvPicPr", C(345), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 537: CT_Picture
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_PIC, "nvPicPr", C(536), 1, B(1)),
                    Term::el(NS_PIC, "blipFill", C(412), 1, B(1)),
                    Term::el(NS_PIC, "spPr", C(453), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 538: CT_Boolean
    Complex {
        attributes: &[
            Attr::optional(None, "val", 7),
        ],
        content: Content::Empty,
    },
    // 539: CT_Double
    Complex {
        attributes: &[
            Attr::required(None, "val", 20),
        ],
        content: Content::Empty,
    },
    // 540: CT_UnsignedInt
    Complex {
        attributes: &[
            Attr::required(None, "val", 16),
        ],
        content: Content::Empty,
    },
    // 541: CT_RelId
    Complex {
        attributes: &[
            Attr::required(NS_R, "id", 386),
        ],
        content: Content::Empty,
    },
    // 542: CT_Extension
    Complex {
        attributes: &[
            Attr::optional(None, "uri", 2),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::any(Namespaces::Any, Process::Lax, 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 543: CT_ExtensionList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "ext", C(542), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 544: CT_NumVal
    Complex {
        attributes: &[
            Attr::required(None, "idx", 16),
            Attr::optional(None, "formatCode", 405),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "v", S(405), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 545: CT_NumData
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "formatCode", S(405), 0, B(1)),
                    Term::el(NS_C, "ptCount", C(540), 0, B(1)),
                    Term::el(NS_C, "pt", C(544), 0, U),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 546: CT_NumRef
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "f", S(1), 1, B(1)),
                    Term::el(NS_C, "numCache", C(545), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 547: CT_NumDataSource
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_C, "numRef", C(546), 1, B(1)),
                            Term::el(NS_C, "numLit", C(545), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 548: CT_StrVal
    Complex {
        attributes: &[
            Attr::required(None, "idx", 16),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "v", S(405), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 549: CT_StrData
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "ptCount", C(540), 0, B(1)),
                    Term::el(NS_C, "pt", C(548), 0, U),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 550: CT_StrRef
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "f", S(1), 1, B(1)),
                    Term::el(NS_C, "strCache", C(549), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 551: CT_Tx
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_C, "strRef", C(550), 1, B(1)),
                            Term::el(NS_C, "rich", C(491), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 552: CT_TextLanguageID
    Complex {
        attributes: &[
            Attr::required(None, "val", 387),
        ],
        content: Content::Empty,
    },
    // 553: CT_Lvl
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "pt", C(548), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 554: CT_MultiLvlStrData
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "ptCount", C(540), 0, B(1)),
                    Term::el(NS_C, "lvl", C(553), 0, U),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 555: CT_MultiLvlStrRef
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "f", S(1), 1, B(1)),
                    Term::el(NS_C, "multiLvlStrCache", C(554), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 556: CT_AxDataSource
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_C, "multiLvlStrRef", C(555), 1, B(1)),
                            Term::el(NS_C, "numRef", C(546), 1, B(1)),
                            Term::el(NS_C, "numLit", C(545), 1, B(1)),
                            Term::el(NS_C, "strRef", C(550), 1, B(1)),
                            Term::el(NS_C, "strLit", C(549), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 557: CT_SerTx
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_C, "strRef", C(550), 1, B(1)),
                            Term::el(NS_C, "v", S(405), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 558: CT_LayoutTarget
    Complex {
        attributes: &[
            Attr::optional(None, "val", 237),
        ],
        content: Content::Empty,
    },
    // 559: CT_LayoutMode
    Complex {
        attributes: &[
            Attr::optional(None, "val", 238),
        ],
        content: Content::Empty,
    },
    // 560: CT_ManualLayout
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "layoutTarget", C(558), 0, B(1)),
                    Term::el(NS_C, "xMode", C(559), 0, B(1)),
                    Term::el(NS_C, "yMode", C(559), 0, B(1)),
                    Term::el(NS_C, "wMode", C(559), 0, B(1)),
                    Term::el(NS_C, "hMode", C(559), 0, B(1)),
                    Term::el(NS_C, "x", C(539), 0, B(1)),
                    Term::el(NS_C, "y", C(539), 0, B(1)),
                    Term::el(NS_C, "w", C(539), 0, B(1)),
                    Term::el(NS_C, "h", C(539), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 561: CT_Layout
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "manualLayout", C(560), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 562: CT_Title
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "tx", C(551), 0, B(1)),
                    Term::el(NS_C, "layout", C(561), 0, B(1)),
                    Term::el(NS_C, "overlay", C(538), 0, B(1)),
                    Term::el(NS_C, "spPr", C(453), 0, B(1)),
                    Term::el(NS_C, "txPr", C(491), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 563: CT_RotX
    Complex {
        attributes: &[
            Attr::optional(None, "val", 239),
        ],
        content: Content::Empty,
    },
    // 564: CT_HPercent
    Complex {
        attributes: &[
            Attr::optional(None, "val", 240),
        ],
        content: Content::Empty,
    },
    // 565: CT_RotY
    Complex {
        attributes: &[
            Attr::optional(None, "val", 243),
        ],
        content: Content::Empty,
    },
    // 566: CT_DepthPercent
    Complex {
        attributes: &[
            Attr::optional(None, "val", 244),
        ],
        content: Content::Empty,
    },
    // 567: CT_Perspective
    Complex {
        attributes: &[
            Attr::optional(None, "val", 247),
        ],
        content: Content::Empty,
    },
    // 568: CT_View3D
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "rotX", C(563), 0, B(1)),
                    Term::el(NS_C, "hPercent", C(564), 0, B(1)),
                    Term::el(NS_C, "rotY", C(565), 0, B(1)),
                    Term::el(NS_C, "depthPercent", C(566), 0, B(1)),
                    Term::el(NS_C, "rAngAx", C(538), 0, B(1)),
                    Term::el(NS_C, "perspective", C(567), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 569: CT_Surface
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "thickness", C(570), 0, B(1)),
                    Term::el(NS_C, "spPr", C(453), 0, B(1)),
                    Term::el(NS_C, "pictureOptions", C(646), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 570: CT_Thickness
    Complex {
        attributes: &[
            Attr::required(None, "val", 248),
        ],
        content: Content::Empty,
    },
    // 571: CT_DTable
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "showHorzBorder", C(538), 0, B(1)),
                    Term::el(NS_C, "showVertBorder", C(538), 0, B(1)),
                    Term::el(NS_C, "showOutline", C(538), 0, B(1)),
                    Term::el(NS_C, "showKeys", C(538), 0, B(1)),
                    Term::el(NS_C, "spPr", C(453), 0, B(1)),
                    Term::el(NS_C, "txPr", C(491), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 572: CT_GapAmount
    Complex {
        attributes: &[
            Attr::optional(None, "val", 250),
        ],
        content: Content::Empty,
    },
    // 573: CT_Overlap
    Complex {
        attributes: &[
            Attr::optional(None, "val", 253),
        ],
        content: Content::Empty,
    },
    // 574: CT_BubbleScale
    Complex {
        attributes: &[
            Attr::optional(None, "val", 256),
        ],
        content: Content::Empty,
    },
    // 575: CT_SizeRepresents
    Complex {
        attributes: &[
            Attr::optional(None, "val", 259),
        ],
        content: Content::Empty,
    },
    // 576: CT_FirstSliceAng
    Complex {
        attributes: &[
            Attr::optional(None, "val", 260),
        ],
        content: Content::Empty,
    },
    // 577: CT_HoleSize
    Complex {
        attributes: &[
            Attr::optional(None, "val", 261),
        ],
        content: Content::Empty,
    },
    // 578: CT_SplitType
    Complex {
        attributes: &[
            Attr::optional(None, "val", 264),
        ],
        content: Content::Empty,
    },
    // 579: CT_CustSplit
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "secondPiePt", C(540), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 580: CT_SecondPieSize
    Complex {
        attributes: &[
            Attr::optional(None, "val", 265),
        ],
        content: Content::Empty,
    },
    // 581: CT_NumFmt
    Complex {
        attributes: &[
            Attr::required(None, "formatCode", 405),
            Attr::optional(None, "sourceLinked", 7),
        ],
        content: Content::Empty,
    },
    // 582: CT_LblAlgn
    Complex {
        attributes: &[
            Attr::required(None, "val", 268),
        ],
        content: Content::Empty,
    },
    // 583: CT_DLblPos
    Complex {
        attributes: &[
            Attr::required(None, "val", 269),
        ],
        content: Content::Empty,
    },
    // 584: CT_DLbl
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "idx", C(540), 1, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_C, "delete", C(538), 1, B(1)),
                            Term::seq(
                                &[
                                    Term::el(NS_C, "layout", C(561), 0, B(1)),
                                    Term::el(NS_C, "tx", C(551), 0, B(1)),
                                    Term::seq(
                                        &[
                                            Term::el(NS_C, "numFmt", C(581), 0, B(1)),
                                            Term::el(NS_C, "spPr", C(453), 0, B(1)),
                                            Term::el(NS_C, "txPr", C(491), 0, B(1)),
                                            Term::el(NS_C, "dLblPos", C(583), 0, B(1)),
                                            Term::el(NS_C, "showLegendKey", C(538), 0, B(1)),
                                            Term::el(NS_C, "showVal", C(538), 0, B(1)),
                                            Term::el(NS_C, "showCatName", C(538), 0, B(1)),
                                            Term::el(NS_C, "showSerName", C(538), 0, B(1)),
                                            Term::el(NS_C, "showPercent", C(538), 0, B(1)),
                                            Term::el(NS_C, "showBubbleSize", C(538), 0, B(1)),
                                            Term::el(NS_C, "separator", S(1), 0, B(1)),
                                        ],
                                        1, B(1),
                                    ),
                                ],
                                1, B(1),
                            ),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 585: CT_DLbls
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "dLbl", C(584), 0, U),
                    Term::choice(
                        &[
                            Term::el(NS_C, "delete", C(538), 1, B(1)),
                            Term::seq(
                                &[
                                    Term::seq(
                                        &[
                                            Term::el(NS_C, "numFmt", C(581), 0, B(1)),
                                            Term::el(NS_C, "spPr", C(453), 0, B(1)),
                                            Term::el(NS_C, "txPr", C(491), 0, B(1)),
                                            Term::el(NS_C, "dLblPos", C(583), 0, B(1)),
                                            Term::el(NS_C, "showLegendKey", C(538), 0, B(1)),
                                            Term::el(NS_C, "showVal", C(538), 0, B(1)),
                                            Term::el(NS_C, "showCatName", C(538), 0, B(1)),
                                            Term::el(NS_C, "showSerName", C(538), 0, B(1)),
                                            Term::el(NS_C, "showPercent", C(538), 0, B(1)),
                                            Term::el(NS_C, "showBubbleSize", C(538), 0, B(1)),
                                            Term::el(NS_C, "separator", S(1), 0, B(1)),
                                        ],
                                        1, B(1),
                                    ),
                                    Term::el(NS_C, "showLeaderLines", C(538), 0, B(1)),
                                    Term::el(NS_C, "leaderLines", C(610), 0, B(1)),
                                ],
                                1, B(1),
                            ),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 586: CT_MarkerStyle
    Complex {
        attributes: &[
            Attr::required(None, "val", 270),
        ],
        content: Content::Empty,
    },
    // 587: CT_MarkerSize
    Complex {
        attributes: &[
            Attr::optional(None, "val", 271),
        ],
        content: Content::Empty,
    },
    // 588: CT_Marker
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "symbol", C(586), 0, B(1)),
                    Term::el(NS_C, "size", C(587), 0, B(1)),
                    Term::el(NS_C, "spPr", C(453), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 589: CT_DPt
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "idx", C(540), 1, B(1)),
                    Term::el(NS_C, "invertIfNegative", C(538), 0, B(1)),
                    Term::el(NS_C, "marker", C(588), 0, B(1)),
                    Term::el(NS_C, "bubble3D", C(538), 0, B(1)),
                    Term::el(NS_C, "explosion", C(540), 0, B(1)),
                    Term::el(NS_C, "spPr", C(453), 0, B(1)),
                    Term::el(NS_C, "pictureOptions", C(646), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 590: CT_TrendlineType
    Complex {
        attributes: &[
            Attr::optional(None, "val", 272),
        ],
        content: Content::Empty,
    },
    // 591: CT_Order
    Complex {
        attributes: &[
            Attr::optional(None, "val", 273),
        ],
        content: Content::Empty,
    },
    // 592: CT_Period
    Complex {
        attributes: &[
            Attr::optional(None, "val", 274),
        ],
        content: Content::Empty,
    },
    // 593: CT_TrendlineLbl
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "layout", C(561), 0, B(1)),
                    Term::el(NS_C, "tx", C(551), 0, B(1)),
                    Term::el(NS_C, "numFmt", C(581), 0, B(1)),
                    Term::el(NS_C, "spPr", C(453), 0, B(1)),
                    Term::el(NS_C, "txPr", C(491), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 594: CT_Trendline
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "name", S(1), 0, B(1)),
                    Term::el(NS_C, "spPr", C(453), 0, B(1)),
                    Term::el(NS_C, "trendlineType", C(590), 1, B(1)),
                    Term::el(NS_C, "order", C(591), 0, B(1)),
                    Term::el(NS_C, "period", C(592), 0, B(1)),
                    Term::el(NS_C, "forward", C(539), 0, B(1)),
                    Term::el(NS_C, "backward", C(539), 0, B(1)),
                    Term::el(NS_C, "intercept", C(539), 0, B(1)),
                    Term::el(NS_C, "dispRSqr", C(538), 0, B(1)),
                    Term::el(NS_C, "dispEq", C(538), 0, B(1)),
                    Term::el(NS_C, "trendlineLbl", C(593), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 595: CT_ErrDir
    Complex {
        attributes: &[
            Attr::required(None, "val", 275),
        ],
        content: Content::Empty,
    },
    // 596: CT_ErrBarType
    Complex {
        attributes: &[
            Attr::optional(None, "val", 276),
        ],
        content: Content::Empty,
    },
    // 597: CT_ErrValType
    Complex {
        attributes: &[
            Attr::optional(None, "val", 277),
        ],
        content: Content::Empty,
    },
    // 598: CT_ErrBars
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "errDir", C(595), 0, B(1)),
                    Term::el(NS_C, "errBarType", C(596), 1, B(1)),
                    Term::el(NS_C, "errValType", C(597), 1, B(1)),
                    Term::el(NS_C, "noEndCap", C(538), 0, B(1)),
                    Term::el(NS_C, "plus", C(547), 0, B(1)),
                    Term::el(NS_C, "minus", C(547), 0, B(1)),
                    Term::el(NS_C, "val", C(539), 0, B(1)),
                    Term::el(NS_C, "spPr", C(453), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 599: CT_UpDownBar
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "spPr", C(453), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 600: CT_UpDownBars
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "gapWidth", C(572), 0, B(1)),
                    Term::el(NS_C, "upBars", C(599), 0, B(1)),
                    Term::el(NS_C, "downBars", C(599), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 601: CT_LineSer
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "idx", C(540), 1, B(1)),
                            Term::el(NS_C, "order", C(540), 1, B(1)),
                            Term::el(NS_C, "tx", C(557), 0, B(1)),
                            Term::el(NS_C, "spPr", C(453), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "marker", C(588), 0, B(1)),
                    Term::el(NS_C, "dPt", C(589), 0, U),
                    Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                    Term::el(NS_C, "trendline", C(594), 0, U),
                    Term::el(NS_C, "errBars", C(598), 0, B(1)),
                    Term::el(NS_C, "cat", C(556), 0, B(1)),
                    Term::el(NS_C, "val", C(547), 0, B(1)),
                    Term::el(NS_C, "smooth", C(538), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 602: CT_ScatterSer
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "idx", C(540), 1, B(1)),
                            Term::el(NS_C, "order", C(540), 1, B(1)),
                            Term::el(NS_C, "tx", C(557), 0, B(1)),
                            Term::el(NS_C, "spPr", C(453), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "marker", C(588), 0, B(1)),
                    Term::el(NS_C, "dPt", C(589), 0, U),
                    Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                    Term::el(NS_C, "trendline", C(594), 0, U),
                    Term::el(NS_C, "errBars", C(598), 0, B(2)),
                    Term::el(NS_C, "xVal", C(556), 0, B(1)),
                    Term::el(NS_C, "yVal", C(547), 0, B(1)),
                    Term::el(NS_C, "smooth", C(538), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 603: CT_RadarSer
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "idx", C(540), 1, B(1)),
                            Term::el(NS_C, "order", C(540), 1, B(1)),
                            Term::el(NS_C, "tx", C(557), 0, B(1)),
                            Term::el(NS_C, "spPr", C(453), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "marker", C(588), 0, B(1)),
                    Term::el(NS_C, "dPt", C(589), 0, U),
                    Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                    Term::el(NS_C, "cat", C(556), 0, B(1)),
                    Term::el(NS_C, "val", C(547), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 604: CT_BarSer
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "idx", C(540), 1, B(1)),
                            Term::el(NS_C, "order", C(540), 1, B(1)),
                            Term::el(NS_C, "tx", C(557), 0, B(1)),
                            Term::el(NS_C, "spPr", C(453), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "invertIfNegative", C(538), 0, B(1)),
                    Term::el(NS_C, "pictureOptions", C(646), 0, B(1)),
                    Term::el(NS_C, "dPt", C(589), 0, U),
                    Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                    Term::el(NS_C, "trendline", C(594), 0, U),
                    Term::el(NS_C, "errBars", C(598), 0, B(1)),
                    Term::el(NS_C, "cat", C(556), 0, B(1)),
                    Term::el(NS_C, "val", C(547), 0, B(1)),
                    Term::el(NS_C, "shape", C(620), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 605: CT_AreaSer
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "idx", C(540), 1, B(1)),
                            Term::el(NS_C, "order", C(540), 1, B(1)),
                            Term::el(NS_C, "tx", C(557), 0, B(1)),
                            Term::el(NS_C, "spPr", C(453), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "pictureOptions", C(646), 0, B(1)),
                    Term::el(NS_C, "dPt", C(589), 0, U),
                    Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                    Term::el(NS_C, "trendline", C(594), 0, U),
                    Term::el(NS_C, "errBars", C(598), 0, B(2)),
                    Term::el(NS_C, "cat", C(556), 0, B(1)),
                    Term::el(NS_C, "val", C(547), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 606: CT_PieSer
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "idx", C(540), 1, B(1)),
                            Term::el(NS_C, "order", C(540), 1, B(1)),
                            Term::el(NS_C, "tx", C(557), 0, B(1)),
                            Term::el(NS_C, "spPr", C(453), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "explosion", C(540), 0, B(1)),
                    Term::el(NS_C, "dPt", C(589), 0, U),
                    Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                    Term::el(NS_C, "cat", C(556), 0, B(1)),
                    Term::el(NS_C, "val", C(547), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 607: CT_BubbleSer
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "idx", C(540), 1, B(1)),
                            Term::el(NS_C, "order", C(540), 1, B(1)),
                            Term::el(NS_C, "tx", C(557), 0, B(1)),
                            Term::el(NS_C, "spPr", C(453), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "invertIfNegative", C(538), 0, B(1)),
                    Term::el(NS_C, "dPt", C(589), 0, U),
                    Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                    Term::el(NS_C, "trendline", C(594), 0, U),
                    Term::el(NS_C, "errBars", C(598), 0, B(2)),
                    Term::el(NS_C, "xVal", C(556), 0, B(1)),
                    Term::el(NS_C, "yVal", C(547), 0, B(1)),
                    Term::el(NS_C, "bubbleSize", C(547), 0, B(1)),
                    Term::el(NS_C, "bubble3D", C(538), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 608: CT_SurfaceSer
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "idx", C(540), 1, B(1)),
                            Term::el(NS_C, "order", C(540), 1, B(1)),
                            Term::el(NS_C, "tx", C(557), 0, B(1)),
                            Term::el(NS_C, "spPr", C(453), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "cat", C(556), 0, B(1)),
                    Term::el(NS_C, "val", C(547), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 609: CT_Grouping
    Complex {
        attributes: &[
            Attr::optional(None, "val", 278),
        ],
        content: Content::Empty,
    },
    // 610: CT_ChartLines
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "spPr", C(453), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 611: CT_LineChart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "grouping", C(609), 1, B(1)),
                            Term::el(NS_C, "varyColors", C(538), 0, B(1)),
                            Term::el(NS_C, "ser", C(601), 0, U),
                            Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                            Term::el(NS_C, "dropLines", C(610), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "hiLowLines", C(610), 0, B(1)),
                    Term::el(NS_C, "upDownBars", C(600), 0, B(1)),
                    Term::el(NS_C, "marker", C(538), 0, B(1)),
                    Term::el(NS_C, "smooth", C(538), 0, B(1)),
                    Term::el(NS_C, "axId", C(540), 2, B(2)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 612: CT_Line3DChart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "grouping", C(609), 1, B(1)),
                            Term::el(NS_C, "varyColors", C(538), 0, B(1)),
                            Term::el(NS_C, "ser", C(601), 0, U),
                            Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                            Term::el(NS_C, "dropLines", C(610), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "gapDepth", C(572), 0, B(1)),
                    Term::el(NS_C, "axId", C(540), 3, B(3)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 613: CT_StockChart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "ser", C(601), 3, B(4)),
                    Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                    Term::el(NS_C, "dropLines", C(610), 0, B(1)),
                    Term::el(NS_C, "hiLowLines", C(610), 0, B(1)),
                    Term::el(NS_C, "upDownBars", C(600), 0, B(1)),
                    Term::el(NS_C, "axId", C(540), 2, B(2)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 614: CT_ScatterStyle
    Complex {
        attributes: &[
            Attr::optional(None, "val", 279),
        ],
        content: Content::Empty,
    },
    // 615: CT_ScatterChart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "scatterStyle", C(614), 1, B(1)),
                    Term::el(NS_C, "varyColors", C(538), 0, B(1)),
                    Term::el(NS_C, "ser", C(602), 0, U),
                    Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                    Term::el(NS_C, "axId", C(540), 2, B(2)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 616: CT_RadarStyle
    Complex {
        attributes: &[
            Attr::optional(None, "val", 280),
        ],
        content: Content::Empty,
    },
    // 617: CT_RadarChart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "radarStyle", C(616), 1, B(1)),
                    Term::el(NS_C, "varyColors", C(538), 0, B(1)),
                    Term::el(NS_C, "ser", C(603), 0, U),
                    Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                    Term::el(NS_C, "axId", C(540), 2, B(2)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 618: CT_BarGrouping
    Complex {
        attributes: &[
            Attr::optional(None, "val", 281),
        ],
        content: Content::Empty,
    },
    // 619: CT_BarDir
    Complex {
        attributes: &[
            Attr::optional(None, "val", 282),
        ],
        content: Content::Empty,
    },
    // 620: CT_Shape
    Complex {
        attributes: &[
            Attr::optional(None, "val", 283),
        ],
        content: Content::Empty,
    },
    // 621: CT_BarChart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "barDir", C(619), 1, B(1)),
                            Term::el(NS_C, "grouping", C(618), 0, B(1)),
                            Term::el(NS_C, "varyColors", C(538), 0, B(1)),
                            Term::el(NS_C, "ser", C(604), 0, U),
                            Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "gapWidth", C(572), 0, B(1)),
                    Term::el(NS_C, "overlap", C(573), 0, B(1)),
                    Term::el(NS_C, "serLines", C(610), 0, U),
                    Term::el(NS_C, "axId", C(540), 2, B(2)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 622: CT_Bar3DChart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "barDir", C(619), 1, B(1)),
                            Term::el(NS_C, "grouping", C(618), 0, B(1)),
                            Term::el(NS_C, "varyColors", C(538), 0, B(1)),
                            Term::el(NS_C, "ser", C(604), 0, U),
                            Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "gapWidth", C(572), 0, B(1)),
                    Term::el(NS_C, "gapDepth", C(572), 0, B(1)),
                    Term::el(NS_C, "shape", C(620), 0, B(1)),
                    Term::el(NS_C, "axId", C(540), 2, B(3)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 623: CT_AreaChart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "grouping", C(609), 0, B(1)),
                            Term::el(NS_C, "varyColors", C(538), 0, B(1)),
                            Term::el(NS_C, "ser", C(605), 0, U),
                            Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                            Term::el(NS_C, "dropLines", C(610), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "axId", C(540), 2, B(2)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 624: CT_Area3DChart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "grouping", C(609), 0, B(1)),
                            Term::el(NS_C, "varyColors", C(538), 0, B(1)),
                            Term::el(NS_C, "ser", C(605), 0, U),
                            Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                            Term::el(NS_C, "dropLines", C(610), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "gapDepth", C(572), 0, B(1)),
                    Term::el(NS_C, "axId", C(540), 2, B(3)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 625: CT_PieChart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "varyColors", C(538), 0, B(1)),
                            Term::el(NS_C, "ser", C(606), 0, U),
                            Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "firstSliceAng", C(576), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 626: CT_Pie3DChart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "varyColors", C(538), 0, B(1)),
                            Term::el(NS_C, "ser", C(606), 0, U),
                            Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 627: CT_DoughnutChart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "varyColors", C(538), 0, B(1)),
                            Term::el(NS_C, "ser", C(606), 0, U),
                            Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "firstSliceAng", C(576), 0, B(1)),
                    Term::el(NS_C, "holeSize", C(577), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 628: CT_OfPieType
    Complex {
        attributes: &[
            Attr::optional(None, "val", 284),
        ],
        content: Content::Empty,
    },
    // 629: CT_OfPieChart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "ofPieType", C(628), 1, B(1)),
                    Term::seq(
                        &[
                            Term::el(NS_C, "varyColors", C(538), 0, B(1)),
                            Term::el(NS_C, "ser", C(606), 0, U),
                            Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "gapWidth", C(572), 0, B(1)),
                    Term::el(NS_C, "splitType", C(578), 0, B(1)),
                    Term::el(NS_C, "splitPos", C(539), 0, B(1)),
                    Term::el(NS_C, "custSplit", C(579), 0, B(1)),
                    Term::el(NS_C, "secondPieSize", C(580), 0, B(1)),
                    Term::el(NS_C, "serLines", C(610), 0, U),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 630: CT_BubbleChart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "varyColors", C(538), 0, B(1)),
                    Term::el(NS_C, "ser", C(607), 0, U),
                    Term::el(NS_C, "dLbls", C(585), 0, B(1)),
                    Term::el(NS_C, "bubble3D", C(538), 0, B(1)),
                    Term::el(NS_C, "bubbleScale", C(574), 0, B(1)),
                    Term::el(NS_C, "showNegBubbles", C(538), 0, B(1)),
                    Term::el(NS_C, "sizeRepresents", C(575), 0, B(1)),
                    Term::el(NS_C, "axId", C(540), 2, B(2)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 631: CT_BandFmt
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "idx", C(540), 1, B(1)),
                    Term::el(NS_C, "spPr", C(453), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 632: CT_BandFmts
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "bandFmt", C(631), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 633: CT_SurfaceChart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "wireframe", C(538), 0, B(1)),
                            Term::el(NS_C, "ser", C(608), 0, U),
                            Term::el(NS_C, "bandFmts", C(632), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "axId", C(540), 2, B(3)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 634: CT_Surface3DChart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "wireframe", C(538), 0, B(1)),
                            Term::el(NS_C, "ser", C(608), 0, U),
                            Term::el(NS_C, "bandFmts", C(632), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "axId", C(540), 3, B(3)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 635: CT_AxPos
    Complex {
        attributes: &[
            Attr::required(None, "val", 285),
        ],
        content: Content::Empty,
    },
    // 636: CT_Crosses
    Complex {
        attributes: &[
            Attr::required(None, "val", 286),
        ],
        content: Content::Empty,
    },
    // 637: CT_CrossBetween
    Complex {
        attributes: &[
            Attr::required(None, "val", 287),
        ],
        content: Content::Empty,
    },
    // 638: CT_TickMark
    Complex {
        attributes: &[
            Attr::optional(None, "val", 288),
        ],
        content: Content::Empty,
    },
    // 639: CT_TickLblPos
    Complex {
        attributes: &[
            Attr::optional(None, "val", 289),
        ],
        content: Content::Empty,
    },
    // 640: CT_Skip
    Complex {
        attributes: &[
            Attr::required(None, "val", 290),
        ],
        content: Content::Empty,
    },
    // 641: CT_TimeUnit
    Complex {
        attributes: &[
            Attr::optional(None, "val", 291),
        ],
        content: Content::Empty,
    },
    // 642: CT_AxisUnit
    Complex {
        attributes: &[
            Attr::required(None, "val", 292),
        ],
        content: Content::Empty,
    },
    // 643: CT_BuiltInUnit
    Complex {
        attributes: &[
            Attr::optional(None, "val", 293),
        ],
        content: Content::Empty,
    },
    // 644: CT_PictureFormat
    Complex {
        attributes: &[
            Attr::required(None, "val", 294),
        ],
        content: Content::Empty,
    },
    // 645: CT_PictureStackUnit
    Complex {
        attributes: &[
            Attr::required(None, "val", 295),
        ],
        content: Content::Empty,
    },
    // 646: CT_PictureOptions
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "applyToFront", C(538), 0, B(1)),
                    Term::el(NS_C, "applyToSides", C(538), 0, B(1)),
                    Term::el(NS_C, "applyToEnd", C(538), 0, B(1)),
                    Term::el(NS_C, "pictureFormat", C(644), 0, B(1)),
                    Term::el(NS_C, "pictureStackUnit", C(645), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 647: CT_DispUnitsLbl
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "layout", C(561), 0, B(1)),
                    Term::el(NS_C, "tx", C(551), 0, B(1)),
                    Term::el(NS_C, "spPr", C(453), 0, B(1)),
                    Term::el(NS_C, "txPr", C(491), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 648: CT_DispUnits
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_C, "custUnit", C(539), 1, B(1)),
                            Term::el(NS_C, "builtInUnit", C(643), 1, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "dispUnitsLbl", C(647), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 649: CT_Orientation
    Complex {
        attributes: &[
            Attr::optional(None, "val", 296),
        ],
        content: Content::Empty,
    },
    // 650: CT_LogBase
    Complex {
        attributes: &[
            Attr::required(None, "val", 297),
        ],
        content: Content::Empty,
    },
    // 651: CT_Scaling
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "logBase", C(650), 0, B(1)),
                    Term::el(NS_C, "orientation", C(649), 0, B(1)),
                    Term::el(NS_C, "max", C(539), 0, B(1)),
                    Term::el(NS_C, "min", C(539), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 652: CT_LblOffset
    Complex {
        attributes: &[
            Attr::optional(None, "val", 298),
        ],
        content: Content::Empty,
    },
    // 653: CT_CatAx
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "axId", C(540), 1, B(1)),
                            Term::el(NS_C, "scaling", C(651), 1, B(1)),
                            Term::el(NS_C, "delete", C(538), 0, B(1)),
                            Term::el(NS_C, "axPos", C(635), 1, B(1)),
                            Term::el(NS_C, "majorGridlines", C(610), 0, B(1)),
                            Term::el(NS_C, "minorGridlines", C(610), 0, B(1)),
                            Term::el(NS_C, "title", C(562), 0, B(1)),
                            Term::el(NS_C, "numFmt", C(581), 0, B(1)),
                            Term::el(NS_C, "majorTickMark", C(638), 0, B(1)),
                            Term::el(NS_C, "minorTickMark", C(638), 0, B(1)),
                            Term::el(NS_C, "tickLblPos", C(639), 0, B(1)),
                            Term::el(NS_C, "spPr", C(453), 0, B(1)),
                            Term::el(NS_C, "txPr", C(491), 0, B(1)),
                            Term::el(NS_C, "crossAx", C(540), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_C, "crosses", C(636), 1, B(1)),
                                    Term::el(NS_C, "crossesAt", C(539), 1, B(1)),
                                ],
                                0, B(1),
                            ),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "auto", C(538), 0, B(1)),
                    Term::el(NS_C, "lblAlgn", C(582), 0, B(1)),
                    Term::el(NS_C, "lblOffset", C(652), 0, B(1)),
                    Term::el(NS_C, "tickLblSkip", C(640), 0, B(1)),
                    Term::el(NS_C, "tickMarkSkip", C(640), 0, B(1)),
                    Term::el(NS_C, "noMultiLvlLbl", C(538), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 654: CT_DateAx
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "axId", C(540), 1, B(1)),
                            Term::el(NS_C, "scaling", C(651), 1, B(1)),
                            Term::el(NS_C, "delete", C(538), 0, B(1)),
                            Term::el(NS_C, "axPos", C(635), 1, B(1)),
                            Term::el(NS_C, "majorGridlines", C(610), 0, B(1)),
                            Term::el(NS_C, "minorGridlines", C(610), 0, B(1)),
                            Term::el(NS_C, "title", C(562), 0, B(1)),
                            Term::el(NS_C, "numFmt", C(581), 0, B(1)),
                            Term::el(NS_C, "majorTickMark", C(638), 0, B(1)),
                            Term::el(NS_C, "minorTickMark", C(638), 0, B(1)),
                            Term::el(NS_C, "tickLblPos", C(639), 0, B(1)),
                            Term::el(NS_C, "spPr", C(453), 0, B(1)),
                            Term::el(NS_C, "txPr", C(491), 0, B(1)),
                            Term::el(NS_C, "crossAx", C(540), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_C, "crosses", C(636), 1, B(1)),
                                    Term::el(NS_C, "crossesAt", C(539), 1, B(1)),
                                ],
                                0, B(1),
                            ),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "auto", C(538), 0, B(1)),
                    Term::el(NS_C, "lblOffset", C(652), 0, B(1)),
                    Term::el(NS_C, "baseTimeUnit", C(641), 0, B(1)),
                    Term::el(NS_C, "majorUnit", C(642), 0, B(1)),
                    Term::el(NS_C, "majorTimeUnit", C(641), 0, B(1)),
                    Term::el(NS_C, "minorUnit", C(642), 0, B(1)),
                    Term::el(NS_C, "minorTimeUnit", C(641), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 655: CT_SerAx
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "axId", C(540), 1, B(1)),
                            Term::el(NS_C, "scaling", C(651), 1, B(1)),
                            Term::el(NS_C, "delete", C(538), 0, B(1)),
                            Term::el(NS_C, "axPos", C(635), 1, B(1)),
                            Term::el(NS_C, "majorGridlines", C(610), 0, B(1)),
                            Term::el(NS_C, "minorGridlines", C(610), 0, B(1)),
                            Term::el(NS_C, "title", C(562), 0, B(1)),
                            Term::el(NS_C, "numFmt", C(581), 0, B(1)),
                            Term::el(NS_C, "majorTickMark", C(638), 0, B(1)),
                            Term::el(NS_C, "minorTickMark", C(638), 0, B(1)),
                            Term::el(NS_C, "tickLblPos", C(639), 0, B(1)),
                            Term::el(NS_C, "spPr", C(453), 0, B(1)),
                            Term::el(NS_C, "txPr", C(491), 0, B(1)),
                            Term::el(NS_C, "crossAx", C(540), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_C, "crosses", C(636), 1, B(1)),
                                    Term::el(NS_C, "crossesAt", C(539), 1, B(1)),
                                ],
                                0, B(1),
                            ),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "tickLblSkip", C(640), 0, B(1)),
                    Term::el(NS_C, "tickMarkSkip", C(640), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 656: CT_ValAx
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::seq(
                        &[
                            Term::el(NS_C, "axId", C(540), 1, B(1)),
                            Term::el(NS_C, "scaling", C(651), 1, B(1)),
                            Term::el(NS_C, "delete", C(538), 0, B(1)),
                            Term::el(NS_C, "axPos", C(635), 1, B(1)),
                            Term::el(NS_C, "majorGridlines", C(610), 0, B(1)),
                            Term::el(NS_C, "minorGridlines", C(610), 0, B(1)),
                            Term::el(NS_C, "title", C(562), 0, B(1)),
                            Term::el(NS_C, "numFmt", C(581), 0, B(1)),
                            Term::el(NS_C, "majorTickMark", C(638), 0, B(1)),
                            Term::el(NS_C, "minorTickMark", C(638), 0, B(1)),
                            Term::el(NS_C, "tickLblPos", C(639), 0, B(1)),
                            Term::el(NS_C, "spPr", C(453), 0, B(1)),
                            Term::el(NS_C, "txPr", C(491), 0, B(1)),
                            Term::el(NS_C, "crossAx", C(540), 1, B(1)),
                            Term::choice(
                                &[
                                    Term::el(NS_C, "crosses", C(636), 1, B(1)),
                                    Term::el(NS_C, "crossesAt", C(539), 1, B(1)),
                                ],
                                0, B(1),
                            ),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "crossBetween", C(637), 0, B(1)),
                    Term::el(NS_C, "majorUnit", C(642), 0, B(1)),
                    Term::el(NS_C, "minorUnit", C(642), 0, B(1)),
                    Term::el(NS_C, "dispUnits", C(648), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 657: CT_PlotArea
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "layout", C(561), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_C, "areaChart", C(623), 1, B(1)),
                            Term::el(NS_C, "area3DChart", C(624), 1, B(1)),
                            Term::el(NS_C, "lineChart", C(611), 1, B(1)),
                            Term::el(NS_C, "line3DChart", C(612), 1, B(1)),
                            Term::el(NS_C, "stockChart", C(613), 1, B(1)),
                            Term::el(NS_C, "radarChart", C(617), 1, B(1)),
                            Term::el(NS_C, "scatterChart", C(615), 1, B(1)),
                            Term::el(NS_C, "pieChart", C(625), 1, B(1)),
                            Term::el(NS_C, "pie3DChart", C(626), 1, B(1)),
                            Term::el(NS_C, "doughnutChart", C(627), 1, B(1)),
                            Term::el(NS_C, "barChart", C(621), 1, B(1)),
                            Term::el(NS_C, "bar3DChart", C(622), 1, B(1)),
                            Term::el(NS_C, "ofPieChart", C(629), 1, B(1)),
                            Term::el(NS_C, "surfaceChart", C(633), 1, B(1)),
                            Term::el(NS_C, "surface3DChart", C(634), 1, B(1)),
                            Term::el(NS_C, "bubbleChart", C(630), 1, B(1)),
                        ],
                        1, U,
                    ),
                    Term::choice(
                        &[
                            Term::el(NS_C, "valAx", C(656), 1, B(1)),
                            Term::el(NS_C, "catAx", C(653), 1, B(1)),
                            Term::el(NS_C, "dateAx", C(654), 1, B(1)),
                            Term::el(NS_C, "serAx", C(655), 1, B(1)),
                        ],
                        0, U,
                    ),
                    Term::el(NS_C, "dTable", C(571), 0, B(1)),
                    Term::el(NS_C, "spPr", C(453), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 658: CT_PivotFmt
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "idx", C(540), 1, B(1)),
                    Term::el(NS_C, "spPr", C(453), 0, B(1)),
                    Term::el(NS_C, "txPr", C(491), 0, B(1)),
                    Term::el(NS_C, "marker", C(588), 0, B(1)),
                    Term::el(NS_C, "dLbl", C(584), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 659: CT_PivotFmts
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "pivotFmt", C(658), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 660: CT_LegendPos
    Complex {
        attributes: &[
            Attr::optional(None, "val", 301),
        ],
        content: Content::Empty,
    },
    // 661: CT_LegendEntry
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "idx", C(540), 1, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_C, "delete", C(538), 1, B(1)),
                            Term::seq(
                                &[
                                    Term::el(NS_C, "txPr", C(491), 0, B(1)),
                                ],
                                1, B(1),
                            ),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 662: CT_Legend
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "legendPos", C(660), 0, B(1)),
                    Term::el(NS_C, "legendEntry", C(661), 0, U),
                    Term::el(NS_C, "layout", C(561), 0, B(1)),
                    Term::el(NS_C, "overlay", C(538), 0, B(1)),
                    Term::el(NS_C, "spPr", C(453), 0, B(1)),
                    Term::el(NS_C, "txPr", C(491), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 663: CT_DispBlanksAs
    Complex {
        attributes: &[
            Attr::optional(None, "val", 302),
        ],
        content: Content::Empty,
    },
    // 664: CT_Chart
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "title", C(562), 0, B(1)),
                    Term::el(NS_C, "autoTitleDeleted", C(538), 0, B(1)),
                    Term::el(NS_C, "pivotFmts", C(659), 0, B(1)),
                    Term::el(NS_C, "view3D", C(568), 0, B(1)),
                    Term::el(NS_C, "floor", C(569), 0, B(1)),
                    Term::el(NS_C, "sideWall", C(569), 0, B(1)),
                    Term::el(NS_C, "backWall", C(569), 0, B(1)),
                    Term::el(NS_C, "plotArea", C(657), 1, B(1)),
                    Term::el(NS_C, "legend", C(662), 0, B(1)),
                    Term::el(NS_C, "plotVisOnly", C(538), 0, B(1)),
                    Term::el(NS_C, "dispBlanksAs", C(663), 0, B(1)),
                    Term::el(NS_C, "showDLblsOverMax", C(538), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 665: CT_Style
    Complex {
        attributes: &[
            Attr::required(None, "val", 303),
        ],
        content: Content::Empty,
    },
    // 666: CT_PivotSource
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "name", S(405), 1, B(1)),
                    Term::el(NS_C, "fmtId", C(540), 1, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 667: CT_Protection
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "chartObject", C(538), 0, B(1)),
                    Term::el(NS_C, "data", C(538), 0, B(1)),
                    Term::el(NS_C, "formatting", C(538), 0, B(1)),
                    Term::el(NS_C, "selection", C(538), 0, B(1)),
                    Term::el(NS_C, "userInterface", C(538), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 668: CT_HeaderFooter
    Complex {
        attributes: &[
            Attr::optional(None, "alignWithMargins", 7),
            Attr::optional(None, "differentOddEven", 7),
            Attr::optional(None, "differentFirst", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "oddHeader", S(405), 0, B(1)),
                    Term::el(NS_C, "oddFooter", S(405), 0, B(1)),
                    Term::el(NS_C, "evenHeader", S(405), 0, B(1)),
                    Term::el(NS_C, "evenFooter", S(405), 0, B(1)),
                    Term::el(NS_C, "firstHeader", S(405), 0, B(1)),
                    Term::el(NS_C, "firstFooter", S(405), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 669: CT_PageMargins
    Complex {
        attributes: &[
            Attr::required(None, "l", 20),
            Attr::required(None, "r", 20),
            Attr::required(None, "t", 20),
            Attr::required(None, "b", 20),
            Attr::required(None, "header", 20),
            Attr::required(None, "footer", 20),
        ],
        content: Content::Empty,
    },
    // 670: CT_ExternalData
    Complex {
        attributes: &[
            Attr::required(NS_R, "id", 386),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "autoUpdate", C(538), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 671: CT_PageSetup
    Complex {
        attributes: &[
            Attr::optional(None, "paperSize", 16),
            Attr::optional(None, "paperHeight", 410),
            Attr::optional(None, "paperWidth", 410),
            Attr::optional(None, "firstPageNumber", 16),
            Attr::optional(None, "orientation", 304),
            Attr::optional(None, "blackAndWhite", 7),
            Attr::optional(None, "draft", 7),
            Attr::optional(None, "useFirstPageNumber", 7),
            Attr::optional(None, "horizontalDpi", 12),
            Attr::optional(None, "verticalDpi", 12),
            Attr::optional(None, "copies", 16),
        ],
        content: Content::Empty,
    },
    // 672: CT_PrintSettings
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "headerFooter", C(668), 0, B(1)),
                    Term::el(NS_C, "pageMargins", C(669), 0, B(1)),
                    Term::el(NS_C, "pageSetup", C(671), 0, B(1)),
                    Term::el(NS_C, "legacyDrawingHF", C(541), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 673: CT_ChartSpace
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_C, "date1904", C(538), 0, B(1)),
                    Term::el(NS_C, "lang", C(552), 0, B(1)),
                    Term::el(NS_C, "roundedCorners", C(538), 0, B(1)),
                    Term::el(NS_C, "style", C(665), 0, B(1)),
                    Term::el(NS_C, "clrMapOvr", C(461), 0, B(1)),
                    Term::el(NS_C, "pivotSource", C(666), 0, B(1)),
                    Term::el(NS_C, "protection", C(667), 0, B(1)),
                    Term::el(NS_C, "chart", C(664), 1, B(1)),
                    Term::el(NS_C, "spPr", C(453), 0, B(1)),
                    Term::el(NS_C, "txPr", C(491), 0, B(1)),
                    Term::el(NS_C, "externalData", C(670), 0, B(1)),
                    Term::el(NS_C, "printSettings", C(672), 0, B(1)),
                    Term::el(NS_C, "userShapes", C(541), 0, B(1)),
                    Term::el(NS_C, "extLst", C(543), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 674: CT_ShapeNonVisual
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_CDR, "cNvPr", C(342), 1, B(1)),
                    Term::el(NS_CDR, "cNvSpPr", C(343), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 675: CT_Shape
    Complex {
        attributes: &[
            Attr::optional(None, "macro", 1),
            Attr::optional(None, "textlink", 1),
            Attr::optional(None, "fLocksText", 7),
            Attr::optional(None, "fPublished", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_CDR, "nvSpPr", C(674), 1, B(1)),
                    Term::el(NS_CDR, "spPr", C(453), 1, B(1)),
                    Term::el(NS_CDR, "style", C(457), 0, B(1)),
                    Term::el(NS_CDR, "txBody", C(491), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 676: CT_ConnectorNonVisual
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_CDR, "cNvPr", C(342), 1, B(1)),
                    Term::el(NS_CDR, "cNvCxnSpPr", C(344), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 677: CT_Connector
    Complex {
        attributes: &[
            Attr::optional(None, "macro", 1),
            Attr::optional(None, "fPublished", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_CDR, "nvCxnSpPr", C(676), 1, B(1)),
                    Term::el(NS_CDR, "spPr", C(453), 1, B(1)),
                    Term::el(NS_CDR, "style", C(457), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 678: CT_PictureNonVisual
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_CDR, "cNvPr", C(342), 1, B(1)),
                    Term::el(NS_CDR, "cNvPicPr", C(345), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 679: CT_Picture
    Complex {
        attributes: &[
            Attr::optional(None, "macro", 1),
            Attr::optional(None, "fPublished", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_CDR, "nvPicPr", C(678), 1, B(1)),
                    Term::el(NS_CDR, "blipFill", C(412), 1, B(1)),
                    Term::el(NS_CDR, "spPr", C(453), 1, B(1)),
                    Term::el(NS_CDR, "style", C(457), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 680: CT_GraphicFrameNonVisual
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_CDR, "cNvPr", C(342), 1, B(1)),
                    Term::el(NS_CDR, "cNvGraphicFramePr", C(347), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 681: CT_GraphicFrame
    Complex {
        attributes: &[
            Attr::optional(None, "macro", 1),
            Attr::optional(None, "fPublished", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_CDR, "nvGraphicFramePr", C(680), 1, B(1)),
                    Term::el(NS_CDR, "xfrm", C(326), 1, B(1)),
                    Term::el(NS_A, "graphic", C(350), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 682: CT_GroupShapeNonVisual
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_CDR, "cNvPr", C(342), 1, B(1)),
                    Term::el(NS_CDR, "cNvGrpSpPr", C(346), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 683: CT_GroupShape
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_CDR, "nvGrpSpPr", C(682), 1, B(1)),
                    Term::el(NS_CDR, "grpSpPr", C(454), 1, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_CDR, "sp", C(675), 1, B(1)),
                            Term::el(NS_CDR, "grpSp", C(683), 1, B(1)),
                            Term::el(NS_CDR, "graphicFrame", C(681), 1, B(1)),
                            Term::el(NS_CDR, "cxnSp", C(677), 1, B(1)),
                            Term::el(NS_CDR, "pic", C(679), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 684: CT_Marker
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_CDR, "x", S(305), 1, B(1)),
                    Term::el(NS_CDR, "y", S(305), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 685: CT_RelSizeAnchor
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_CDR, "from", C(684), 1, B(1)),
                    Term::el(NS_CDR, "to", C(684), 1, B(1)),
                    Term::seq(
                        &[
                            Term::choice(
                                &[
                                    Term::el(NS_CDR, "sp", C(675), 1, B(1)),
                                    Term::el(NS_CDR, "grpSp", C(683), 1, B(1)),
                                    Term::el(NS_CDR, "graphicFrame", C(681), 1, B(1)),
                                    Term::el(NS_CDR, "cxnSp", C(677), 1, B(1)),
                                    Term::el(NS_CDR, "pic", C(679), 1, B(1)),
                                ],
                                1, B(1),
                            ),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 686: CT_AbsSizeAnchor
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_CDR, "from", C(684), 1, B(1)),
                    Term::el(NS_CDR, "ext", C(312), 1, B(1)),
                    Term::seq(
                        &[
                            Term::choice(
                                &[
                                    Term::el(NS_CDR, "sp", C(675), 1, B(1)),
                                    Term::el(NS_CDR, "grpSp", C(683), 1, B(1)),
                                    Term::el(NS_CDR, "graphicFrame", C(681), 1, B(1)),
                                    Term::el(NS_CDR, "cxnSp", C(677), 1, B(1)),
                                    Term::el(NS_CDR, "pic", C(679), 1, B(1)),
                                ],
                                1, B(1),
                            ),
                        ],
                        1, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 687: CT_Drawing
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_CDR, "relSizeAnchor", C(685), 1, B(1)),
                            Term::el(NS_CDR, "absSizeAnchor", C(686), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 688: CT_CTName
    Complex {
        attributes: &[
            Attr::optional(None, "lang", 1),
            Attr::required(None, "val", 1),
        ],
        content: Content::Empty,
    },
    // 689: CT_CTDescription
    Complex {
        attributes: &[
            Attr::optional(None, "lang", 1),
            Attr::required(None, "val", 1),
        ],
        content: Content::Empty,
    },
    // 690: CT_CTCategory
    Complex {
        attributes: &[
            Attr::required(None, "type", 5),
            Attr::required(None, "pri", 16),
        ],
        content: Content::Empty,
    },
    // 691: CT_CTCategories
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "cat", C(690), 0, U),
                ],
                0, U,
            )
        ),
    },
    // 692: CT_Colors
    Complex {
        attributes: &[
            Attr::optional(None, "meth", 306),
            Attr::optional(None, "hueDir", 307),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "scrgbClr", C(318), 1, B(1)),
                            Term::el(NS_A, "srgbClr", C(319), 1, B(1)),
                            Term::el(NS_A, "hslClr", C(320), 1, B(1)),
                            Term::el(NS_A, "sysClr", C(321), 1, B(1)),
                            Term::el(NS_A, "schemeClr", C(322), 1, B(1)),
                            Term::el(NS_A, "prstClr", C(323), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 693: CT_CTStyleLabel
    Complex {
        attributes: &[
            Attr::required(None, "name", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "fillClrLst", C(692), 0, B(1)),
                    Term::el(NS_DGM, "linClrLst", C(692), 0, B(1)),
                    Term::el(NS_DGM, "effectClrLst", C(692), 0, B(1)),
                    Term::el(NS_DGM, "txLinClrLst", C(692), 0, B(1)),
                    Term::el(NS_DGM, "txFillClrLst", C(692), 0, B(1)),
                    Term::el(NS_DGM, "txEffectClrLst", C(692), 0, B(1)),
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 694: CT_ColorTransform
    Complex {
        attributes: &[
            Attr::optional(None, "uniqueId", 1),
            Attr::optional(None, "minVer", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "title", C(688), 0, U),
                    Term::el(NS_DGM, "desc", C(689), 0, U),
                    Term::el(NS_DGM, "catLst", C(691), 0, B(1)),
                    Term::el(NS_DGM, "styleLbl", C(693), 0, U),
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 695: CT_ColorTransformHeader
    Complex {
        attributes: &[
            Attr::required(None, "uniqueId", 1),
            Attr::optional(None, "minVer", 1),
            Attr::optional(None, "resId", 12),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "title", C(688), 1, U),
                    Term::el(NS_DGM, "desc", C(689), 1, U),
                    Term::el(NS_DGM, "catLst", C(691), 0, B(1)),
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 696: CT_ColorTransformHeaderLst
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "colorsDefHdr", C(695), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 697: CT_Pt
    Complex {
        attributes: &[
            Attr::required(None, "modelId", 313),
            Attr::optional(None, "type", 308),
            Attr::optional(None, "cxnId", 313),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "prSet", C(726), 0, B(1)),
                    Term::el(NS_DGM, "spPr", C(453), 0, B(1)),
                    Term::el(NS_DGM, "t", C(491), 0, B(1)),
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 698: CT_PtList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "pt", C(697), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 699: CT_Cxn
    Complex {
        attributes: &[
            Attr::required(None, "modelId", 313),
            Attr::optional(None, "type", 309),
            Attr::required(None, "srcId", 313),
            Attr::required(None, "destId", 313),
            Attr::required(None, "srcOrd", 16),
            Attr::required(None, "destOrd", 16),
            Attr::optional(None, "parTransId", 313),
            Attr::optional(None, "sibTransId", 313),
            Attr::optional(None, "presId", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 700: CT_CxnList
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "cxn", C(699), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 701: CT_DataModel
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "ptLst", C(698), 1, B(1)),
                    Term::el(NS_DGM, "cxnLst", C(700), 0, B(1)),
                    Term::el(NS_DGM, "bg", C(357), 0, B(1)),
                    Term::el(NS_DGM, "whole", C(358), 0, B(1)),
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 702: CT_Constraint
    Complex {
        attributes: &[
            Attr::required(None, "type", 326),
            Attr::optional(None, "for", 327),
            Attr::optional(None, "forName", 1),
            Attr::optional(None, "ptType", 328),
            Attr::optional(None, "refType", 326),
            Attr::optional(None, "refFor", 327),
            Attr::optional(None, "refForName", 1),
            Attr::optional(None, "refPtType", 328),
            Attr::optional(None, "op", 324),
            Attr::optional(None, "val", 20),
            Attr::optional(None, "fact", 20),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 703: CT_Constraints
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "constr", C(702), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 704: CT_NumericRule
    Complex {
        attributes: &[
            Attr::required(None, "type", 326),
            Attr::optional(None, "for", 327),
            Attr::optional(None, "forName", 1),
            Attr::optional(None, "ptType", 328),
            Attr::optional(None, "val", 20),
            Attr::optional(None, "fact", 20),
            Attr::optional(None, "max", 20),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 705: CT_Rules
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "rule", C(704), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 706: CT_PresentationOf
    Complex {
        attributes: &[
            Attr::optional(None, "axis", 323),
            Attr::optional(None, "ptType", 329),
            Attr::optional(None, "hideLastTrans", 333),
            Attr::optional(None, "st", 331),
            Attr::optional(None, "cnt", 332),
            Attr::optional(None, "step", 331),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 707: CT_Adj
    Complex {
        attributes: &[
            Attr::required(None, "idx", 311),
            Attr::required(None, "val", 20),
        ],
        content: Content::Empty,
    },
    // 708: CT_AdjLst
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "adj", C(707), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 709: CT_Shape
    Complex {
        attributes: &[
            Attr::optional(None, "rot", 20),
            Attr::optional(None, "type", 310),
            Attr::optional(NS_R, "blip", 386),
            Attr::optional(None, "zOrderOff", 12),
            Attr::optional(None, "hideGeom", 7),
            Attr::optional(None, "lkTxEntry", 7),
            Attr::optional(None, "blipPhldr", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "adjLst", C(708), 0, B(1)),
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 710: CT_Parameter
    Complex {
        attributes: &[
            Attr::required(None, "type", 330),
            Attr::required(None, "val", 312),
        ],
        content: Content::Empty,
    },
    // 711: CT_Algorithm
    Complex {
        attributes: &[
            Attr::required(None, "type", 321),
            Attr::optional(None, "rev", 16),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "param", C(710), 0, U),
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 712: CT_LayoutNode
    Complex {
        attributes: &[
            Attr::optional(None, "name", 1),
            Attr::optional(None, "styleLbl", 1),
            Attr::optional(None, "chOrder", 325),
            Attr::optional(None, "moveWith", 1),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_DGM, "alg", C(711), 0, B(1)),
                    Term::el(NS_DGM, "shape", C(709), 0, B(1)),
                    Term::el(NS_DGM, "presOf", C(706), 0, B(1)),
                    Term::el(NS_DGM, "constrLst", C(703), 0, B(1)),
                    Term::el(NS_DGM, "ruleLst", C(705), 0, B(1)),
                    Term::el(NS_DGM, "varLst", C(736), 0, B(1)),
                    Term::el(NS_DGM, "forEach", C(713), 1, B(1)),
                    Term::el(NS_DGM, "layoutNode", C(712), 1, B(1)),
                    Term::el(NS_DGM, "choose", C(716), 1, B(1)),
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                0, U,
            )
        ),
    },
    // 713: CT_ForEach
    Complex {
        attributes: &[
            Attr::optional(None, "name", 1),
            Attr::optional(None, "ref", 1),
            Attr::optional(None, "axis", 323),
            Attr::optional(None, "ptType", 329),
            Attr::optional(None, "hideLastTrans", 333),
            Attr::optional(None, "st", 331),
            Attr::optional(None, "cnt", 332),
            Attr::optional(None, "step", 331),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_DGM, "alg", C(711), 0, B(1)),
                    Term::el(NS_DGM, "shape", C(709), 0, B(1)),
                    Term::el(NS_DGM, "presOf", C(706), 0, B(1)),
                    Term::el(NS_DGM, "constrLst", C(703), 0, B(1)),
                    Term::el(NS_DGM, "ruleLst", C(705), 0, B(1)),
                    Term::el(NS_DGM, "forEach", C(713), 1, B(1)),
                    Term::el(NS_DGM, "layoutNode", C(712), 1, B(1)),
                    Term::el(NS_DGM, "choose", C(716), 1, B(1)),
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                0, U,
            )
        ),
    },
    // 714: CT_When
    Complex {
        attributes: &[
            Attr::optional(None, "name", 1),
            Attr::optional(None, "axis", 323),
            Attr::optional(None, "ptType", 329),
            Attr::optional(None, "hideLastTrans", 333),
            Attr::optional(None, "st", 331),
            Attr::optional(None, "cnt", 332),
            Attr::optional(None, "step", 331),
            Attr::required(None, "func", 334),
            Attr::optional(None, "arg", 370),
            Attr::required(None, "op", 335),
            Attr::required(None, "val", 368),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_DGM, "alg", C(711), 0, B(1)),
                    Term::el(NS_DGM, "shape", C(709), 0, B(1)),
                    Term::el(NS_DGM, "presOf", C(706), 0, B(1)),
                    Term::el(NS_DGM, "constrLst", C(703), 0, B(1)),
                    Term::el(NS_DGM, "ruleLst", C(705), 0, B(1)),
                    Term::el(NS_DGM, "forEach", C(713), 1, B(1)),
                    Term::el(NS_DGM, "layoutNode", C(712), 1, B(1)),
                    Term::el(NS_DGM, "choose", C(716), 1, B(1)),
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                0, U,
            )
        ),
    },
    // 715: CT_Otherwise
    Complex {
        attributes: &[
            Attr::optional(None, "name", 1),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_DGM, "alg", C(711), 0, B(1)),
                    Term::el(NS_DGM, "shape", C(709), 0, B(1)),
                    Term::el(NS_DGM, "presOf", C(706), 0, B(1)),
                    Term::el(NS_DGM, "constrLst", C(703), 0, B(1)),
                    Term::el(NS_DGM, "ruleLst", C(705), 0, B(1)),
                    Term::el(NS_DGM, "forEach", C(713), 1, B(1)),
                    Term::el(NS_DGM, "layoutNode", C(712), 1, B(1)),
                    Term::el(NS_DGM, "choose", C(716), 1, B(1)),
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                0, U,
            )
        ),
    },
    // 716: CT_Choose
    Complex {
        attributes: &[
            Attr::optional(None, "name", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "if", C(714), 1, U),
                    Term::el(NS_DGM, "else", C(715), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 717: CT_SampleData
    Complex {
        attributes: &[
            Attr::optional(None, "useDef", 7),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "dataModel", C(701), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 718: CT_Category
    Complex {
        attributes: &[
            Attr::required(None, "type", 5),
            Attr::required(None, "pri", 16),
        ],
        content: Content::Empty,
    },
    // 719: CT_Categories
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "cat", C(718), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 720: CT_Name
    Complex {
        attributes: &[
            Attr::optional(None, "lang", 1),
            Attr::required(None, "val", 1),
        ],
        content: Content::Empty,
    },
    // 721: CT_Description
    Complex {
        attributes: &[
            Attr::optional(None, "lang", 1),
            Attr::required(None, "val", 1),
        ],
        content: Content::Empty,
    },
    // 722: CT_DiagramDefinition
    Complex {
        attributes: &[
            Attr::optional(None, "uniqueId", 1),
            Attr::optional(None, "minVer", 1),
            Attr::optional(None, "defStyle", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "title", C(720), 0, U),
                    Term::el(NS_DGM, "desc", C(721), 0, U),
                    Term::el(NS_DGM, "catLst", C(719), 0, B(1)),
                    Term::el(NS_DGM, "sampData", C(717), 0, B(1)),
                    Term::el(NS_DGM, "styleData", C(717), 0, B(1)),
                    Term::el(NS_DGM, "clrData", C(717), 0, B(1)),
                    Term::el(NS_DGM, "layoutNode", C(712), 1, B(1)),
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 723: CT_DiagramDefinitionHeader
    Complex {
        attributes: &[
            Attr::required(None, "uniqueId", 1),
            Attr::optional(None, "minVer", 1),
            Attr::optional(None, "defStyle", 1),
            Attr::optional(None, "resId", 12),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "title", C(720), 1, U),
                    Term::el(NS_DGM, "desc", C(721), 1, U),
                    Term::el(NS_DGM, "catLst", C(719), 0, B(1)),
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 724: CT_DiagramDefinitionHeaderLst
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "layoutDefHdr", C(723), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 725: CT_RelIds
    Complex {
        attributes: &[
            Attr::required(NS_R, "dm", 386),
            Attr::required(NS_R, "lo", 386),
            Attr::required(NS_R, "qs", 386),
            Attr::required(NS_R, "cs", 386),
        ],
        content: Content::Empty,
    },
    // 726: CT_ElemPropSet
    Complex {
        attributes: &[
            Attr::optional(None, "presAssocID", 313),
            Attr::optional(None, "presName", 1),
            Attr::optional(None, "presStyleLbl", 1),
            Attr::optional(None, "presStyleIdx", 12),
            Attr::optional(None, "presStyleCnt", 12),
            Attr::optional(None, "loTypeId", 1),
            Attr::optional(None, "loCatId", 1),
            Attr::optional(None, "qsTypeId", 1),
            Attr::optional(None, "qsCatId", 1),
            Attr::optional(None, "csTypeId", 1),
            Attr::optional(None, "csCatId", 1),
            Attr::optional(None, "coherent3DOff", 7),
            Attr::optional(None, "phldrT", 1),
            Attr::optional(None, "phldr", 7),
            Attr::optional(None, "custAng", 12),
            Attr::optional(None, "custFlipVert", 7),
            Attr::optional(None, "custFlipHor", 7),
            Attr::optional(None, "custSzX", 12),
            Attr::optional(None, "custSzY", 12),
            Attr::optional(None, "custScaleX", 314),
            Attr::optional(None, "custScaleY", 314),
            Attr::optional(None, "custT", 7),
            Attr::optional(None, "custLinFactX", 314),
            Attr::optional(None, "custLinFactY", 314),
            Attr::optional(None, "custLinFactNeighborX", 314),
            Attr::optional(None, "custLinFactNeighborY", 314),
            Attr::optional(None, "custRadScaleRad", 314),
            Attr::optional(None, "custRadScaleInc", 314),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "presLayoutVars", C(736), 0, B(1)),
                    Term::el(NS_DGM, "style", C(457), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 727: CT_OrgChart
    Complex {
        attributes: &[
            Attr::optional(None, "val", 7),
        ],
        content: Content::Empty,
    },
    // 728: CT_ChildMax
    Complex {
        attributes: &[
            Attr::optional(None, "val", 319),
        ],
        content: Content::Empty,
    },
    // 729: CT_ChildPref
    Complex {
        attributes: &[
            Attr::optional(None, "val", 319),
        ],
        content: Content::Empty,
    },
    // 730: CT_BulletEnabled
    Complex {
        attributes: &[
            Attr::optional(None, "val", 7),
        ],
        content: Content::Empty,
    },
    // 731: CT_Direction
    Complex {
        attributes: &[
            Attr::optional(None, "val", 315),
        ],
        content: Content::Empty,
    },
    // 732: CT_HierBranchStyle
    Complex {
        attributes: &[
            Attr::optional(None, "val", 316),
        ],
        content: Content::Empty,
    },
    // 733: CT_AnimOne
    Complex {
        attributes: &[
            Attr::optional(None, "val", 317),
        ],
        content: Content::Empty,
    },
    // 734: CT_AnimLvl
    Complex {
        attributes: &[
            Attr::optional(None, "val", 318),
        ],
        content: Content::Empty,
    },
    // 735: CT_ResizeHandles
    Complex {
        attributes: &[
            Attr::optional(None, "val", 320),
        ],
        content: Content::Empty,
    },
    // 736: CT_LayoutVariablePropertySet
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "orgChart", C(727), 0, B(1)),
                    Term::el(NS_DGM, "chMax", C(728), 0, B(1)),
                    Term::el(NS_DGM, "chPref", C(729), 0, B(1)),
                    Term::el(NS_DGM, "bulletEnabled", C(730), 0, B(1)),
                    Term::el(NS_DGM, "dir", C(731), 0, B(1)),
                    Term::el(NS_DGM, "hierBranch", C(732), 0, B(1)),
                    Term::el(NS_DGM, "animOne", C(733), 0, B(1)),
                    Term::el(NS_DGM, "animLvl", C(734), 0, B(1)),
                    Term::el(NS_DGM, "resizeHandles", C(735), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 737: CT_SDName
    Complex {
        attributes: &[
            Attr::optional(None, "lang", 1),
            Attr::required(None, "val", 1),
        ],
        content: Content::Empty,
    },
    // 738: CT_SDDescription
    Complex {
        attributes: &[
            Attr::optional(None, "lang", 1),
            Attr::required(None, "val", 1),
        ],
        content: Content::Empty,
    },
    // 739: CT_SDCategory
    Complex {
        attributes: &[
            Attr::required(None, "type", 5),
            Attr::required(None, "pri", 16),
        ],
        content: Content::Empty,
    },
    // 740: CT_SDCategories
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "cat", C(739), 0, U),
                ],
                0, U,
            )
        ),
    },
    // 741: CT_TextProps
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_A, "sp3d", C(376), 1, B(1)),
                            Term::el(NS_A, "flatTx", C(377), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 742: CT_StyleLabel
    Complex {
        attributes: &[
            Attr::required(None, "name", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "scene3d", C(373), 0, B(1)),
                    Term::el(NS_DGM, "sp3d", C(376), 0, B(1)),
                    Term::el(NS_DGM, "txPr", C(741), 0, B(1)),
                    Term::el(NS_DGM, "style", C(457), 0, B(1)),
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 743: CT_StyleDefinition
    Complex {
        attributes: &[
            Attr::optional(None, "uniqueId", 1),
            Attr::optional(None, "minVer", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "title", C(737), 0, U),
                    Term::el(NS_DGM, "desc", C(738), 0, U),
                    Term::el(NS_DGM, "catLst", C(740), 0, B(1)),
                    Term::el(NS_DGM, "scene3d", C(373), 0, B(1)),
                    Term::el(NS_DGM, "styleLbl", C(742), 1, U),
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 744: CT_StyleDefinitionHeader
    Complex {
        attributes: &[
            Attr::required(None, "uniqueId", 1),
            Attr::optional(None, "minVer", 1),
            Attr::optional(None, "resId", 12),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "title", C(737), 1, U),
                    Term::el(NS_DGM, "desc", C(738), 1, U),
                    Term::el(NS_DGM, "catLst", C(740), 0, B(1)),
                    Term::el(NS_DGM, "extLst", C(324), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 745: CT_StyleDefinitionHeaderLst
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DGM, "styleDefHdr", C(744), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 746: CT_Integer255
    Complex {
        attributes: &[
            Attr::required(NS_M, "val", 372),
        ],
        content: Content::Empty,
    },
    // 747: CT_Integer2
    Complex {
        attributes: &[
            Attr::required(NS_M, "val", 373),
        ],
        content: Content::Empty,
    },
    // 748: CT_SpacingRule
    Complex {
        attributes: &[
            Attr::required(NS_M, "val", 374),
        ],
        content: Content::Empty,
    },
    // 749: CT_UnSignedInteger
    Complex {
        attributes: &[
            Attr::required(NS_M, "val", 375),
        ],
        content: Content::Empty,
    },
    // 750: CT_Char
    Complex {
        attributes: &[
            Attr::required(NS_M, "val", 376),
        ],
        content: Content::Empty,
    },
    // 751: CT_OnOff
    Complex {
        attributes: &[
            Attr::optional(NS_M, "val", 396),
        ],
        content: Content::Empty,
    },
    // 752: CT_String
    Complex {
        attributes: &[
            Attr::optional(NS_M, "val", 398),
        ],
        content: Content::Empty,
    },
    // 753: CT_XAlign
    Complex {
        attributes: &[
            Attr::required(NS_M, "val", 406),
        ],
        content: Content::Empty,
    },
    // 754: CT_YAlign
    Complex {
        attributes: &[
            Attr::required(NS_M, "val", 407),
        ],
        content: Content::Empty,
    },
    // 755: CT_Shp
    Complex {
        attributes: &[
            Attr::required(NS_M, "val", 377),
        ],
        content: Content::Empty,
    },
    // 756: CT_FType
    Complex {
        attributes: &[
            Attr::required(NS_M, "val", 378),
        ],
        content: Content::Empty,
    },
    // 757: CT_LimLoc
    Complex {
        attributes: &[
            Attr::required(NS_M, "val", 379),
        ],
        content: Content::Empty,
    },
    // 758: CT_TopBot
    Complex {
        attributes: &[
            Attr::required(NS_M, "val", 380),
        ],
        content: Content::Empty,
    },
    // 759: CT_Script
    Complex {
        attributes: &[
            Attr::optional(NS_M, "val", 381),
        ],
        content: Content::Empty,
    },
    // 760: CT_Style
    Complex {
        attributes: &[
            Attr::optional(NS_M, "val", 382),
        ],
        content: Content::Empty,
    },
    // 761: CT_ManualBreak
    Complex {
        attributes: &[
            Attr::optional(NS_M, "alnAt", 372),
        ],
        content: Content::Empty,
    },
    // 762: CT_RPR
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "lit", C(751), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_M, "nor", C(751), 0, B(1)),
                            Term::seq(
                                &[
                                    Term::seq(
                                        &[
                                            Term::el(NS_M, "scr", C(759), 0, B(1)),
                                            Term::el(NS_M, "sty", C(760), 0, B(1)),
                                        ],
                                        1, B(1),
                                    ),
                                ],
                                1, B(1),
                            ),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_M, "brk", C(761), 0, B(1)),
                    Term::el(NS_M, "aln", C(751), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 763: CT_Text
    Complex {
        attributes: &[
            Attr::optional(NS_XML, "space", 25),
        ],
        content: Content::Text(398),
    },
    // 764: CT_R
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "rPr", C(762), 0, B(1)),
                    Term::seq(
                        &[
                            Term::el(NS_W, "rPr", C(121), 0, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::choice(
                        &[
                            Term::choice(
                                &[
                                    Term::el(NS_W, "br", C(112), 1, B(1)),
                                    Term::el(NS_W, "t", C(118), 1, B(1)),
                                    Term::el(NS_W, "contentPart", C(77), 1, B(1)),
                                    Term::el(NS_W, "delText", C(118), 1, B(1)),
                                    Term::el(NS_W, "instrText", C(118), 1, B(1)),
                                    Term::el(NS_W, "delInstrText", C(118), 1, B(1)),
                                    Term::el(NS_W, "noBreakHyphen", C(0), 1, B(1)),
                                    Term::el(NS_W, "softHyphen", C(0), 0, B(1)),
                                    Term::el(NS_W, "dayShort", C(0), 0, B(1)),
                                    Term::el(NS_W, "monthShort", C(0), 0, B(1)),
                                    Term::el(NS_W, "yearShort", C(0), 0, B(1)),
                                    Term::el(NS_W, "dayLong", C(0), 0, B(1)),
                                    Term::el(NS_W, "monthLong", C(0), 0, B(1)),
                                    Term::el(NS_W, "yearLong", C(0), 0, B(1)),
                                    Term::el(NS_W, "annotationRef", C(0), 0, B(1)),
                                    Term::el(NS_W, "footnoteRef", C(0), 0, B(1)),
                                    Term::el(NS_W, "endnoteRef", C(0), 0, B(1)),
                                    Term::el(NS_W, "separator", C(0), 0, B(1)),
                                    Term::el(NS_W, "continuationSeparator", C(0), 0, B(1)),
                                    Term::el(NS_W, "sym", C(114), 0, B(1)),
                                    Term::el(NS_W, "pgNum", C(0), 0, B(1)),
                                    Term::el(NS_W, "cr", C(0), 0, B(1)),
                                    Term::el(NS_W, "tab", C(0), 0, B(1)),
                                    Term::el(NS_W, "object", C(78), 1, B(1)),
                                    Term::el(NS_W, "pict", C(79), 1, B(1)),
                                    Term::el(NS_W, "fldChar", C(86), 1, B(1)),
                                    Term::el(NS_W, "ruby", C(132), 1, B(1)),
                                    Term::el(NS_W, "footnoteReference", C(198), 1, B(1)),
                                    Term::el(NS_W, "endnoteReference", C(198), 1, B(1)),
                                    Term::el(NS_W, "commentReference", C(48), 1, B(1)),
                                    Term::el(NS_W, "drawing", C(82), 1, B(1)),
                                    Term::el(NS_W, "ptab", C(113), 0, B(1)),
                                    Term::el(NS_W, "lastRenderedPageBreak", C(0), 0, B(1)),
                                ],
                                1, B(1),
                            ),
                            Term::el(NS_M, "t", C(763), 0, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 765: CT_CtrlPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::seq(
                                &[
                                    Term::el(NS_W, "rPr", C(121), 0, B(1)),
                                ],
                                1, B(1),
                            ),
                            Term::el(NS_W, "ins", C(122), 1, B(1)),
                            Term::el(NS_W, "del", C(123), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 766: CT_AccPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "chr", C(750), 0, B(1)),
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 767: CT_Acc
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "accPr", C(766), 0, B(1)),
                    Term::el(NS_M, "e", C(809), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 768: CT_BarPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "pos", C(758), 0, B(1)),
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 769: CT_Bar
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "barPr", C(768), 0, B(1)),
                    Term::el(NS_M, "e", C(809), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 770: CT_BoxPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "opEmu", C(751), 0, B(1)),
                    Term::el(NS_M, "noBreak", C(751), 0, B(1)),
                    Term::el(NS_M, "diff", C(751), 0, B(1)),
                    Term::el(NS_M, "brk", C(761), 0, B(1)),
                    Term::el(NS_M, "aln", C(751), 0, B(1)),
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 771: CT_Box
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "boxPr", C(770), 0, B(1)),
                    Term::el(NS_M, "e", C(809), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 772: CT_BorderBoxPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "hideTop", C(751), 0, B(1)),
                    Term::el(NS_M, "hideBot", C(751), 0, B(1)),
                    Term::el(NS_M, "hideLeft", C(751), 0, B(1)),
                    Term::el(NS_M, "hideRight", C(751), 0, B(1)),
                    Term::el(NS_M, "strikeH", C(751), 0, B(1)),
                    Term::el(NS_M, "strikeV", C(751), 0, B(1)),
                    Term::el(NS_M, "strikeBLTR", C(751), 0, B(1)),
                    Term::el(NS_M, "strikeTLBR", C(751), 0, B(1)),
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 773: CT_BorderBox
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "borderBoxPr", C(772), 0, B(1)),
                    Term::el(NS_M, "e", C(809), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 774: CT_DPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "begChr", C(750), 0, B(1)),
                    Term::el(NS_M, "sepChr", C(750), 0, B(1)),
                    Term::el(NS_M, "endChr", C(750), 0, B(1)),
                    Term::el(NS_M, "grow", C(751), 0, B(1)),
                    Term::el(NS_M, "shp", C(755), 0, B(1)),
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 775: CT_D
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "dPr", C(774), 0, B(1)),
                    Term::el(NS_M, "e", C(809), 1, U),
                ],
                1, B(1),
            )
        ),
    },
    // 776: CT_EqArrPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "baseJc", C(754), 0, B(1)),
                    Term::el(NS_M, "maxDist", C(751), 0, B(1)),
                    Term::el(NS_M, "objDist", C(751), 0, B(1)),
                    Term::el(NS_M, "rSpRule", C(748), 0, B(1)),
                    Term::el(NS_M, "rSp", C(749), 0, B(1)),
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 777: CT_EqArr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "eqArrPr", C(776), 0, B(1)),
                    Term::el(NS_M, "e", C(809), 1, U),
                ],
                1, B(1),
            )
        ),
    },
    // 778: CT_FPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "type", C(756), 0, B(1)),
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 779: CT_F
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "fPr", C(778), 0, B(1)),
                    Term::el(NS_M, "num", C(809), 1, B(1)),
                    Term::el(NS_M, "den", C(809), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 780: CT_FuncPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 781: CT_Func
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "funcPr", C(780), 0, B(1)),
                    Term::el(NS_M, "fName", C(809), 1, B(1)),
                    Term::el(NS_M, "e", C(809), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 782: CT_GroupChrPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "chr", C(750), 0, B(1)),
                    Term::el(NS_M, "pos", C(758), 0, B(1)),
                    Term::el(NS_M, "vertJc", C(758), 0, B(1)),
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 783: CT_GroupChr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "groupChrPr", C(782), 0, B(1)),
                    Term::el(NS_M, "e", C(809), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 784: CT_LimLowPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 785: CT_LimLow
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "limLowPr", C(784), 0, B(1)),
                    Term::el(NS_M, "e", C(809), 1, B(1)),
                    Term::el(NS_M, "lim", C(809), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 786: CT_LimUppPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 787: CT_LimUpp
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "limUppPr", C(786), 0, B(1)),
                    Term::el(NS_M, "e", C(809), 1, B(1)),
                    Term::el(NS_M, "lim", C(809), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 788: CT_MCPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "count", C(746), 0, B(1)),
                    Term::el(NS_M, "mcJc", C(753), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 789: CT_MC
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "mcPr", C(788), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 790: CT_MCS
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "mc", C(789), 1, U),
                ],
                1, B(1),
            )
        ),
    },
    // 791: CT_MPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "baseJc", C(754), 0, B(1)),
                    Term::el(NS_M, "plcHide", C(751), 0, B(1)),
                    Term::el(NS_M, "rSpRule", C(748), 0, B(1)),
                    Term::el(NS_M, "cGpRule", C(748), 0, B(1)),
                    Term::el(NS_M, "rSp", C(749), 0, B(1)),
                    Term::el(NS_M, "cSp", C(749), 0, B(1)),
                    Term::el(NS_M, "cGp", C(749), 0, B(1)),
                    Term::el(NS_M, "mcs", C(790), 0, B(1)),
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 792: CT_MR
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "e", C(809), 1, U),
                ],
                1, B(1),
            )
        ),
    },
    // 793: CT_M
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "mPr", C(791), 0, B(1)),
                    Term::el(NS_M, "mr", C(792), 1, U),
                ],
                1, B(1),
            )
        ),
    },
    // 794: CT_NaryPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "chr", C(750), 0, B(1)),
                    Term::el(NS_M, "limLoc", C(757), 0, B(1)),
                    Term::el(NS_M, "grow", C(751), 0, B(1)),
                    Term::el(NS_M, "subHide", C(751), 0, B(1)),
                    Term::el(NS_M, "supHide", C(751), 0, B(1)),
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 795: CT_Nary
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "naryPr", C(794), 0, B(1)),
                    Term::el(NS_M, "sub", C(809), 1, B(1)),
                    Term::el(NS_M, "sup", C(809), 1, B(1)),
                    Term::el(NS_M, "e", C(809), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 796: CT_PhantPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "show", C(751), 0, B(1)),
                    Term::el(NS_M, "zeroWid", C(751), 0, B(1)),
                    Term::el(NS_M, "zeroAsc", C(751), 0, B(1)),
                    Term::el(NS_M, "zeroDesc", C(751), 0, B(1)),
                    Term::el(NS_M, "transp", C(751), 0, B(1)),
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 797: CT_Phant
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "phantPr", C(796), 0, B(1)),
                    Term::el(NS_M, "e", C(809), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 798: CT_RadPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "degHide", C(751), 0, B(1)),
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 799: CT_Rad
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "radPr", C(798), 0, B(1)),
                    Term::el(NS_M, "deg", C(809), 1, B(1)),
                    Term::el(NS_M, "e", C(809), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 800: CT_SPrePr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 801: CT_SPre
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "sPrePr", C(800), 0, B(1)),
                    Term::el(NS_M, "sub", C(809), 1, B(1)),
                    Term::el(NS_M, "sup", C(809), 1, B(1)),
                    Term::el(NS_M, "e", C(809), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 802: CT_SSubPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 803: CT_SSub
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "sSubPr", C(802), 0, B(1)),
                    Term::el(NS_M, "e", C(809), 1, B(1)),
                    Term::el(NS_M, "sub", C(809), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 804: CT_SSubSupPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "alnScr", C(751), 0, B(1)),
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 805: CT_SSubSup
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "sSubSupPr", C(804), 0, B(1)),
                    Term::el(NS_M, "e", C(809), 1, B(1)),
                    Term::el(NS_M, "sub", C(809), 1, B(1)),
                    Term::el(NS_M, "sup", C(809), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 806: CT_SSupPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 807: CT_SSup
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "sSupPr", C(806), 0, B(1)),
                    Term::el(NS_M, "e", C(809), 1, B(1)),
                    Term::el(NS_M, "sup", C(809), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 808: CT_OMathArgPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "argSz", C(747), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 809: CT_OMathArg
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "argPr", C(808), 0, B(1)),
                    Term::choice(
                        &[
                            Term::choice(
                                &[
                                    Term::el(NS_M, "acc", C(767), 1, B(1)),
                                    Term::el(NS_M, "bar", C(769), 1, B(1)),
                                    Term::el(NS_M, "box", C(771), 1, B(1)),
                                    Term::el(NS_M, "borderBox", C(773), 1, B(1)),
                                    Term::el(NS_M, "d", C(775), 1, B(1)),
                                    Term::el(NS_M, "eqArr", C(777), 1, B(1)),
                                    Term::el(NS_M, "f", C(779), 1, B(1)),
                                    Term::el(NS_M, "func", C(781), 1, B(1)),
                                    Term::el(NS_M, "groupChr", C(783), 1, B(1)),
                                    Term::el(NS_M, "limLow", C(785), 1, B(1)),
                                    Term::el(NS_M, "limUpp", C(787), 1, B(1)),
                                    Term::el(NS_M, "m", C(793), 1, B(1)),
                                    Term::el(NS_M, "nary", C(795), 1, B(1)),
                                    Term::el(NS_M, "phant", C(797), 1, B(1)),
                                    Term::el(NS_M, "rad", C(799), 1, B(1)),
                                    Term::el(NS_M, "sPre", C(801), 1, B(1)),
                                    Term::el(NS_M, "sSub", C(803), 1, B(1)),
                                    Term::el(NS_M, "sSubSup", C(805), 1, B(1)),
                                    Term::el(NS_M, "sSup", C(807), 1, B(1)),
                                    Term::el(NS_M, "r", C(764), 1, B(1)),
                                ],
                                1, B(1),
                            ),
                            Term::choice(
                                &[
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "customXml", C(157), 1, B(1)),
                                            Term::el(NS_W, "fldSimple", C(83), 0, U),
                                            Term::el(NS_W, "hyperlink", C(87), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "smartTag", C(158), 1, B(1)),
                                            Term::el(NS_W, "sdt", C(153), 1, B(1)),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                                    Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                                    Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                                    Term::choice(
                                                        &[
                                                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                                        ],
                                                        0, U,
                                                    ),
                                                    Term::el(NS_W, "ins", C(67), 0, B(1)),
                                                    Term::el(NS_W, "del", C(67), 0, B(1)),
                                                    Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                                    Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                                    Term::choice(
                                                        &[
                                                            Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                                            Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                                        ],
                                                        0, U,
                                                    ),
                                                ],
                                                0, U,
                                            ),
                                        ],
                                        0, U,
                                    ),
                                ],
                                1, B(1),
                            ),
                        ],
                        0, U,
                    ),
                    Term::el(NS_M, "ctrlPr", C(765), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 810: CT_OMathJc
    Complex {
        attributes: &[
            Attr::optional(NS_M, "val", 383),
        ],
        content: Content::Empty,
    },
    // 811: CT_OMathParaPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "jc", C(810), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 812: CT_TwipsMeasure
    Complex {
        attributes: &[
            Attr::required(NS_M, "val", 403),
        ],
        content: Content::Empty,
    },
    // 813: CT_BreakBin
    Complex {
        attributes: &[
            Attr::optional(NS_M, "val", 384),
        ],
        content: Content::Empty,
    },
    // 814: CT_BreakBinSub
    Complex {
        attributes: &[
            Attr::optional(NS_M, "val", 385),
        ],
        content: Content::Empty,
    },
    // 815: CT_MathPr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "mathFont", C(752), 0, B(1)),
                    Term::el(NS_M, "brkBin", C(813), 0, B(1)),
                    Term::el(NS_M, "brkBinSub", C(814), 0, B(1)),
                    Term::el(NS_M, "smallFrac", C(751), 0, B(1)),
                    Term::el(NS_M, "dispDef", C(751), 0, B(1)),
                    Term::el(NS_M, "lMargin", C(812), 0, B(1)),
                    Term::el(NS_M, "rMargin", C(812), 0, B(1)),
                    Term::el(NS_M, "defJc", C(810), 0, B(1)),
                    Term::el(NS_M, "preSp", C(812), 0, B(1)),
                    Term::el(NS_M, "postSp", C(812), 0, B(1)),
                    Term::el(NS_M, "interSp", C(812), 0, B(1)),
                    Term::el(NS_M, "intraSp", C(812), 0, B(1)),
                    Term::choice(
                        &[
                            Term::el(NS_M, "wrapIndent", C(812), 1, B(1)),
                            Term::el(NS_M, "wrapRight", C(751), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                    Term::el(NS_M, "intLim", C(757), 0, B(1)),
                    Term::el(NS_M, "naryLim", C(757), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 816: CT_OMathPara
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_M, "oMathParaPr", C(811), 0, B(1)),
                    Term::el(NS_M, "oMath", C(817), 1, U),
                ],
                1, B(1),
            )
        ),
    },
    // 817: CT_OMath
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::choice(
                                &[
                                    Term::el(NS_M, "acc", C(767), 1, B(1)),
                                    Term::el(NS_M, "bar", C(769), 1, B(1)),
                                    Term::el(NS_M, "box", C(771), 1, B(1)),
                                    Term::el(NS_M, "borderBox", C(773), 1, B(1)),
                                    Term::el(NS_M, "d", C(775), 1, B(1)),
                                    Term::el(NS_M, "eqArr", C(777), 1, B(1)),
                                    Term::el(NS_M, "f", C(779), 1, B(1)),
                                    Term::el(NS_M, "func", C(781), 1, B(1)),
                                    Term::el(NS_M, "groupChr", C(783), 1, B(1)),
                                    Term::el(NS_M, "limLow", C(785), 1, B(1)),
                                    Term::el(NS_M, "limUpp", C(787), 1, B(1)),
                                    Term::el(NS_M, "m", C(793), 1, B(1)),
                                    Term::el(NS_M, "nary", C(795), 1, B(1)),
                                    Term::el(NS_M, "phant", C(797), 1, B(1)),
                                    Term::el(NS_M, "rad", C(799), 1, B(1)),
                                    Term::el(NS_M, "sPre", C(801), 1, B(1)),
                                    Term::el(NS_M, "sSub", C(803), 1, B(1)),
                                    Term::el(NS_M, "sSubSup", C(805), 1, B(1)),
                                    Term::el(NS_M, "sSup", C(807), 1, B(1)),
                                    Term::el(NS_M, "r", C(764), 1, B(1)),
                                ],
                                1, B(1),
                            ),
                            Term::choice(
                                &[
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "customXml", C(157), 1, B(1)),
                                            Term::el(NS_W, "fldSimple", C(83), 0, U),
                                            Term::el(NS_W, "hyperlink", C(87), 1, B(1)),
                                        ],
                                        0, U,
                                    ),
                                    Term::choice(
                                        &[
                                            Term::el(NS_W, "smartTag", C(158), 1, B(1)),
                                            Term::el(NS_W, "sdt", C(153), 1, B(1)),
                                            Term::choice(
                                                &[
                                                    Term::el(NS_W, "proofErr", C(115), 0, B(1)),
                                                    Term::el(NS_W, "permStart", C(117), 0, B(1)),
                                                    Term::el(NS_W, "permEnd", C(116), 0, B(1)),
                                                    Term::choice(
                                                        &[
                                                            Term::el(NS_W, "bookmarkStart", C(54), 1, B(1)),
                                                            Term::el(NS_W, "bookmarkEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "moveFromRangeStart", C(55), 1, B(1)),
                                                            Term::el(NS_W, "moveFromRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "moveToRangeStart", C(55), 1, B(1)),
                                                            Term::el(NS_W, "moveToRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "commentRangeStart", C(52), 1, B(1)),
                                                            Term::el(NS_W, "commentRangeEnd", C(52), 1, B(1)),
                                                            Term::el(NS_W, "customXmlInsRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlInsRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlDelRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlDelRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveFromRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveFromRangeEnd", C(48), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveToRangeStart", C(49), 1, B(1)),
                                                            Term::el(NS_W, "customXmlMoveToRangeEnd", C(48), 1, B(1)),
                                                        ],
                                                        0, U,
                                                    ),
                                                    Term::el(NS_W, "ins", C(67), 0, B(1)),
                                                    Term::el(NS_W, "del", C(67), 0, B(1)),
                                                    Term::el(NS_W, "moveFrom", C(67), 1, B(1)),
                                                    Term::el(NS_W, "moveTo", C(67), 1, B(1)),
                                                    Term::choice(
                                                        &[
                                                            Term::el(NS_M, "oMathPara", C(816), 1, B(1)),
                                                            Term::el(NS_M, "oMath", C(817), 1, B(1)),
                                                        ],
                                                        0, U,
                                                    ),
                                                ],
                                                0, U,
                                            ),
                                        ],
                                        0, U,
                                    ),
                                ],
                                1, B(1),
                            ),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 818: CT_Empty
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 819: CT_Null
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 820: CT_Vector
    Complex {
        attributes: &[
            Attr::required(None, "baseType", 415),
            Attr::required(None, "size", 16),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_VT, "variant", C(822), 1, B(1)),
                    Term::el(NS_VT, "i1", S(14), 1, B(1)),
                    Term::el(NS_VT, "i2", S(13), 1, B(1)),
                    Term::el(NS_VT, "i4", S(12), 1, B(1)),
                    Term::el(NS_VT, "i8", S(11), 1, B(1)),
                    Term::el(NS_VT, "ui1", S(18), 1, B(1)),
                    Term::el(NS_VT, "ui2", S(17), 1, B(1)),
                    Term::el(NS_VT, "ui4", S(16), 1, B(1)),
                    Term::el(NS_VT, "ui8", S(15), 1, B(1)),
                    Term::el(NS_VT, "r4", S(21), 1, B(1)),
                    Term::el(NS_VT, "r8", S(20), 1, B(1)),
                    Term::el(NS_VT, "lpstr", S(1), 1, B(1)),
                    Term::el(NS_VT, "lpwstr", S(1), 1, B(1)),
                    Term::el(NS_VT, "bstr", S(1), 1, B(1)),
                    Term::el(NS_VT, "date", S(24), 1, B(1)),
                    Term::el(NS_VT, "filetime", S(24), 1, B(1)),
                    Term::el(NS_VT, "bool", S(7), 1, B(1)),
                    Term::el(NS_VT, "cy", S(417), 1, B(1)),
                    Term::el(NS_VT, "error", S(418), 1, B(1)),
                    Term::el(NS_VT, "clsid", S(395), 1, B(1)),
                ],
                1, U,
            )
        ),
    },
    // 821: CT_Array
    Complex {
        attributes: &[
            Attr::required(None, "lBounds", 12),
            Attr::required(None, "uBounds", 12),
            Attr::required(None, "baseType", 416),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_VT, "variant", C(822), 1, B(1)),
                    Term::el(NS_VT, "i1", S(14), 1, B(1)),
                    Term::el(NS_VT, "i2", S(13), 1, B(1)),
                    Term::el(NS_VT, "i4", S(12), 1, B(1)),
                    Term::el(NS_VT, "int", S(12), 1, B(1)),
                    Term::el(NS_VT, "ui1", S(18), 1, B(1)),
                    Term::el(NS_VT, "ui2", S(17), 1, B(1)),
                    Term::el(NS_VT, "ui4", S(16), 1, B(1)),
                    Term::el(NS_VT, "uint", S(16), 1, B(1)),
                    Term::el(NS_VT, "r4", S(21), 1, B(1)),
                    Term::el(NS_VT, "r8", S(20), 1, B(1)),
                    Term::el(NS_VT, "decimal", S(19), 1, B(1)),
                    Term::el(NS_VT, "bstr", S(1), 1, B(1)),
                    Term::el(NS_VT, "date", S(24), 1, B(1)),
                    Term::el(NS_VT, "bool", S(7), 1, B(1)),
                    Term::el(NS_VT, "error", S(418), 1, B(1)),
                    Term::el(NS_VT, "cy", S(417), 1, B(1)),
                ],
                1, U,
            )
        ),
    },
    // 822: CT_Variant
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_VT, "variant", C(822), 1, B(1)),
                    Term::el(NS_VT, "vector", C(820), 1, B(1)),
                    Term::el(NS_VT, "array", C(821), 1, B(1)),
                    Term::el(NS_VT, "blob", S(23), 1, B(1)),
                    Term::el(NS_VT, "oblob", S(23), 1, B(1)),
                    Term::el(NS_VT, "empty", C(818), 1, B(1)),
                    Term::el(NS_VT, "null", C(819), 1, B(1)),
                    Term::el(NS_VT, "i1", S(14), 1, B(1)),
                    Term::el(NS_VT, "i2", S(13), 1, B(1)),
                    Term::el(NS_VT, "i4", S(12), 1, B(1)),
                    Term::el(NS_VT, "i8", S(11), 1, B(1)),
                    Term::el(NS_VT, "int", S(12), 1, B(1)),
                    Term::el(NS_VT, "ui1", S(18), 1, B(1)),
                    Term::el(NS_VT, "ui2", S(17), 1, B(1)),
                    Term::el(NS_VT, "ui4", S(16), 1, B(1)),
                    Term::el(NS_VT, "ui8", S(15), 1, B(1)),
                    Term::el(NS_VT, "uint", S(16), 1, B(1)),
                    Term::el(NS_VT, "r4", S(21), 1, B(1)),
                    Term::el(NS_VT, "r8", S(20), 1, B(1)),
                    Term::el(NS_VT, "decimal", S(19), 1, B(1)),
                    Term::el(NS_VT, "lpstr", S(1), 1, B(1)),
                    Term::el(NS_VT, "lpwstr", S(1), 1, B(1)),
                    Term::el(NS_VT, "bstr", S(1), 1, B(1)),
                    Term::el(NS_VT, "date", S(24), 1, B(1)),
                    Term::el(NS_VT, "filetime", S(24), 1, B(1)),
                    Term::el(NS_VT, "bool", S(7), 1, B(1)),
                    Term::el(NS_VT, "cy", S(417), 1, B(1)),
                    Term::el(NS_VT, "error", S(418), 1, B(1)),
                    Term::el(NS_VT, "stream", S(23), 1, B(1)),
                    Term::el(NS_VT, "ostream", S(23), 1, B(1)),
                    Term::el(NS_VT, "storage", S(23), 1, B(1)),
                    Term::el(NS_VT, "ostorage", S(23), 1, B(1)),
                    Term::el(NS_VT, "vstream", C(823), 1, B(1)),
                    Term::el(NS_VT, "clsid", S(395), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 823: CT_Vstream
    Complex {
        attributes: &[
            Attr::optional(None, "version", 395),
        ],
        content: Content::Text(23),
    },
    // 824: CT_Properties
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::all(
                &[
                    Term::el(NS_EP, "Template", S(1), 0, B(1)),
                    Term::el(NS_EP, "Manager", S(1), 0, B(1)),
                    Term::el(NS_EP, "Company", S(1), 0, B(1)),
                    Term::el(NS_EP, "Pages", S(12), 0, B(1)),
                    Term::el(NS_EP, "Words", S(12), 0, B(1)),
                    Term::el(NS_EP, "Characters", S(12), 0, B(1)),
                    Term::el(NS_EP, "PresentationFormat", S(1), 0, B(1)),
                    Term::el(NS_EP, "Lines", S(12), 0, B(1)),
                    Term::el(NS_EP, "Paragraphs", S(12), 0, B(1)),
                    Term::el(NS_EP, "Slides", S(12), 0, B(1)),
                    Term::el(NS_EP, "Notes", S(12), 0, B(1)),
                    Term::el(NS_EP, "TotalTime", S(12), 0, B(1)),
                    Term::el(NS_EP, "HiddenSlides", S(12), 0, B(1)),
                    Term::el(NS_EP, "MMClips", S(12), 0, B(1)),
                    Term::el(NS_EP, "ScaleCrop", S(7), 0, B(1)),
                    Term::el(NS_EP, "HeadingPairs", C(825), 0, B(1)),
                    Term::el(NS_EP, "TitlesOfParts", C(826), 0, B(1)),
                    Term::el(NS_EP, "LinksUpToDate", S(7), 0, B(1)),
                    Term::el(NS_EP, "CharactersWithSpaces", S(12), 0, B(1)),
                    Term::el(NS_EP, "SharedDoc", S(7), 0, B(1)),
                    Term::el(NS_EP, "HyperlinkBase", S(1), 0, B(1)),
                    Term::el(NS_EP, "HLinks", C(825), 0, B(1)),
                    Term::el(NS_EP, "HyperlinksChanged", S(7), 0, B(1)),
                    Term::el(NS_EP, "DigSig", C(827), 0, B(1)),
                    Term::el(NS_EP, "Application", S(1), 0, B(1)),
                    Term::el(NS_EP, "AppVersion", S(1), 0, B(1)),
                    Term::el(NS_EP, "DocSecurity", S(12), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 825: CT_VectorVariant
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_VT, "vector", C(820), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 826: CT_VectorLpstr
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_VT, "vector", C(820), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 827: CT_DigSigBlob
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_VT, "blob", S(23), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 828: CT_Properties
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_OP, "property", C(829), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 829: CT_Property
    Complex {
        attributes: &[
            Attr::required(None, "fmtid", 395),
            Attr::required(None, "pid", 12),
            Attr::optional(None, "name", 1),
            Attr::optional(None, "linkTarget", 1),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_VT, "vector", C(820), 1, B(1)),
                    Term::el(NS_VT, "array", C(821), 1, B(1)),
                    Term::el(NS_VT, "blob", S(23), 1, B(1)),
                    Term::el(NS_VT, "oblob", S(23), 1, B(1)),
                    Term::el(NS_VT, "empty", C(818), 1, B(1)),
                    Term::el(NS_VT, "null", C(819), 1, B(1)),
                    Term::el(NS_VT, "i1", S(14), 1, B(1)),
                    Term::el(NS_VT, "i2", S(13), 1, B(1)),
                    Term::el(NS_VT, "i4", S(12), 1, B(1)),
                    Term::el(NS_VT, "i8", S(11), 1, B(1)),
                    Term::el(NS_VT, "int", S(12), 1, B(1)),
                    Term::el(NS_VT, "ui1", S(18), 1, B(1)),
                    Term::el(NS_VT, "ui2", S(17), 1, B(1)),
                    Term::el(NS_VT, "ui4", S(16), 1, B(1)),
                    Term::el(NS_VT, "ui8", S(15), 1, B(1)),
                    Term::el(NS_VT, "uint", S(16), 1, B(1)),
                    Term::el(NS_VT, "r4", S(21), 1, B(1)),
                    Term::el(NS_VT, "r8", S(20), 1, B(1)),
                    Term::el(NS_VT, "decimal", S(19), 1, B(1)),
                    Term::el(NS_VT, "lpstr", S(1), 1, B(1)),
                    Term::el(NS_VT, "lpwstr", S(1), 1, B(1)),
                    Term::el(NS_VT, "bstr", S(1), 1, B(1)),
                    Term::el(NS_VT, "date", S(24), 1, B(1)),
                    Term::el(NS_VT, "filetime", S(24), 1, B(1)),
                    Term::el(NS_VT, "bool", S(7), 1, B(1)),
                    Term::el(NS_VT, "cy", S(417), 1, B(1)),
                    Term::el(NS_VT, "error", S(418), 1, B(1)),
                    Term::el(NS_VT, "stream", S(23), 1, B(1)),
                    Term::el(NS_VT, "ostream", S(23), 1, B(1)),
                    Term::el(NS_VT, "storage", S(23), 1, B(1)),
                    Term::el(NS_VT, "ostorage", S(23), 1, B(1)),
                    Term::el(NS_VT, "vstream", C(823), 1, B(1)),
                    Term::el(NS_VT, "clsid", S(395), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 830: CT_DatastoreSchemaRef
    Complex {
        attributes: &[
            Attr::required(NS_DS, "uri", 1),
        ],
        content: Content::Empty,
    },
    // 831: CT_DatastoreSchemaRefs
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DS, "schemaRef", C(830), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 832: CT_DatastoreItem
    Complex {
        attributes: &[
            Attr::required(NS_DS, "itemID", 395),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_DS, "schemaRefs", C(831), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 833: CT_Schema
    Complex {
        attributes: &[
            Attr::optional(NS_SL, "uri", 1),
            Attr::optional(NS_SL, "manifestLocation", 1),
            Attr::optional(NS_SL, "schemaLocation", 1),
            Attr::optional(NS_SL, "schemaLanguage", 2),
        ],
        content: Content::Empty,
    },
    // 834: CT_SchemaLibrary
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_SL, "schema", C(833), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 835: CT_NameListType
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_B, "Person", C(836), 1, U),
                ],
                1, B(1),
            )
        ),
    },
    // 836: CT_PersonType
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_B, "Last", S(398), 0, U),
                    Term::el(NS_B, "First", S(398), 0, U),
                    Term::el(NS_B, "Middle", S(398), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 837: CT_NameType
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_B, "NameList", C(835), 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 838: CT_NameOrCorporateType
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_B, "NameList", C(835), 1, B(1)),
                            Term::el(NS_B, "Corporate", S(398), 1, B(1)),
                        ],
                        0, B(1),
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 839: CT_AuthorType
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_B, "Artist", C(837), 1, B(1)),
                            Term::el(NS_B, "Author", C(838), 1, B(1)),
                            Term::el(NS_B, "BookAuthor", C(837), 1, B(1)),
                            Term::el(NS_B, "Compiler", C(837), 1, B(1)),
                            Term::el(NS_B, "Composer", C(837), 1, B(1)),
                            Term::el(NS_B, "Conductor", C(837), 1, B(1)),
                            Term::el(NS_B, "Counsel", C(837), 1, B(1)),
                            Term::el(NS_B, "Director", C(837), 1, B(1)),
                            Term::el(NS_B, "Editor", C(837), 1, B(1)),
                            Term::el(NS_B, "Interviewee", C(837), 1, B(1)),
                            Term::el(NS_B, "Interviewer", C(837), 1, B(1)),
                            Term::el(NS_B, "Inventor", C(837), 1, B(1)),
                            Term::el(NS_B, "Performer", C(838), 1, B(1)),
                            Term::el(NS_B, "ProducerName", C(837), 1, B(1)),
                            Term::el(NS_B, "Translator", C(837), 1, B(1)),
                            Term::el(NS_B, "Writer", C(837), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 840: CT_SourceType
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_B, "AbbreviatedCaseNumber", S(398), 1, B(1)),
                            Term::el(NS_B, "AlbumTitle", S(398), 1, B(1)),
                            Term::el(NS_B, "Author", C(839), 1, B(1)),
                            Term::el(NS_B, "BookTitle", S(398), 1, B(1)),
                            Term::el(NS_B, "Broadcaster", S(398), 1, B(1)),
                            Term::el(NS_B, "BroadcastTitle", S(398), 1, B(1)),
                            Term::el(NS_B, "CaseNumber", S(398), 1, B(1)),
                            Term::el(NS_B, "ChapterNumber", S(398), 1, B(1)),
                            Term::el(NS_B, "City", S(398), 1, B(1)),
                            Term::el(NS_B, "Comments", S(398), 1, B(1)),
                            Term::el(NS_B, "ConferenceName", S(398), 1, B(1)),
                            Term::el(NS_B, "CountryRegion", S(398), 1, B(1)),
                            Term::el(NS_B, "Court", S(398), 1, B(1)),
                            Term::el(NS_B, "Day", S(398), 1, B(1)),
                            Term::el(NS_B, "DayAccessed", S(398), 1, B(1)),
                            Term::el(NS_B, "Department", S(398), 1, B(1)),
                            Term::el(NS_B, "Distributor", S(398), 1, B(1)),
                            Term::el(NS_B, "Edition", S(398), 1, B(1)),
                            Term::el(NS_B, "Guid", S(398), 1, B(1)),
                            Term::el(NS_B, "Institution", S(398), 1, B(1)),
                            Term::el(NS_B, "InternetSiteTitle", S(398), 1, B(1)),
                            Term::el(NS_B, "Issue", S(398), 1, B(1)),
                            Term::el(NS_B, "JournalName", S(398), 1, B(1)),
                            Term::el(NS_B, "LCID", S(387), 1, B(1)),
                            Term::el(NS_B, "Medium", S(398), 1, B(1)),
                            Term::el(NS_B, "Month", S(398), 1, B(1)),
                            Term::el(NS_B, "MonthAccessed", S(398), 1, B(1)),
                            Term::el(NS_B, "NumberVolumes", S(398), 1, B(1)),
                            Term::el(NS_B, "Pages", S(398), 1, B(1)),
                            Term::el(NS_B, "PatentNumber", S(398), 1, B(1)),
                            Term::el(NS_B, "PeriodicalTitle", S(398), 1, B(1)),
                            Term::el(NS_B, "ProductionCompany", S(398), 1, B(1)),
                            Term::el(NS_B, "PublicationTitle", S(398), 1, B(1)),
                            Term::el(NS_B, "Publisher", S(398), 1, B(1)),
                            Term::el(NS_B, "RecordingNumber", S(398), 1, B(1)),
                            Term::el(NS_B, "RefOrder", S(398), 1, B(1)),
                            Term::el(NS_B, "Reporter", S(398), 1, B(1)),
                            Term::el(NS_B, "SourceType", S(419), 1, B(1)),
                            Term::el(NS_B, "ShortTitle", S(398), 1, B(1)),
                            Term::el(NS_B, "StandardNumber", S(398), 1, B(1)),
                            Term::el(NS_B, "StateProvince", S(398), 1, B(1)),
                            Term::el(NS_B, "Station", S(398), 1, B(1)),
                            Term::el(NS_B, "Tag", S(398), 1, B(1)),
                            Term::el(NS_B, "Theater", S(398), 1, B(1)),
                            Term::el(NS_B, "ThesisType", S(398), 1, B(1)),
                            Term::el(NS_B, "Title", S(398), 1, B(1)),
                            Term::el(NS_B, "Type", S(398), 1, B(1)),
                            Term::el(NS_B, "URL", S(398), 1, B(1)),
                            Term::el(NS_B, "Version", S(398), 1, B(1)),
                            Term::el(NS_B, "Volume", S(398), 1, B(1)),
                            Term::el(NS_B, "Year", S(398), 1, B(1)),
                            Term::el(NS_B, "YearAccessed", S(398), 1, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 841: CT_Sources
    Complex {
        attributes: &[
            Attr::optional(None, "SelectedStyle", 398),
            Attr::optional(None, "StyleName", 398),
            Attr::optional(None, "URI", 398),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_B, "Source", C(840), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 842: CT_AdditionalCharacteristics
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_AC, "characteristic", C(843), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 843: CT_Characteristic
    Complex {
        attributes: &[
            Attr::required(None, "name", 1),
            Attr::required(None, "relation", 420),
            Attr::required(None, "val", 1),
            Attr::optional(None, "vocabulary", 5),
        ],
        content: Content::Empty,
    },
    // 844: CT_Shape
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "style", 1),
            Attr::optional(None, "href", 1),
            Attr::optional(None, "target", 1),
            Attr::optional(None, "class", 1),
            Attr::optional(None, "title", 1),
            Attr::optional(None, "alt", 1),
            Attr::optional(None, "coordsize", 1),
            Attr::optional(None, "coordorigin", 1),
            Attr::optional(None, "wrapcoords", 1),
            Attr::optional(None, "print", 400),
            Attr::optional(NS_O, "spid", 1),
            Attr::optional(NS_O, "oned", 400),
            Attr::optional(NS_O, "regroupid", 8),
            Attr::optional(NS_O, "doubleclicknotify", 400),
            Attr::optional(NS_O, "button", 400),
            Attr::optional(NS_O, "userhidden", 400),
            Attr::optional(NS_O, "bullet", 400),
            Attr::optional(NS_O, "hr", 400),
            Attr::optional(NS_O, "hrstd", 400),
            Attr::optional(NS_O, "hrnoshade", 400),
            Attr::optional(NS_O, "hrpct", 21),
            Attr::optional(NS_O, "hralign", 449),
            Attr::optional(NS_O, "allowincell", 400),
            Attr::optional(NS_O, "allowoverlap", 400),
            Attr::optional(NS_O, "userdrawn", 400),
            Attr::optional(NS_O, "bordertopcolor", 1),
            Attr::optional(NS_O, "borderleftcolor", 1),
            Attr::optional(NS_O, "borderbottomcolor", 1),
            Attr::optional(NS_O, "borderrightcolor", 1),
            Attr::optional(NS_O, "dgmlayout", 441),
            Attr::optional(NS_O, "dgmnodekind", 8),
            Attr::optional(NS_O, "dgmlayoutmru", 441),
            Attr::optional(NS_O, "insetmode", 438),
            Attr::optional(None, "chromakey", 394),
            Attr::optional(None, "filled", 400),
            Attr::optional(None, "fillcolor", 394),
            Attr::optional(None, "opacity", 1),
            Attr::optional(None, "stroked", 400),
            Attr::optional(None, "strokecolor", 394),
            Attr::optional(None, "strokeweight", 1),
            Attr::optional(None, "insetpen", 400),
            Attr::optional(NS_O, "spt", 21),
            Attr::optional(NS_O, "connectortype", 448),
            Attr::optional(NS_O, "bwmode", 436),
            Attr::optional(NS_O, "bwpure", 436),
            Attr::optional(NS_O, "bwnormal", 436),
            Attr::optional(NS_O, "forcedash", 400),
            Attr::optional(NS_O, "oleicon", 400),
            Attr::optional(NS_O, "ole", 401),
            Attr::optional(NS_O, "preferrelative", 400),
            Attr::optional(NS_O, "cliptowrap", 400),
            Attr::optional(NS_O, "clip", 400),
            Attr::optional(None, "type", 1),
            Attr::optional(None, "adj", 1),
            Attr::optional(None, "path", 1),
            Attr::optional(NS_O, "gfxdata", 23),
            Attr::optional(None, "equationxml", 1),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_V, "path", C(854), 1, B(1)),
                            Term::el(NS_V, "formulas", C(849), 1, B(1)),
                            Term::el(NS_V, "handles", C(851), 1, B(1)),
                            Term::el(NS_V, "fill", C(848), 1, B(1)),
                            Term::el(NS_V, "stroke", C(856), 1, B(1)),
                            Term::el(NS_V, "shadow", C(855), 1, B(1)),
                            Term::el(NS_V, "textbox", C(857), 1, B(1)),
                            Term::el(NS_V, "textpath", C(858), 1, B(1)),
                            Term::el(NS_V, "imagedata", C(853), 1, B(1)),
                            Term::el(NS_O, "skew", C(883), 1, B(1)),
                            Term::el(NS_O, "extrusion", C(884), 1, B(1)),
                            Term::el(NS_O, "callout", C(885), 1, B(1)),
                            Term::el(NS_O, "lock", C(886), 1, B(1)),
                            Term::el(NS_O, "clippath", C(890), 1, B(1)),
                            Term::el(NS_O, "signatureline", C(869), 1, B(1)),
                            Term::el(NS_W10, "wrap", C(893), 1, B(1)),
                            Term::el(NS_W10, "anchorlock", C(894), 1, B(1)),
                            Term::el(NS_W10, "bordertop", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderbottom", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderleft", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderright", C(892), 1, B(1)),
                            Term::el(NS_X, "ClientData", C(895), 0, B(1)),
                            Term::el(NS_PVML, "textdata", C(897), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_O, "ink", C(868), 1, B(1)),
                    Term::el(NS_PVML, "iscomment", C(896), 1, B(1)),
                    Term::el(NS_O, "equationxml", C(878), 1, B(1)),
                ],
                1, U,
            )
        ),
    },
    // 845: CT_Shapetype
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "style", 1),
            Attr::optional(None, "href", 1),
            Attr::optional(None, "target", 1),
            Attr::optional(None, "class", 1),
            Attr::optional(None, "title", 1),
            Attr::optional(None, "alt", 1),
            Attr::optional(None, "coordsize", 1),
            Attr::optional(None, "coordorigin", 1),
            Attr::optional(None, "wrapcoords", 1),
            Attr::optional(None, "print", 400),
            Attr::optional(NS_O, "spid", 1),
            Attr::optional(NS_O, "oned", 400),
            Attr::optional(NS_O, "regroupid", 8),
            Attr::optional(NS_O, "doubleclicknotify", 400),
            Attr::optional(NS_O, "button", 400),
            Attr::optional(NS_O, "userhidden", 400),
            Attr::optional(NS_O, "bullet", 400),
            Attr::optional(NS_O, "hr", 400),
            Attr::optional(NS_O, "hrstd", 400),
            Attr::optional(NS_O, "hrnoshade", 400),
            Attr::optional(NS_O, "hrpct", 21),
            Attr::optional(NS_O, "hralign", 449),
            Attr::optional(NS_O, "allowincell", 400),
            Attr::optional(NS_O, "allowoverlap", 400),
            Attr::optional(NS_O, "userdrawn", 400),
            Attr::optional(NS_O, "bordertopcolor", 1),
            Attr::optional(NS_O, "borderleftcolor", 1),
            Attr::optional(NS_O, "borderbottomcolor", 1),
            Attr::optional(NS_O, "borderrightcolor", 1),
            Attr::optional(NS_O, "dgmlayout", 441),
            Attr::optional(NS_O, "dgmnodekind", 8),
            Attr::optional(NS_O, "dgmlayoutmru", 441),
            Attr::optional(NS_O, "insetmode", 438),
            Attr::optional(None, "chromakey", 394),
            Attr::optional(None, "filled", 400),
            Attr::optional(None, "fillcolor", 394),
            Attr::optional(None, "opacity", 1),
            Attr::optional(None, "stroked", 400),
            Attr::optional(None, "strokecolor", 394),
            Attr::optional(None, "strokeweight", 1),
            Attr::optional(None, "insetpen", 400),
            Attr::optional(NS_O, "spt", 21),
            Attr::optional(NS_O, "connectortype", 448),
            Attr::optional(NS_O, "bwmode", 436),
            Attr::optional(NS_O, "bwpure", 436),
            Attr::optional(NS_O, "bwnormal", 436),
            Attr::optional(NS_O, "forcedash", 400),
            Attr::optional(NS_O, "oleicon", 400),
            Attr::optional(NS_O, "ole", 401),
            Attr::optional(NS_O, "preferrelative", 400),
            Attr::optional(NS_O, "cliptowrap", 400),
            Attr::optional(NS_O, "clip", 400),
            Attr::optional(None, "adj", 1),
            Attr::optional(None, "path", 1),
            Attr::optional(NS_O, "master", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_V, "path", C(854), 1, B(1)),
                            Term::el(NS_V, "formulas", C(849), 1, B(1)),
                            Term::el(NS_V, "handles", C(851), 1, B(1)),
                            Term::el(NS_V, "fill", C(848), 1, B(1)),
                            Term::el(NS_V, "stroke", C(856), 1, B(1)),
                            Term::el(NS_V, "shadow", C(855), 1, B(1)),
                            Term::el(NS_V, "textbox", C(857), 1, B(1)),
                            Term::el(NS_V, "textpath", C(858), 1, B(1)),
                            Term::el(NS_V, "imagedata", C(853), 1, B(1)),
                            Term::el(NS_O, "skew", C(883), 1, B(1)),
                            Term::el(NS_O, "extrusion", C(884), 1, B(1)),
                            Term::el(NS_O, "callout", C(885), 1, B(1)),
                            Term::el(NS_O, "lock", C(886), 1, B(1)),
                            Term::el(NS_O, "clippath", C(890), 1, B(1)),
                            Term::el(NS_O, "signatureline", C(869), 1, B(1)),
                            Term::el(NS_W10, "wrap", C(893), 1, B(1)),
                            Term::el(NS_W10, "anchorlock", C(894), 1, B(1)),
                            Term::el(NS_W10, "bordertop", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderbottom", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderleft", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderright", C(892), 1, B(1)),
                            Term::el(NS_X, "ClientData", C(895), 0, B(1)),
                            Term::el(NS_PVML, "textdata", C(897), 0, B(1)),
                        ],
                        0, U,
                    ),
                    Term::el(NS_O, "complex", C(888), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 846: CT_Group
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "style", 1),
            Attr::optional(None, "href", 1),
            Attr::optional(None, "target", 1),
            Attr::optional(None, "class", 1),
            Attr::optional(None, "title", 1),
            Attr::optional(None, "alt", 1),
            Attr::optional(None, "coordsize", 1),
            Attr::optional(None, "coordorigin", 1),
            Attr::optional(None, "wrapcoords", 1),
            Attr::optional(None, "print", 400),
            Attr::optional(NS_O, "spid", 1),
            Attr::optional(NS_O, "oned", 400),
            Attr::optional(NS_O, "regroupid", 8),
            Attr::optional(NS_O, "doubleclicknotify", 400),
            Attr::optional(NS_O, "button", 400),
            Attr::optional(NS_O, "userhidden", 400),
            Attr::optional(NS_O, "bullet", 400),
            Attr::optional(NS_O, "hr", 400),
            Attr::optional(NS_O, "hrstd", 400),
            Attr::optional(NS_O, "hrnoshade", 400),
            Attr::optional(NS_O, "hrpct", 21),
            Attr::optional(NS_O, "hralign", 449),
            Attr::optional(NS_O, "allowincell", 400),
            Attr::optional(NS_O, "allowoverlap", 400),
            Attr::optional(NS_O, "userdrawn", 400),
            Attr::optional(NS_O, "bordertopcolor", 1),
            Attr::optional(NS_O, "borderleftcolor", 1),
            Attr::optional(NS_O, "borderbottomcolor", 1),
            Attr::optional(NS_O, "borderrightcolor", 1),
            Attr::optional(NS_O, "dgmlayout", 441),
            Attr::optional(NS_O, "dgmnodekind", 8),
            Attr::optional(NS_O, "dgmlayoutmru", 441),
            Attr::optional(NS_O, "insetmode", 438),
            Attr::optional(None, "filled", 400),
            Attr::optional(None, "fillcolor", 394),
            Attr::optional(None, "editas", 432),
            Attr::optional(NS_O, "tableproperties", 1),
            Attr::optional(NS_O, "tablelimits", 1),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_V, "path", C(854), 1, B(1)),
                            Term::el(NS_V, "formulas", C(849), 1, B(1)),
                            Term::el(NS_V, "handles", C(851), 1, B(1)),
                            Term::el(NS_V, "fill", C(848), 1, B(1)),
                            Term::el(NS_V, "stroke", C(856), 1, B(1)),
                            Term::el(NS_V, "shadow", C(855), 1, B(1)),
                            Term::el(NS_V, "textbox", C(857), 1, B(1)),
                            Term::el(NS_V, "textpath", C(858), 1, B(1)),
                            Term::el(NS_V, "imagedata", C(853), 1, B(1)),
                            Term::el(NS_O, "skew", C(883), 1, B(1)),
                            Term::el(NS_O, "extrusion", C(884), 1, B(1)),
                            Term::el(NS_O, "callout", C(885), 1, B(1)),
                            Term::el(NS_O, "lock", C(886), 1, B(1)),
                            Term::el(NS_O, "clippath", C(890), 1, B(1)),
                            Term::el(NS_O, "signatureline", C(869), 1, B(1)),
                            Term::el(NS_W10, "wrap", C(893), 1, B(1)),
                            Term::el(NS_W10, "anchorlock", C(894), 1, B(1)),
                            Term::el(NS_W10, "bordertop", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderbottom", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderleft", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderright", C(892), 1, B(1)),
                            Term::el(NS_X, "ClientData", C(895), 0, B(1)),
                            Term::el(NS_PVML, "textdata", C(897), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_V, "group", C(846), 1, B(1)),
                    Term::el(NS_V, "shape", C(844), 1, B(1)),
                    Term::el(NS_V, "shapetype", C(845), 1, B(1)),
                    Term::el(NS_V, "arc", C(859), 1, B(1)),
                    Term::el(NS_V, "curve", C(860), 1, B(1)),
                    Term::el(NS_V, "image", C(861), 1, B(1)),
                    Term::el(NS_V, "line", C(862), 1, B(1)),
                    Term::el(NS_V, "oval", C(863), 1, B(1)),
                    Term::el(NS_V, "polyline", C(864), 1, B(1)),
                    Term::el(NS_V, "rect", C(865), 1, B(1)),
                    Term::el(NS_V, "roundrect", C(866), 1, B(1)),
                    Term::el(NS_O, "diagram", C(877), 1, B(1)),
                ],
                1, U,
            )
        ),
    },
    // 847: CT_Background
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "filled", 400),
            Attr::optional(None, "fillcolor", 394),
            Attr::optional(NS_O, "bwmode", 436),
            Attr::optional(NS_O, "bwpure", 436),
            Attr::optional(NS_O, "bwnormal", 436),
            Attr::optional(NS_O, "targetscreensize", 437),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_V, "fill", C(848), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 848: CT_Fill
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "type", 422),
            Attr::optional(None, "on", 400),
            Attr::optional(None, "color", 394),
            Attr::optional(None, "opacity", 1),
            Attr::optional(None, "color2", 394),
            Attr::optional(None, "src", 1),
            Attr::optional(NS_O, "href", 1),
            Attr::optional(NS_O, "althref", 1),
            Attr::optional(None, "size", 1),
            Attr::optional(None, "origin", 1),
            Attr::optional(None, "position", 1),
            Attr::optional(None, "aspect", 431),
            Attr::optional(None, "colors", 1),
            Attr::optional(None, "angle", 19),
            Attr::optional(None, "alignshape", 400),
            Attr::optional(None, "focus", 1),
            Attr::optional(None, "focussize", 1),
            Attr::optional(None, "focusposition", 1),
            Attr::optional(None, "method", 423),
            Attr::optional(NS_O, "detectmouseclick", 400),
            Attr::optional(NS_O, "title", 1),
            Attr::optional(NS_O, "opacity2", 1),
            Attr::optional(None, "recolor", 400),
            Attr::optional(None, "rotate", 400),
            Attr::optional(NS_R, "id", 386),
            Attr::optional(NS_O, "relid", 386),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_O, "fill", C(891), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 849: CT_Formulas
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_V, "f", C(850), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 850: CT_F
    Complex {
        attributes: &[
            Attr::optional(None, "eqn", 1),
        ],
        content: Content::Empty,
    },
    // 851: CT_Handles
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_V, "h", C(852), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 852: CT_H
    Complex {
        attributes: &[
            Attr::optional(None, "position", 1),
            Attr::optional(None, "polar", 1),
            Attr::optional(None, "map", 1),
            Attr::optional(None, "invx", 400),
            Attr::optional(None, "invy", 400),
            Attr::optional(None, "switch", 401),
            Attr::optional(None, "xrange", 1),
            Attr::optional(None, "yrange", 1),
            Attr::optional(None, "radiusrange", 1),
        ],
        content: Content::Empty,
    },
    // 853: CT_ImageData
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "src", 1),
            Attr::optional(None, "cropleft", 1),
            Attr::optional(None, "croptop", 1),
            Attr::optional(None, "cropright", 1),
            Attr::optional(None, "cropbottom", 1),
            Attr::optional(None, "gain", 1),
            Attr::optional(None, "blacklevel", 1),
            Attr::optional(None, "gamma", 1),
            Attr::optional(None, "grayscale", 400),
            Attr::optional(None, "bilevel", 400),
            Attr::optional(None, "chromakey", 394),
            Attr::optional(None, "embosscolor", 394),
            Attr::optional(None, "recolortarget", 394),
            Attr::optional(NS_O, "href", 1),
            Attr::optional(NS_O, "althref", 1),
            Attr::optional(NS_O, "title", 1),
            Attr::optional(NS_O, "oleid", 21),
            Attr::optional(NS_O, "detectmouseclick", 400),
            Attr::optional(NS_O, "movie", 21),
            Attr::optional(NS_O, "relid", 386),
            Attr::optional(NS_R, "id", 386),
            Attr::optional(NS_R, "pict", 386),
            Attr::optional(NS_R, "href", 386),
        ],
        content: Content::Empty,
    },
    // 854: CT_Path
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "v", 1),
            Attr::optional(None, "limo", 1),
            Attr::optional(None, "textboxrect", 1),
            Attr::optional(None, "fillok", 400),
            Attr::optional(None, "strokeok", 400),
            Attr::optional(None, "shadowok", 400),
            Attr::optional(None, "arrowok", 400),
            Attr::optional(None, "gradientshapeok", 400),
            Attr::optional(None, "textpathok", 400),
            Attr::optional(None, "insetpenok", 400),
            Attr::optional(NS_O, "connecttype", 450),
            Attr::optional(NS_O, "connectlocs", 1),
            Attr::optional(NS_O, "connectangles", 1),
            Attr::optional(NS_O, "extrusionok", 400),
        ],
        content: Content::Empty,
    },
    // 855: CT_Shadow
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "on", 400),
            Attr::optional(None, "type", 424),
            Attr::optional(None, "obscured", 400),
            Attr::optional(None, "color", 394),
            Attr::optional(None, "opacity", 1),
            Attr::optional(None, "offset", 1),
            Attr::optional(None, "color2", 394),
            Attr::optional(None, "offset2", 1),
            Attr::optional(None, "origin", 1),
            Attr::optional(None, "matrix", 1),
        ],
        content: Content::Empty,
    },
    // 856: CT_Stroke
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "on", 400),
            Attr::optional(None, "weight", 1),
            Attr::optional(None, "color", 394),
            Attr::optional(None, "opacity", 1),
            Attr::optional(None, "linestyle", 425),
            Attr::optional(None, "miterlimit", 19),
            Attr::optional(None, "joinstyle", 426),
            Attr::optional(None, "endcap", 427),
            Attr::optional(None, "dashstyle", 1),
            Attr::optional(None, "filltype", 422),
            Attr::optional(None, "src", 1),
            Attr::optional(None, "imageaspect", 431),
            Attr::optional(None, "imagesize", 1),
            Attr::optional(None, "imagealignshape", 400),
            Attr::optional(None, "color2", 394),
            Attr::optional(None, "startarrow", 430),
            Attr::optional(None, "startarrowwidth", 429),
            Attr::optional(None, "startarrowlength", 428),
            Attr::optional(None, "endarrow", 430),
            Attr::optional(None, "endarrowwidth", 429),
            Attr::optional(None, "endarrowlength", 428),
            Attr::optional(NS_O, "href", 1),
            Attr::optional(NS_O, "althref", 1),
            Attr::optional(NS_O, "title", 1),
            Attr::optional(NS_O, "forcedash", 400),
            Attr::optional(NS_R, "id", 386),
            Attr::optional(None, "insetpen", 400),
            Attr::optional(NS_O, "relid", 386),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_O, "left", C(889), 0, B(1)),
                    Term::el(NS_O, "top", C(889), 0, B(1)),
                    Term::el(NS_O, "right", C(889), 0, B(1)),
                    Term::el(NS_O, "bottom", C(889), 0, B(1)),
                    Term::el(NS_O, "column", C(889), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 857: CT_Textbox
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "style", 1),
            Attr::optional(None, "inset", 1),
            Attr::optional(NS_O, "singleclick", 400),
            Attr::optional(NS_O, "insetmode", 438),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_W, "txbxContent", C(261), 0, B(1)),
                    Term::any(Namespaces::Listed(&[""]), Process::Skip, 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 858: CT_TextPath
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "style", 1),
            Attr::optional(None, "on", 400),
            Attr::optional(None, "fitshape", 400),
            Attr::optional(None, "fitpath", 400),
            Attr::optional(None, "trim", 400),
            Attr::optional(None, "xscale", 400),
            Attr::optional(None, "string", 1),
        ],
        content: Content::Empty,
    },
    // 859: CT_Arc
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "style", 1),
            Attr::optional(None, "href", 1),
            Attr::optional(None, "target", 1),
            Attr::optional(None, "class", 1),
            Attr::optional(None, "title", 1),
            Attr::optional(None, "alt", 1),
            Attr::optional(None, "coordsize", 1),
            Attr::optional(None, "coordorigin", 1),
            Attr::optional(None, "wrapcoords", 1),
            Attr::optional(None, "print", 400),
            Attr::optional(NS_O, "spid", 1),
            Attr::optional(NS_O, "oned", 400),
            Attr::optional(NS_O, "regroupid", 8),
            Attr::optional(NS_O, "doubleclicknotify", 400),
            Attr::optional(NS_O, "button", 400),
            Attr::optional(NS_O, "userhidden", 400),
            Attr::optional(NS_O, "bullet", 400),
            Attr::optional(NS_O, "hr", 400),
            Attr::optional(NS_O, "hrstd", 400),
            Attr::optional(NS_O, "hrnoshade", 400),
            Attr::optional(NS_O, "hrpct", 21),
            Attr::optional(NS_O, "hralign", 449),
            Attr::optional(NS_O, "allowincell", 400),
            Attr::optional(NS_O, "allowoverlap", 400),
            Attr::optional(NS_O, "userdrawn", 400),
            Attr::optional(NS_O, "bordertopcolor", 1),
            Attr::optional(NS_O, "borderleftcolor", 1),
            Attr::optional(NS_O, "borderbottomcolor", 1),
            Attr::optional(NS_O, "borderrightcolor", 1),
            Attr::optional(NS_O, "dgmlayout", 441),
            Attr::optional(NS_O, "dgmnodekind", 8),
            Attr::optional(NS_O, "dgmlayoutmru", 441),
            Attr::optional(NS_O, "insetmode", 438),
            Attr::optional(None, "chromakey", 394),
            Attr::optional(None, "filled", 400),
            Attr::optional(None, "fillcolor", 394),
            Attr::optional(None, "opacity", 1),
            Attr::optional(None, "stroked", 400),
            Attr::optional(None, "strokecolor", 394),
            Attr::optional(None, "strokeweight", 1),
            Attr::optional(None, "insetpen", 400),
            Attr::optional(NS_O, "spt", 21),
            Attr::optional(NS_O, "connectortype", 448),
            Attr::optional(NS_O, "bwmode", 436),
            Attr::optional(NS_O, "bwpure", 436),
            Attr::optional(NS_O, "bwnormal", 436),
            Attr::optional(NS_O, "forcedash", 400),
            Attr::optional(NS_O, "oleicon", 400),
            Attr::optional(NS_O, "ole", 401),
            Attr::optional(NS_O, "preferrelative", 400),
            Attr::optional(NS_O, "cliptowrap", 400),
            Attr::optional(NS_O, "clip", 400),
            Attr::optional(None, "startAngle", 19),
            Attr::optional(None, "endAngle", 19),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_V, "path", C(854), 1, B(1)),
                            Term::el(NS_V, "formulas", C(849), 1, B(1)),
                            Term::el(NS_V, "handles", C(851), 1, B(1)),
                            Term::el(NS_V, "fill", C(848), 1, B(1)),
                            Term::el(NS_V, "stroke", C(856), 1, B(1)),
                            Term::el(NS_V, "shadow", C(855), 1, B(1)),
                            Term::el(NS_V, "textbox", C(857), 1, B(1)),
                            Term::el(NS_V, "textpath", C(858), 1, B(1)),
                            Term::el(NS_V, "imagedata", C(853), 1, B(1)),
                            Term::el(NS_O, "skew", C(883), 1, B(1)),
                            Term::el(NS_O, "extrusion", C(884), 1, B(1)),
                            Term::el(NS_O, "callout", C(885), 1, B(1)),
                            Term::el(NS_O, "lock", C(886), 1, B(1)),
                            Term::el(NS_O, "clippath", C(890), 1, B(1)),
                            Term::el(NS_O, "signatureline", C(869), 1, B(1)),
                            Term::el(NS_W10, "wrap", C(893), 1, B(1)),
                            Term::el(NS_W10, "anchorlock", C(894), 1, B(1)),
                            Term::el(NS_W10, "bordertop", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderbottom", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderleft", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderright", C(892), 1, B(1)),
                            Term::el(NS_X, "ClientData", C(895), 0, B(1)),
                            Term::el(NS_PVML, "textdata", C(897), 0, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 860: CT_Curve
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "style", 1),
            Attr::optional(None, "href", 1),
            Attr::optional(None, "target", 1),
            Attr::optional(None, "class", 1),
            Attr::optional(None, "title", 1),
            Attr::optional(None, "alt", 1),
            Attr::optional(None, "coordsize", 1),
            Attr::optional(None, "coordorigin", 1),
            Attr::optional(None, "wrapcoords", 1),
            Attr::optional(None, "print", 400),
            Attr::optional(NS_O, "spid", 1),
            Attr::optional(NS_O, "oned", 400),
            Attr::optional(NS_O, "regroupid", 8),
            Attr::optional(NS_O, "doubleclicknotify", 400),
            Attr::optional(NS_O, "button", 400),
            Attr::optional(NS_O, "userhidden", 400),
            Attr::optional(NS_O, "bullet", 400),
            Attr::optional(NS_O, "hr", 400),
            Attr::optional(NS_O, "hrstd", 400),
            Attr::optional(NS_O, "hrnoshade", 400),
            Attr::optional(NS_O, "hrpct", 21),
            Attr::optional(NS_O, "hralign", 449),
            Attr::optional(NS_O, "allowincell", 400),
            Attr::optional(NS_O, "allowoverlap", 400),
            Attr::optional(NS_O, "userdrawn", 400),
            Attr::optional(NS_O, "bordertopcolor", 1),
            Attr::optional(NS_O, "borderleftcolor", 1),
            Attr::optional(NS_O, "borderbottomcolor", 1),
            Attr::optional(NS_O, "borderrightcolor", 1),
            Attr::optional(NS_O, "dgmlayout", 441),
            Attr::optional(NS_O, "dgmnodekind", 8),
            Attr::optional(NS_O, "dgmlayoutmru", 441),
            Attr::optional(NS_O, "insetmode", 438),
            Attr::optional(None, "chromakey", 394),
            Attr::optional(None, "filled", 400),
            Attr::optional(None, "fillcolor", 394),
            Attr::optional(None, "opacity", 1),
            Attr::optional(None, "stroked", 400),
            Attr::optional(None, "strokecolor", 394),
            Attr::optional(None, "strokeweight", 1),
            Attr::optional(None, "insetpen", 400),
            Attr::optional(NS_O, "spt", 21),
            Attr::optional(NS_O, "connectortype", 448),
            Attr::optional(NS_O, "bwmode", 436),
            Attr::optional(NS_O, "bwpure", 436),
            Attr::optional(NS_O, "bwnormal", 436),
            Attr::optional(NS_O, "forcedash", 400),
            Attr::optional(NS_O, "oleicon", 400),
            Attr::optional(NS_O, "ole", 401),
            Attr::optional(NS_O, "preferrelative", 400),
            Attr::optional(NS_O, "cliptowrap", 400),
            Attr::optional(NS_O, "clip", 400),
            Attr::optional(None, "from", 1),
            Attr::optional(None, "control1", 1),
            Attr::optional(None, "control2", 1),
            Attr::optional(None, "to", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_V, "path", C(854), 1, B(1)),
                            Term::el(NS_V, "formulas", C(849), 1, B(1)),
                            Term::el(NS_V, "handles", C(851), 1, B(1)),
                            Term::el(NS_V, "fill", C(848), 1, B(1)),
                            Term::el(NS_V, "stroke", C(856), 1, B(1)),
                            Term::el(NS_V, "shadow", C(855), 1, B(1)),
                            Term::el(NS_V, "textbox", C(857), 1, B(1)),
                            Term::el(NS_V, "textpath", C(858), 1, B(1)),
                            Term::el(NS_V, "imagedata", C(853), 1, B(1)),
                            Term::el(NS_O, "skew", C(883), 1, B(1)),
                            Term::el(NS_O, "extrusion", C(884), 1, B(1)),
                            Term::el(NS_O, "callout", C(885), 1, B(1)),
                            Term::el(NS_O, "lock", C(886), 1, B(1)),
                            Term::el(NS_O, "clippath", C(890), 1, B(1)),
                            Term::el(NS_O, "signatureline", C(869), 1, B(1)),
                            Term::el(NS_W10, "wrap", C(893), 1, B(1)),
                            Term::el(NS_W10, "anchorlock", C(894), 1, B(1)),
                            Term::el(NS_W10, "bordertop", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderbottom", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderleft", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderright", C(892), 1, B(1)),
                            Term::el(NS_X, "ClientData", C(895), 0, B(1)),
                            Term::el(NS_PVML, "textdata", C(897), 0, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 861: CT_Image
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "style", 1),
            Attr::optional(None, "href", 1),
            Attr::optional(None, "target", 1),
            Attr::optional(None, "class", 1),
            Attr::optional(None, "title", 1),
            Attr::optional(None, "alt", 1),
            Attr::optional(None, "coordsize", 1),
            Attr::optional(None, "coordorigin", 1),
            Attr::optional(None, "wrapcoords", 1),
            Attr::optional(None, "print", 400),
            Attr::optional(NS_O, "spid", 1),
            Attr::optional(NS_O, "oned", 400),
            Attr::optional(NS_O, "regroupid", 8),
            Attr::optional(NS_O, "doubleclicknotify", 400),
            Attr::optional(NS_O, "button", 400),
            Attr::optional(NS_O, "userhidden", 400),
            Attr::optional(NS_O, "bullet", 400),
            Attr::optional(NS_O, "hr", 400),
            Attr::optional(NS_O, "hrstd", 400),
            Attr::optional(NS_O, "hrnoshade", 400),
            Attr::optional(NS_O, "hrpct", 21),
            Attr::optional(NS_O, "hralign", 449),
            Attr::optional(NS_O, "allowincell", 400),
            Attr::optional(NS_O, "allowoverlap", 400),
            Attr::optional(NS_O, "userdrawn", 400),
            Attr::optional(NS_O, "bordertopcolor", 1),
            Attr::optional(NS_O, "borderleftcolor", 1),
            Attr::optional(NS_O, "borderbottomcolor", 1),
            Attr::optional(NS_O, "borderrightcolor", 1),
            Attr::optional(NS_O, "dgmlayout", 441),
            Attr::optional(NS_O, "dgmnodekind", 8),
            Attr::optional(NS_O, "dgmlayoutmru", 441),
            Attr::optional(NS_O, "insetmode", 438),
            Attr::optional(None, "chromakey", 394),
            Attr::optional(None, "filled", 400),
            Attr::optional(None, "fillcolor", 394),
            Attr::optional(None, "opacity", 1),
            Attr::optional(None, "stroked", 400),
            Attr::optional(None, "strokecolor", 394),
            Attr::optional(None, "strokeweight", 1),
            Attr::optional(None, "insetpen", 400),
            Attr::optional(NS_O, "spt", 21),
            Attr::optional(NS_O, "connectortype", 448),
            Attr::optional(NS_O, "bwmode", 436),
            Attr::optional(NS_O, "bwpure", 436),
            Attr::optional(NS_O, "bwnormal", 436),
            Attr::optional(NS_O, "forcedash", 400),
            Attr::optional(NS_O, "oleicon", 400),
            Attr::optional(NS_O, "ole", 401),
            Attr::optional(NS_O, "preferrelative", 400),
            Attr::optional(NS_O, "cliptowrap", 400),
            Attr::optional(NS_O, "clip", 400),
            Attr::optional(None, "src", 1),
            Attr::optional(None, "cropleft", 1),
            Attr::optional(None, "croptop", 1),
            Attr::optional(None, "cropright", 1),
            Attr::optional(None, "cropbottom", 1),
            Attr::optional(None, "gain", 1),
            Attr::optional(None, "blacklevel", 1),
            Attr::optional(None, "gamma", 1),
            Attr::optional(None, "grayscale", 400),
            Attr::optional(None, "bilevel", 400),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_V, "path", C(854), 1, B(1)),
                            Term::el(NS_V, "formulas", C(849), 1, B(1)),
                            Term::el(NS_V, "handles", C(851), 1, B(1)),
                            Term::el(NS_V, "fill", C(848), 1, B(1)),
                            Term::el(NS_V, "stroke", C(856), 1, B(1)),
                            Term::el(NS_V, "shadow", C(855), 1, B(1)),
                            Term::el(NS_V, "textbox", C(857), 1, B(1)),
                            Term::el(NS_V, "textpath", C(858), 1, B(1)),
                            Term::el(NS_V, "imagedata", C(853), 1, B(1)),
                            Term::el(NS_O, "skew", C(883), 1, B(1)),
                            Term::el(NS_O, "extrusion", C(884), 1, B(1)),
                            Term::el(NS_O, "callout", C(885), 1, B(1)),
                            Term::el(NS_O, "lock", C(886), 1, B(1)),
                            Term::el(NS_O, "clippath", C(890), 1, B(1)),
                            Term::el(NS_O, "signatureline", C(869), 1, B(1)),
                            Term::el(NS_W10, "wrap", C(893), 1, B(1)),
                            Term::el(NS_W10, "anchorlock", C(894), 1, B(1)),
                            Term::el(NS_W10, "bordertop", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderbottom", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderleft", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderright", C(892), 1, B(1)),
                            Term::el(NS_X, "ClientData", C(895), 0, B(1)),
                            Term::el(NS_PVML, "textdata", C(897), 0, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 862: CT_Line
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "style", 1),
            Attr::optional(None, "href", 1),
            Attr::optional(None, "target", 1),
            Attr::optional(None, "class", 1),
            Attr::optional(None, "title", 1),
            Attr::optional(None, "alt", 1),
            Attr::optional(None, "coordsize", 1),
            Attr::optional(None, "coordorigin", 1),
            Attr::optional(None, "wrapcoords", 1),
            Attr::optional(None, "print", 400),
            Attr::optional(NS_O, "spid", 1),
            Attr::optional(NS_O, "oned", 400),
            Attr::optional(NS_O, "regroupid", 8),
            Attr::optional(NS_O, "doubleclicknotify", 400),
            Attr::optional(NS_O, "button", 400),
            Attr::optional(NS_O, "userhidden", 400),
            Attr::optional(NS_O, "bullet", 400),
            Attr::optional(NS_O, "hr", 400),
            Attr::optional(NS_O, "hrstd", 400),
            Attr::optional(NS_O, "hrnoshade", 400),
            Attr::optional(NS_O, "hrpct", 21),
            Attr::optional(NS_O, "hralign", 449),
            Attr::optional(NS_O, "allowincell", 400),
            Attr::optional(NS_O, "allowoverlap", 400),
            Attr::optional(NS_O, "userdrawn", 400),
            Attr::optional(NS_O, "bordertopcolor", 1),
            Attr::optional(NS_O, "borderleftcolor", 1),
            Attr::optional(NS_O, "borderbottomcolor", 1),
            Attr::optional(NS_O, "borderrightcolor", 1),
            Attr::optional(NS_O, "dgmlayout", 441),
            Attr::optional(NS_O, "dgmnodekind", 8),
            Attr::optional(NS_O, "dgmlayoutmru", 441),
            Attr::optional(NS_O, "insetmode", 438),
            Attr::optional(None, "chromakey", 394),
            Attr::optional(None, "filled", 400),
            Attr::optional(None, "fillcolor", 394),
            Attr::optional(None, "opacity", 1),
            Attr::optional(None, "stroked", 400),
            Attr::optional(None, "strokecolor", 394),
            Attr::optional(None, "strokeweight", 1),
            Attr::optional(None, "insetpen", 400),
            Attr::optional(NS_O, "spt", 21),
            Attr::optional(NS_O, "connectortype", 448),
            Attr::optional(NS_O, "bwmode", 436),
            Attr::optional(NS_O, "bwpure", 436),
            Attr::optional(NS_O, "bwnormal", 436),
            Attr::optional(NS_O, "forcedash", 400),
            Attr::optional(NS_O, "oleicon", 400),
            Attr::optional(NS_O, "ole", 401),
            Attr::optional(NS_O, "preferrelative", 400),
            Attr::optional(NS_O, "cliptowrap", 400),
            Attr::optional(NS_O, "clip", 400),
            Attr::optional(None, "from", 1),
            Attr::optional(None, "to", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_V, "path", C(854), 1, B(1)),
                            Term::el(NS_V, "formulas", C(849), 1, B(1)),
                            Term::el(NS_V, "handles", C(851), 1, B(1)),
                            Term::el(NS_V, "fill", C(848), 1, B(1)),
                            Term::el(NS_V, "stroke", C(856), 1, B(1)),
                            Term::el(NS_V, "shadow", C(855), 1, B(1)),
                            Term::el(NS_V, "textbox", C(857), 1, B(1)),
                            Term::el(NS_V, "textpath", C(858), 1, B(1)),
                            Term::el(NS_V, "imagedata", C(853), 1, B(1)),
                            Term::el(NS_O, "skew", C(883), 1, B(1)),
                            Term::el(NS_O, "extrusion", C(884), 1, B(1)),
                            Term::el(NS_O, "callout", C(885), 1, B(1)),
                            Term::el(NS_O, "lock", C(886), 1, B(1)),
                            Term::el(NS_O, "clippath", C(890), 1, B(1)),
                            Term::el(NS_O, "signatureline", C(869), 1, B(1)),
                            Term::el(NS_W10, "wrap", C(893), 1, B(1)),
                            Term::el(NS_W10, "anchorlock", C(894), 1, B(1)),
                            Term::el(NS_W10, "bordertop", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderbottom", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderleft", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderright", C(892), 1, B(1)),
                            Term::el(NS_X, "ClientData", C(895), 0, B(1)),
                            Term::el(NS_PVML, "textdata", C(897), 0, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, B(1),
            )
        ),
    },
    // 863: CT_Oval
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "style", 1),
            Attr::optional(None, "href", 1),
            Attr::optional(None, "target", 1),
            Attr::optional(None, "class", 1),
            Attr::optional(None, "title", 1),
            Attr::optional(None, "alt", 1),
            Attr::optional(None, "coordsize", 1),
            Attr::optional(None, "coordorigin", 1),
            Attr::optional(None, "wrapcoords", 1),
            Attr::optional(None, "print", 400),
            Attr::optional(NS_O, "spid", 1),
            Attr::optional(NS_O, "oned", 400),
            Attr::optional(NS_O, "regroupid", 8),
            Attr::optional(NS_O, "doubleclicknotify", 400),
            Attr::optional(NS_O, "button", 400),
            Attr::optional(NS_O, "userhidden", 400),
            Attr::optional(NS_O, "bullet", 400),
            Attr::optional(NS_O, "hr", 400),
            Attr::optional(NS_O, "hrstd", 400),
            Attr::optional(NS_O, "hrnoshade", 400),
            Attr::optional(NS_O, "hrpct", 21),
            Attr::optional(NS_O, "hralign", 449),
            Attr::optional(NS_O, "allowincell", 400),
            Attr::optional(NS_O, "allowoverlap", 400),
            Attr::optional(NS_O, "userdrawn", 400),
            Attr::optional(NS_O, "bordertopcolor", 1),
            Attr::optional(NS_O, "borderleftcolor", 1),
            Attr::optional(NS_O, "borderbottomcolor", 1),
            Attr::optional(NS_O, "borderrightcolor", 1),
            Attr::optional(NS_O, "dgmlayout", 441),
            Attr::optional(NS_O, "dgmnodekind", 8),
            Attr::optional(NS_O, "dgmlayoutmru", 441),
            Attr::optional(NS_O, "insetmode", 438),
            Attr::optional(None, "chromakey", 394),
            Attr::optional(None, "filled", 400),
            Attr::optional(None, "fillcolor", 394),
            Attr::optional(None, "opacity", 1),
            Attr::optional(None, "stroked", 400),
            Attr::optional(None, "strokecolor", 394),
            Attr::optional(None, "strokeweight", 1),
            Attr::optional(None, "insetpen", 400),
            Attr::optional(NS_O, "spt", 21),
            Attr::optional(NS_O, "connectortype", 448),
            Attr::optional(NS_O, "bwmode", 436),
            Attr::optional(NS_O, "bwpure", 436),
            Attr::optional(NS_O, "bwnormal", 436),
            Attr::optional(NS_O, "forcedash", 400),
            Attr::optional(NS_O, "oleicon", 400),
            Attr::optional(NS_O, "ole", 401),
            Attr::optional(NS_O, "preferrelative", 400),
            Attr::optional(NS_O, "cliptowrap", 400),
            Attr::optional(NS_O, "clip", 400),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_V, "path", C(854), 1, B(1)),
                            Term::el(NS_V, "formulas", C(849), 1, B(1)),
                            Term::el(NS_V, "handles", C(851), 1, B(1)),
                            Term::el(NS_V, "fill", C(848), 1, B(1)),
                            Term::el(NS_V, "stroke", C(856), 1, B(1)),
                            Term::el(NS_V, "shadow", C(855), 1, B(1)),
                            Term::el(NS_V, "textbox", C(857), 1, B(1)),
                            Term::el(NS_V, "textpath", C(858), 1, B(1)),
                            Term::el(NS_V, "imagedata", C(853), 1, B(1)),
                            Term::el(NS_O, "skew", C(883), 1, B(1)),
                            Term::el(NS_O, "extrusion", C(884), 1, B(1)),
                            Term::el(NS_O, "callout", C(885), 1, B(1)),
                            Term::el(NS_O, "lock", C(886), 1, B(1)),
                            Term::el(NS_O, "clippath", C(890), 1, B(1)),
                            Term::el(NS_O, "signatureline", C(869), 1, B(1)),
                            Term::el(NS_W10, "wrap", C(893), 1, B(1)),
                            Term::el(NS_W10, "anchorlock", C(894), 1, B(1)),
                            Term::el(NS_W10, "bordertop", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderbottom", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderleft", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderright", C(892), 1, B(1)),
                            Term::el(NS_X, "ClientData", C(895), 0, B(1)),
                            Term::el(NS_PVML, "textdata", C(897), 0, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, U,
            )
        ),
    },
    // 864: CT_PolyLine
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "style", 1),
            Attr::optional(None, "href", 1),
            Attr::optional(None, "target", 1),
            Attr::optional(None, "class", 1),
            Attr::optional(None, "title", 1),
            Attr::optional(None, "alt", 1),
            Attr::optional(None, "coordsize", 1),
            Attr::optional(None, "coordorigin", 1),
            Attr::optional(None, "wrapcoords", 1),
            Attr::optional(None, "print", 400),
            Attr::optional(NS_O, "spid", 1),
            Attr::optional(NS_O, "oned", 400),
            Attr::optional(NS_O, "regroupid", 8),
            Attr::optional(NS_O, "doubleclicknotify", 400),
            Attr::optional(NS_O, "button", 400),
            Attr::optional(NS_O, "userhidden", 400),
            Attr::optional(NS_O, "bullet", 400),
            Attr::optional(NS_O, "hr", 400),
            Attr::optional(NS_O, "hrstd", 400),
            Attr::optional(NS_O, "hrnoshade", 400),
            Attr::optional(NS_O, "hrpct", 21),
            Attr::optional(NS_O, "hralign", 449),
            Attr::optional(NS_O, "allowincell", 400),
            Attr::optional(NS_O, "allowoverlap", 400),
            Attr::optional(NS_O, "userdrawn", 400),
            Attr::optional(NS_O, "bordertopcolor", 1),
            Attr::optional(NS_O, "borderleftcolor", 1),
            Attr::optional(NS_O, "borderbottomcolor", 1),
            Attr::optional(NS_O, "borderrightcolor", 1),
            Attr::optional(NS_O, "dgmlayout", 441),
            Attr::optional(NS_O, "dgmnodekind", 8),
            Attr::optional(NS_O, "dgmlayoutmru", 441),
            Attr::optional(NS_O, "insetmode", 438),
            Attr::optional(None, "chromakey", 394),
            Attr::optional(None, "filled", 400),
            Attr::optional(None, "fillcolor", 394),
            Attr::optional(None, "opacity", 1),
            Attr::optional(None, "stroked", 400),
            Attr::optional(None, "strokecolor", 394),
            Attr::optional(None, "strokeweight", 1),
            Attr::optional(None, "insetpen", 400),
            Attr::optional(NS_O, "spt", 21),
            Attr::optional(NS_O, "connectortype", 448),
            Attr::optional(NS_O, "bwmode", 436),
            Attr::optional(NS_O, "bwpure", 436),
            Attr::optional(NS_O, "bwnormal", 436),
            Attr::optional(NS_O, "forcedash", 400),
            Attr::optional(NS_O, "oleicon", 400),
            Attr::optional(NS_O, "ole", 401),
            Attr::optional(NS_O, "preferrelative", 400),
            Attr::optional(NS_O, "cliptowrap", 400),
            Attr::optional(NS_O, "clip", 400),
            Attr::optional(None, "points", 1),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_V, "path", C(854), 1, B(1)),
                            Term::el(NS_V, "formulas", C(849), 1, B(1)),
                            Term::el(NS_V, "handles", C(851), 1, B(1)),
                            Term::el(NS_V, "fill", C(848), 1, B(1)),
                            Term::el(NS_V, "stroke", C(856), 1, B(1)),
                            Term::el(NS_V, "shadow", C(855), 1, B(1)),
                            Term::el(NS_V, "textbox", C(857), 1, B(1)),
                            Term::el(NS_V, "textpath", C(858), 1, B(1)),
                            Term::el(NS_V, "imagedata", C(853), 1, B(1)),
                            Term::el(NS_O, "skew", C(883), 1, B(1)),
                            Term::el(NS_O, "extrusion", C(884), 1, B(1)),
                            Term::el(NS_O, "callout", C(885), 1, B(1)),
                            Term::el(NS_O, "lock", C(886), 1, B(1)),
                            Term::el(NS_O, "clippath", C(890), 1, B(1)),
                            Term::el(NS_O, "signatureline", C(869), 1, B(1)),
                            Term::el(NS_W10, "wrap", C(893), 1, B(1)),
                            Term::el(NS_W10, "anchorlock", C(894), 1, B(1)),
                            Term::el(NS_W10, "bordertop", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderbottom", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderleft", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderright", C(892), 1, B(1)),
                            Term::el(NS_X, "ClientData", C(895), 0, B(1)),
                            Term::el(NS_PVML, "textdata", C(897), 0, B(1)),
                        ],
                        1, B(1),
                    ),
                    Term::el(NS_O, "ink", C(868), 1, B(1)),
                ],
                0, U,
            )
        ),
    },
    // 865: CT_Rect
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "style", 1),
            Attr::optional(None, "href", 1),
            Attr::optional(None, "target", 1),
            Attr::optional(None, "class", 1),
            Attr::optional(None, "title", 1),
            Attr::optional(None, "alt", 1),
            Attr::optional(None, "coordsize", 1),
            Attr::optional(None, "coordorigin", 1),
            Attr::optional(None, "wrapcoords", 1),
            Attr::optional(None, "print", 400),
            Attr::optional(NS_O, "spid", 1),
            Attr::optional(NS_O, "oned", 400),
            Attr::optional(NS_O, "regroupid", 8),
            Attr::optional(NS_O, "doubleclicknotify", 400),
            Attr::optional(NS_O, "button", 400),
            Attr::optional(NS_O, "userhidden", 400),
            Attr::optional(NS_O, "bullet", 400),
            Attr::optional(NS_O, "hr", 400),
            Attr::optional(NS_O, "hrstd", 400),
            Attr::optional(NS_O, "hrnoshade", 400),
            Attr::optional(NS_O, "hrpct", 21),
            Attr::optional(NS_O, "hralign", 449),
            Attr::optional(NS_O, "allowincell", 400),
            Attr::optional(NS_O, "allowoverlap", 400),
            Attr::optional(NS_O, "userdrawn", 400),
            Attr::optional(NS_O, "bordertopcolor", 1),
            Attr::optional(NS_O, "borderleftcolor", 1),
            Attr::optional(NS_O, "borderbottomcolor", 1),
            Attr::optional(NS_O, "borderrightcolor", 1),
            Attr::optional(NS_O, "dgmlayout", 441),
            Attr::optional(NS_O, "dgmnodekind", 8),
            Attr::optional(NS_O, "dgmlayoutmru", 441),
            Attr::optional(NS_O, "insetmode", 438),
            Attr::optional(None, "chromakey", 394),
            Attr::optional(None, "filled", 400),
            Attr::optional(None, "fillcolor", 394),
            Attr::optional(None, "opacity", 1),
            Attr::optional(None, "stroked", 400),
            Attr::optional(None, "strokecolor", 394),
            Attr::optional(None, "strokeweight", 1),
            Attr::optional(None, "insetpen", 400),
            Attr::optional(NS_O, "spt", 21),
            Attr::optional(NS_O, "connectortype", 448),
            Attr::optional(NS_O, "bwmode", 436),
            Attr::optional(NS_O, "bwpure", 436),
            Attr::optional(NS_O, "bwnormal", 436),
            Attr::optional(NS_O, "forcedash", 400),
            Attr::optional(NS_O, "oleicon", 400),
            Attr::optional(NS_O, "ole", 401),
            Attr::optional(NS_O, "preferrelative", 400),
            Attr::optional(NS_O, "cliptowrap", 400),
            Attr::optional(NS_O, "clip", 400),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_V, "path", C(854), 1, B(1)),
                            Term::el(NS_V, "formulas", C(849), 1, B(1)),
                            Term::el(NS_V, "handles", C(851), 1, B(1)),
                            Term::el(NS_V, "fill", C(848), 1, B(1)),
                            Term::el(NS_V, "stroke", C(856), 1, B(1)),
                            Term::el(NS_V, "shadow", C(855), 1, B(1)),
                            Term::el(NS_V, "textbox", C(857), 1, B(1)),
                            Term::el(NS_V, "textpath", C(858), 1, B(1)),
                            Term::el(NS_V, "imagedata", C(853), 1, B(1)),
                            Term::el(NS_O, "skew", C(883), 1, B(1)),
                            Term::el(NS_O, "extrusion", C(884), 1, B(1)),
                            Term::el(NS_O, "callout", C(885), 1, B(1)),
                            Term::el(NS_O, "lock", C(886), 1, B(1)),
                            Term::el(NS_O, "clippath", C(890), 1, B(1)),
                            Term::el(NS_O, "signatureline", C(869), 1, B(1)),
                            Term::el(NS_W10, "wrap", C(893), 1, B(1)),
                            Term::el(NS_W10, "anchorlock", C(894), 1, B(1)),
                            Term::el(NS_W10, "bordertop", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderbottom", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderleft", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderright", C(892), 1, B(1)),
                            Term::el(NS_X, "ClientData", C(895), 0, B(1)),
                            Term::el(NS_PVML, "textdata", C(897), 0, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, U,
            )
        ),
    },
    // 866: CT_RoundRect
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
            Attr::optional(None, "style", 1),
            Attr::optional(None, "href", 1),
            Attr::optional(None, "target", 1),
            Attr::optional(None, "class", 1),
            Attr::optional(None, "title", 1),
            Attr::optional(None, "alt", 1),
            Attr::optional(None, "coordsize", 1),
            Attr::optional(None, "coordorigin", 1),
            Attr::optional(None, "wrapcoords", 1),
            Attr::optional(None, "print", 400),
            Attr::optional(NS_O, "spid", 1),
            Attr::optional(NS_O, "oned", 400),
            Attr::optional(NS_O, "regroupid", 8),
            Attr::optional(NS_O, "doubleclicknotify", 400),
            Attr::optional(NS_O, "button", 400),
            Attr::optional(NS_O, "userhidden", 400),
            Attr::optional(NS_O, "bullet", 400),
            Attr::optional(NS_O, "hr", 400),
            Attr::optional(NS_O, "hrstd", 400),
            Attr::optional(NS_O, "hrnoshade", 400),
            Attr::optional(NS_O, "hrpct", 21),
            Attr::optional(NS_O, "hralign", 449),
            Attr::optional(NS_O, "allowincell", 400),
            Attr::optional(NS_O, "allowoverlap", 400),
            Attr::optional(NS_O, "userdrawn", 400),
            Attr::optional(NS_O, "bordertopcolor", 1),
            Attr::optional(NS_O, "borderleftcolor", 1),
            Attr::optional(NS_O, "borderbottomcolor", 1),
            Attr::optional(NS_O, "borderrightcolor", 1),
            Attr::optional(NS_O, "dgmlayout", 441),
            Attr::optional(NS_O, "dgmnodekind", 8),
            Attr::optional(NS_O, "dgmlayoutmru", 441),
            Attr::optional(NS_O, "insetmode", 438),
            Attr::optional(None, "chromakey", 394),
            Attr::optional(None, "filled", 400),
            Attr::optional(None, "fillcolor", 394),
            Attr::optional(None, "opacity", 1),
            Attr::optional(None, "stroked", 400),
            Attr::optional(None, "strokecolor", 394),
            Attr::optional(None, "strokeweight", 1),
            Attr::optional(None, "insetpen", 400),
            Attr::optional(NS_O, "spt", 21),
            Attr::optional(NS_O, "connectortype", 448),
            Attr::optional(NS_O, "bwmode", 436),
            Attr::optional(NS_O, "bwpure", 436),
            Attr::optional(NS_O, "bwnormal", 436),
            Attr::optional(NS_O, "forcedash", 400),
            Attr::optional(NS_O, "oleicon", 400),
            Attr::optional(NS_O, "ole", 401),
            Attr::optional(NS_O, "preferrelative", 400),
            Attr::optional(NS_O, "cliptowrap", 400),
            Attr::optional(NS_O, "clip", 400),
            Attr::optional(None, "arcsize", 1),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::choice(
                        &[
                            Term::el(NS_V, "path", C(854), 1, B(1)),
                            Term::el(NS_V, "formulas", C(849), 1, B(1)),
                            Term::el(NS_V, "handles", C(851), 1, B(1)),
                            Term::el(NS_V, "fill", C(848), 1, B(1)),
                            Term::el(NS_V, "stroke", C(856), 1, B(1)),
                            Term::el(NS_V, "shadow", C(855), 1, B(1)),
                            Term::el(NS_V, "textbox", C(857), 1, B(1)),
                            Term::el(NS_V, "textpath", C(858), 1, B(1)),
                            Term::el(NS_V, "imagedata", C(853), 1, B(1)),
                            Term::el(NS_O, "skew", C(883), 1, B(1)),
                            Term::el(NS_O, "extrusion", C(884), 1, B(1)),
                            Term::el(NS_O, "callout", C(885), 1, B(1)),
                            Term::el(NS_O, "lock", C(886), 1, B(1)),
                            Term::el(NS_O, "clippath", C(890), 1, B(1)),
                            Term::el(NS_O, "signatureline", C(869), 1, B(1)),
                            Term::el(NS_W10, "wrap", C(893), 1, B(1)),
                            Term::el(NS_W10, "anchorlock", C(894), 1, B(1)),
                            Term::el(NS_W10, "bordertop", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderbottom", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderleft", C(892), 1, B(1)),
                            Term::el(NS_W10, "borderright", C(892), 1, B(1)),
                            Term::el(NS_X, "ClientData", C(895), 0, B(1)),
                            Term::el(NS_PVML, "textdata", C(897), 0, B(1)),
                        ],
                        0, U,
                    ),
                ],
                1, U,
            )
        ),
    },
    // 867: CT_ShapeDefaults
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
            Attr::optional(None, "spidmax", 8),
            Attr::optional(None, "style", 1),
            Attr::optional(None, "fill", 400),
            Attr::optional(None, "fillcolor", 394),
            Attr::optional(None, "stroke", 400),
            Attr::optional(None, "strokecolor", 394),
            Attr::optional(NS_O, "allowincell", 400),
        ],
        content: Content::Elements(
            Term::all(
                &[
                    Term::el(NS_V, "fill", C(848), 0, B(1)),
                    Term::el(NS_V, "stroke", C(856), 0, B(1)),
                    Term::el(NS_V, "textbox", C(857), 0, B(1)),
                    Term::el(NS_V, "shadow", C(855), 0, B(1)),
                    Term::el(NS_O, "skew", C(883), 0, B(1)),
                    Term::el(NS_O, "extrusion", C(884), 0, B(1)),
                    Term::el(NS_O, "callout", C(885), 0, B(1)),
                    Term::el(NS_O, "lock", C(886), 0, B(1)),
                    Term::el(NS_O, "colormru", C(881), 0, B(1)),
                    Term::el(NS_O, "colormenu", C(882), 0, B(1)),
                ],
                0, B(1),
            )
        ),
    },
    // 868: CT_Ink
    Complex {
        attributes: &[
            Attr::optional(None, "i", 1),
            Attr::optional(None, "annotation", 400),
            Attr::optional(None, "contentType", 440),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                ],
                1, B(1),
            )
        ),
    },
    // 869: CT_SignatureLine
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
            Attr::optional(None, "issignatureline", 400),
            Attr::optional(None, "id", 395),
            Attr::optional(None, "provid", 395),
            Attr::optional(None, "signinginstructionsset", 400),
            Attr::optional(None, "allowcomments", 400),
            Attr::optional(None, "showsigndate", 400),
            Attr::optional(NS_O, "suggestedsigner", 1),
            Attr::optional(NS_O, "suggestedsigner2", 1),
            Attr::optional(NS_O, "suggestedsigneremail", 1),
            Attr::optional(None, "signinginstructions", 1),
            Attr::optional(None, "addlxml", 1),
            Attr::optional(None, "sigprovurl", 1),
        ],
        content: Content::Empty,
    },
    // 870: CT_ShapeLayout
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
        ],
        content: Content::Elements(
            Term::all(
                &[
                    Term::el(NS_O, "idmap", C(871), 0, B(1)),
                    Term::el(NS_O, "regrouptable", C(872), 0, B(1)),
                    Term::el(NS_O, "rules", C(874), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 871: CT_IdMap
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
            Attr::optional(None, "data", 1),
        ],
        content: Content::Empty,
    },
    // 872: CT_RegroupTable
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_O, "entry", C(873), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 873: CT_Entry
    Complex {
        attributes: &[
            Attr::optional(None, "new", 12),
            Attr::optional(None, "old", 12),
        ],
        content: Content::Empty,
    },
    // 874: CT_Rules
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_O, "r", C(875), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 875: CT_R
    Complex {
        attributes: &[
            Attr::required(None, "id", 1),
            Attr::optional(None, "type", 434),
            Attr::optional(None, "how", 435),
            Attr::optional(None, "idref", 1),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_O, "proxy", C(876), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 876: CT_Proxy
    Complex {
        attributes: &[
            Attr::optional(None, "start", 401),
            Attr::optional(None, "end", 401),
            Attr::optional(None, "idref", 1),
            Attr::optional(None, "connectloc", 12),
        ],
        content: Content::Empty,
    },
    // 877: CT_Diagram
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
            Attr::optional(None, "dgmstyle", 8),
            Attr::optional(None, "autoformat", 400),
            Attr::optional(None, "reverse", 400),
            Attr::optional(None, "autolayout", 400),
            Attr::optional(None, "dgmscalex", 8),
            Attr::optional(None, "dgmscaley", 8),
            Attr::optional(None, "dgmfontsize", 8),
            Attr::optional(None, "constrainbounds", 1),
            Attr::optional(None, "dgmbasetextscale", 8),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_O, "relationtable", C(879), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 878: CT_EquationXml
    Complex {
        attributes: &[
            Attr::optional(None, "contentType", 433),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::any(Namespaces::Any, Process::Strict, 1, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 879: CT_RelationTable
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_O, "rel", C(880), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 880: CT_Relation
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
            Attr::optional(None, "idsrc", 1),
            Attr::optional(None, "iddest", 1),
            Attr::optional(None, "idcntr", 1),
        ],
        content: Content::Empty,
    },
    // 881: CT_ColorMru
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
            Attr::optional(None, "colors", 1),
        ],
        content: Content::Empty,
    },
    // 882: CT_ColorMenu
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
            Attr::optional(None, "strokecolor", 394),
            Attr::optional(None, "fillcolor", 394),
            Attr::optional(None, "shadowcolor", 394),
            Attr::optional(None, "extrusioncolor", 394),
        ],
        content: Content::Empty,
    },
    // 883: CT_Skew
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
            Attr::optional(None, "id", 1),
            Attr::optional(None, "on", 400),
            Attr::optional(None, "offset", 1),
            Attr::optional(None, "origin", 1),
            Attr::optional(None, "matrix", 1),
        ],
        content: Content::Empty,
    },
    // 884: CT_Extrusion
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
            Attr::optional(None, "on", 400),
            Attr::optional(None, "type", 442),
            Attr::optional(None, "render", 443),
            Attr::optional(None, "viewpointorigin", 1),
            Attr::optional(None, "viewpoint", 1),
            Attr::optional(None, "plane", 444),
            Attr::optional(None, "skewangle", 21),
            Attr::optional(None, "skewamt", 1),
            Attr::optional(None, "foredepth", 1),
            Attr::optional(None, "backdepth", 1),
            Attr::optional(None, "orientation", 1),
            Attr::optional(None, "orientationangle", 21),
            Attr::optional(None, "lockrotationcenter", 400),
            Attr::optional(None, "autorotationcenter", 400),
            Attr::optional(None, "rotationcenter", 1),
            Attr::optional(None, "rotationangle", 1),
            Attr::optional(None, "colormode", 439),
            Attr::optional(None, "color", 394),
            Attr::optional(None, "shininess", 21),
            Attr::optional(None, "specularity", 1),
            Attr::optional(None, "diffusity", 1),
            Attr::optional(None, "metal", 400),
            Attr::optional(None, "edge", 1),
            Attr::optional(None, "facet", 1),
            Attr::optional(None, "lightface", 400),
            Attr::optional(None, "brightness", 1),
            Attr::optional(None, "lightposition", 1),
            Attr::optional(None, "lightlevel", 1),
            Attr::optional(None, "lightharsh", 400),
            Attr::optional(None, "lightposition2", 1),
            Attr::optional(None, "lightlevel2", 1),
            Attr::optional(None, "lightharsh2", 400),
        ],
        content: Content::Empty,
    },
    // 885: CT_Callout
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
            Attr::optional(None, "on", 400),
            Attr::optional(None, "type", 1),
            Attr::optional(None, "gap", 1),
            Attr::optional(None, "angle", 445),
            Attr::optional(None, "dropauto", 400),
            Attr::optional(None, "drop", 446),
            Attr::optional(None, "distance", 1),
            Attr::optional(None, "lengthspecified", 400),
            Attr::optional(None, "length", 1),
            Attr::optional(None, "accentbar", 400),
            Attr::optional(None, "textborder", 400),
            Attr::optional(None, "minusx", 400),
            Attr::optional(None, "minusy", 400),
        ],
        content: Content::Empty,
    },
    // 886: CT_Lock
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
            Attr::optional(None, "position", 400),
            Attr::optional(None, "selection", 400),
            Attr::optional(None, "grouping", 400),
            Attr::optional(None, "ungrouping", 400),
            Attr::optional(None, "rotation", 400),
            Attr::optional(None, "cropping", 400),
            Attr::optional(None, "verticies", 400),
            Attr::optional(None, "adjusthandles", 400),
            Attr::optional(None, "text", 400),
            Attr::optional(None, "aspectratio", 400),
            Attr::optional(None, "shapetype", 400),
        ],
        content: Content::Empty,
    },
    // 887: CT_OLEObject
    Complex {
        attributes: &[
            Attr::optional(None, "Type", 452),
            Attr::optional(None, "ProgID", 1),
            Attr::optional(None, "ShapeID", 1),
            Attr::optional(None, "DrawAspect", 453),
            Attr::optional(None, "ObjectID", 1),
            Attr::optional(NS_R, "id", 386),
            Attr::optional(None, "UpdateMode", 454),
        ],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_O, "LinkType", S(451), 0, B(1)),
                    Term::el(NS_O, "LockedField", S(401), 0, B(1)),
                    Term::el(NS_O, "FieldCodes", S(1), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 888: CT_Complex
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
        ],
        content: Content::Empty,
    },
    // 889: CT_StrokeChild
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
            Attr::optional(None, "on", 400),
            Attr::optional(None, "weight", 1),
            Attr::optional(None, "color", 394),
            Attr::optional(None, "color2", 394),
            Attr::optional(None, "opacity", 1),
            Attr::optional(None, "linestyle", 425),
            Attr::optional(None, "miterlimit", 19),
            Attr::optional(None, "joinstyle", 426),
            Attr::optional(None, "endcap", 427),
            Attr::optional(None, "dashstyle", 1),
            Attr::optional(None, "insetpen", 400),
            Attr::optional(None, "filltype", 422),
            Attr::optional(None, "src", 1),
            Attr::optional(None, "imageaspect", 431),
            Attr::optional(None, "imagesize", 1),
            Attr::optional(None, "imagealignshape", 400),
            Attr::optional(None, "startarrow", 430),
            Attr::optional(None, "startarrowwidth", 429),
            Attr::optional(None, "startarrowlength", 428),
            Attr::optional(None, "endarrow", 430),
            Attr::optional(None, "endarrowwidth", 429),
            Attr::optional(None, "endarrowlength", 428),
            Attr::optional(NS_O, "href", 1),
            Attr::optional(NS_O, "althref", 1),
            Attr::optional(NS_O, "title", 1),
            Attr::optional(NS_O, "forcedash", 400),
        ],
        content: Content::Empty,
    },
    // 890: CT_ClipPath
    Complex {
        attributes: &[
            Attr::required(NS_O, "v", 1),
        ],
        content: Content::Empty,
    },
    // 891: CT_Fill
    Complex {
        attributes: &[
            Attr::optional(NS_V, "ext", 421),
            Attr::optional(None, "type", 455),
        ],
        content: Content::Empty,
    },
    // 892: CT_Border
    Complex {
        attributes: &[
            Attr::optional(None, "type", 456),
            Attr::optional(None, "width", 10),
            Attr::optional(None, "shadow", 457),
        ],
        content: Content::Empty,
    },
    // 893: CT_Wrap
    Complex {
        attributes: &[
            Attr::optional(None, "type", 458),
            Attr::optional(None, "side", 459),
            Attr::optional(None, "anchorx", 460),
            Attr::optional(None, "anchory", 461),
        ],
        content: Content::Empty,
    },
    // 894: CT_AnchorLock
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 895: CT_ClientData
    Complex {
        attributes: &[
            Attr::required(None, "ObjectType", 463),
        ],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_X, "MoveWithCells", S(401), 1, B(1)),
                    Term::el(NS_X, "SizeWithCells", S(401), 1, B(1)),
                    Term::el(NS_X, "Anchor", S(1), 1, B(1)),
                    Term::el(NS_X, "Locked", S(401), 1, B(1)),
                    Term::el(NS_X, "DefaultSize", S(401), 1, B(1)),
                    Term::el(NS_X, "PrintObject", S(401), 1, B(1)),
                    Term::el(NS_X, "Disabled", S(401), 1, B(1)),
                    Term::el(NS_X, "AutoFill", S(401), 1, B(1)),
                    Term::el(NS_X, "AutoLine", S(401), 1, B(1)),
                    Term::el(NS_X, "AutoPict", S(401), 1, B(1)),
                    Term::el(NS_X, "FmlaMacro", S(1), 1, B(1)),
                    Term::el(NS_X, "TextHAlign", S(1), 1, B(1)),
                    Term::el(NS_X, "TextVAlign", S(1), 1, B(1)),
                    Term::el(NS_X, "LockText", S(401), 1, B(1)),
                    Term::el(NS_X, "JustLastX", S(401), 1, B(1)),
                    Term::el(NS_X, "SecretEdit", S(401), 1, B(1)),
                    Term::el(NS_X, "Default", S(401), 1, B(1)),
                    Term::el(NS_X, "Help", S(401), 1, B(1)),
                    Term::el(NS_X, "Cancel", S(401), 1, B(1)),
                    Term::el(NS_X, "Dismiss", S(401), 1, B(1)),
                    Term::el(NS_X, "Accel", S(8), 1, B(1)),
                    Term::el(NS_X, "Accel2", S(8), 1, B(1)),
                    Term::el(NS_X, "Row", S(8), 1, B(1)),
                    Term::el(NS_X, "Column", S(8), 1, B(1)),
                    Term::el(NS_X, "Visible", S(401), 1, B(1)),
                    Term::el(NS_X, "RowHidden", S(401), 1, B(1)),
                    Term::el(NS_X, "ColHidden", S(401), 1, B(1)),
                    Term::el(NS_X, "VTEdit", S(8), 1, B(1)),
                    Term::el(NS_X, "MultiLine", S(401), 1, B(1)),
                    Term::el(NS_X, "VScroll", S(401), 1, B(1)),
                    Term::el(NS_X, "ValidIds", S(401), 1, B(1)),
                    Term::el(NS_X, "FmlaRange", S(1), 1, B(1)),
                    Term::el(NS_X, "WidthMin", S(8), 1, B(1)),
                    Term::el(NS_X, "Sel", S(8), 1, B(1)),
                    Term::el(NS_X, "NoThreeD2", S(401), 1, B(1)),
                    Term::el(NS_X, "SelType", S(1), 1, B(1)),
                    Term::el(NS_X, "MultiSel", S(1), 1, B(1)),
                    Term::el(NS_X, "LCT", S(1), 1, B(1)),
                    Term::el(NS_X, "ListItem", S(1), 1, B(1)),
                    Term::el(NS_X, "DropStyle", S(1), 1, B(1)),
                    Term::el(NS_X, "Colored", S(401), 1, B(1)),
                    Term::el(NS_X, "DropLines", S(8), 1, B(1)),
                    Term::el(NS_X, "Checked", S(8), 1, B(1)),
                    Term::el(NS_X, "FmlaLink", S(1), 1, B(1)),
                    Term::el(NS_X, "FmlaPict", S(1), 1, B(1)),
                    Term::el(NS_X, "NoThreeD", S(401), 1, B(1)),
                    Term::el(NS_X, "FirstButton", S(401), 1, B(1)),
                    Term::el(NS_X, "FmlaGroup", S(1), 1, B(1)),
                    Term::el(NS_X, "Val", S(8), 1, B(1)),
                    Term::el(NS_X, "Min", S(8), 1, B(1)),
                    Term::el(NS_X, "Max", S(8), 1, B(1)),
                    Term::el(NS_X, "Inc", S(8), 1, B(1)),
                    Term::el(NS_X, "Page", S(8), 1, B(1)),
                    Term::el(NS_X, "Horiz", S(401), 1, B(1)),
                    Term::el(NS_X, "Dx", S(8), 1, B(1)),
                    Term::el(NS_X, "MapOCX", S(401), 1, B(1)),
                    Term::el(NS_X, "CF", S(462), 1, B(1)),
                    Term::el(NS_X, "Camera", S(401), 1, B(1)),
                    Term::el(NS_X, "RecalcAlways", S(401), 1, B(1)),
                    Term::el(NS_X, "AutoScale", S(401), 1, B(1)),
                    Term::el(NS_X, "DDE", S(401), 1, B(1)),
                    Term::el(NS_X, "UIObj", S(401), 1, B(1)),
                    Term::el(NS_X, "ScriptText", S(1), 1, B(1)),
                    Term::el(NS_X, "ScriptExtended", S(1), 1, B(1)),
                    Term::el(NS_X, "ScriptLanguage", S(9), 1, B(1)),
                    Term::el(NS_X, "ScriptLocation", S(9), 1, B(1)),
                    Term::el(NS_X, "FmlaTxbx", S(1), 1, B(1)),
                ],
                0, U,
            )
        ),
    },
    // 896: CT_Empty
    Complex {
        attributes: &[],
        content: Content::Empty,
    },
    // 897: CT_Rel
    Complex {
        attributes: &[
            Attr::optional(None, "id", 1),
        ],
        content: Content::Empty,
    },
    // 898: CT_Types
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::choice(
                &[
                    Term::el(NS_CT, "Default", C(899), 1, B(1)),
                    Term::el(NS_CT, "Override", C(900), 1, B(1)),
                ],
                0, U,
            )
        ),
    },
    // 899: CT_Default
    Complex {
        attributes: &[
            Attr::required(None, "Extension", 465),
            Attr::required(None, "ContentType", 464),
        ],
        content: Content::Empty,
    },
    // 900: CT_Override
    Complex {
        attributes: &[
            Attr::required(None, "ContentType", 464),
            Attr::required(None, "PartName", 5),
        ],
        content: Content::Empty,
    },
    // 901: CT_Relationships
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::seq(
                &[
                    Term::el(NS_PR, "Relationship", C(902), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 902: CT_Relationship
    Complex {
        attributes: &[
            Attr::optional(None, "TargetMode", 466),
            Attr::required(None, "Target", 5),
            Attr::required(None, "Type", 5),
            Attr::required(None, "Id", 4),
        ],
        content: Content::Text(1),
    },
    // 903: CT_CoreProperties
    Complex {
        attributes: &[],
        content: Content::Elements(
            Term::all(
                &[
                    Term::el(NS_CP, "category", S(1), 0, B(1)),
                    Term::el(NS_CP, "contentStatus", S(1), 0, B(1)),
                    Term::el(NS_DCTERMS, "created", X, 0, B(1)),
                    Term::el(NS_DC, "creator", X, 0, B(1)),
                    Term::el(NS_DC, "description", X, 0, B(1)),
                    Term::el(NS_DC, "identifier", X, 0, B(1)),
                    Term::el(NS_CP, "keywords", C(904), 0, B(1)),
                    Term::el(NS_DC, "language", X, 0, B(1)),
                    Term::el(NS_CP, "lastModifiedBy", S(1), 0, B(1)),
                    Term::el(NS_CP, "lastPrinted", S(24), 0, B(1)),
                    Term::el(NS_DCTERMS, "modified", X, 0, B(1)),
                    Term::el(NS_CP, "revision", S(1), 0, B(1)),
                    Term::el(NS_DC, "subject", X, 0, B(1)),
                    Term::el(NS_DC, "title", X, 0, B(1)),
                    Term::el(NS_CP, "version", S(1), 0, B(1)),
                ],
                1, B(1),
            )
        ),
    },
    // 904: CT_Keywords
    Complex {
        attributes: &[
            Attr::optional(NS_XML, "lang", 6),
        ],
        content: Content::Mixed(
            Term::seq(
                &[
                    Term::el(NS_CP, "value", C(905), 0, U),
                ],
                1, B(1),
            )
        ),
    },
    // 905: CT_Keyword
    Complex {
        attributes: &[
            Attr::optional(NS_XML, "lang", 6),
        ],
        content: Content::Text(1),
    },
];

/// The simple types, by their places.
pub(crate) static SIMPLE: &[Simple] = &[
    // 0
    Simple { name: "xsd:anySimpleType", form: SimpleForm::Builtin(Builtin::AnySimple) },
    // 1
    Simple { name: "xsd:string", form: SimpleForm::Builtin(Builtin::String) },
    // 2
    Simple { name: "xsd:token", form: SimpleForm::Builtin(Builtin::Token) },
    // 3
    Simple { name: "xsd:NCName", form: SimpleForm::Builtin(Builtin::NcName) },
    // 4
    Simple { name: "xsd:ID", form: SimpleForm::Builtin(Builtin::Id) },
    // 5
    Simple { name: "xsd:anyURI", form: SimpleForm::Builtin(Builtin::AnyUri) },
    // 6
    Simple { name: "xsd:language", form: SimpleForm::Builtin(Builtin::Language) },
    // 7
    Simple { name: "xsd:boolean", form: SimpleForm::Builtin(Builtin::Boolean) },
    // 8
    Simple { name: "xsd:integer", form: SimpleForm::Builtin(Builtin::Integer) },
    // 9
    Simple { name: "xsd:nonNegativeInteger", form: SimpleForm::Builtin(Builtin::NonNegativeInteger) },
    // 10
    Simple { name: "xsd:positiveInteger", form: SimpleForm::Builtin(Builtin::PositiveInteger) },
    // 11
    Simple { name: "xsd:long", form: SimpleForm::Builtin(Builtin::Long) },
    // 12
    Simple { name: "xsd:int", form: SimpleForm::Builtin(Builtin::Int) },
    // 13
    Simple { name: "xsd:short", form: SimpleForm::Builtin(Builtin::Short) },
    // 14
    Simple { name: "xsd:byte", form: SimpleForm::Builtin(Builtin::Byte) },
    // 15
    Simple { name: "xsd:unsignedLong", form: SimpleForm::Builtin(Builtin::UnsignedLong) },
    // 16
    Simple { name: "xsd:unsignedInt", form: SimpleForm::Builtin(Builtin::UnsignedInt) },
    // 17
    Simple { name: "xsd:unsignedShort", form: SimpleForm::Builtin(Builtin::UnsignedShort) },
    // 18
    Simple { name: "xsd:unsignedByte", form: SimpleForm::Builtin(Builtin::UnsignedByte) },
    // 19
    Simple { name: "xsd:decimal", form: SimpleForm::Builtin(Builtin::Decimal) },
    // 20
    Simple { name: "xsd:double", form: SimpleForm::Builtin(Builtin::Double) },
    // 21
    Simple { name: "xsd:float", form: SimpleForm::Builtin(Builtin::Float) },
    // 22
    Simple { name: "xsd:hexBinary", form: SimpleForm::Builtin(Builtin::HexBinary) },
    // 23
    Simple { name: "xsd:base64Binary", form: SimpleForm::Builtin(Builtin::Base64Binary) },
    // 24
    Simple { name: "xsd:dateTime", form: SimpleForm::Builtin(Builtin::DateTime) },
    // 25
    Simple { name: "xml:space", form: SimpleForm::Restriction { base: 3, facets: &[Facet::Enumeration(&["default", "preserve"])] } },
    // 26
    Simple { name: "ST_LongHexNumber", form: SimpleForm::Restriction { base: 22, facets: &[Facet::Length(4)] } },
    // 27
    Simple { name: "ST_ShortHexNumber", form: SimpleForm::Restriction { base: 22, facets: &[Facet::Length(2)] } },
    // 28
    Simple { name: "ST_UcharHexNumber", form: SimpleForm::Restriction { base: 22, facets: &[Facet::Length(1)] } },
    // 29
    Simple { name: "ST_DecimalNumberOrPercent", form: SimpleForm::Union(&[30, 411]) },
    // 30
    Simple { name: "ST_UnqualifiedPercentage", form: SimpleForm::Restriction { base: 8, facets: &[] } },
    // 31
    Simple { name: "ST_DecimalNumber", form: SimpleForm::Restriction { base: 8, facets: &[] } },
    // 32
    Simple { name: "ST_SignedTwipsMeasure", form: SimpleForm::Union(&[8, 409]) },
    // 33
    Simple { name: "ST_PixelsMeasure", form: SimpleForm::Restriction { base: 402, facets: &[] } },
    // 34
    Simple { name: "ST_HpsMeasure", form: SimpleForm::Union(&[402, 410]) },
    // 35
    Simple { name: "ST_SignedHpsMeasure", form: SimpleForm::Union(&[8, 409]) },
    // 36
    Simple { name: "ST_DateTime", form: SimpleForm::Restriction { base: 24, facets: &[] } },
    // 37
    Simple { name: "ST_MacroName", form: SimpleForm::Restriction { base: 1, facets: &[Facet::MaxLength(33)] } },
    // 38
    Simple { name: "ST_EighthPointMeasure", form: SimpleForm::Restriction { base: 402, facets: &[] } },
    // 39
    Simple { name: "ST_PointMeasure", form: SimpleForm::Restriction { base: 402, facets: &[] } },
    // 40
    Simple { name: "ST_TextScale", form: SimpleForm::Union(&[41, 42]) },
    // 41
    Simple { name: "ST_TextScalePercent", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["0*(600|([0-5]?[0-9]?[0-9]))%"])] } },
    // 42
    Simple { name: "ST_TextScaleDecimal", form: SimpleForm::Restriction { base: 8, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(600))] } },
    // 43
    Simple { name: "ST_HighlightColor", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["black", "blue", "cyan", "green", "magenta", "red", "yellow", "white", "darkBlue", "darkCyan", "darkGreen", "darkMagenta", "darkRed", "darkYellow", "darkGray", "lightGray", "none"])] } },
    // 44
    Simple { name: "ST_HexColorAuto", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["auto"])] } },
    // 45
    Simple { name: "ST_HexColor", form: SimpleForm::Union(&[44, 388]) },
    // 46
    Simple { name: "ST_Underline", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["single", "words", "double", "thick", "dotted", "dottedHeavy", "dash", "dashedHeavy", "dashLong", "dashLongHeavy", "dotDash", "dashDotHeavy", "dotDotDash", "dashDotDotHeavy", "wave", "wavyHeavy", "wavyDouble", "none"])] } },
    // 47
    Simple { name: "ST_TextEffect", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["blinkBackground", "lights", "antsBlack", "antsRed", "shimmer", "sparkle", "none"])] } },
    // 48
    Simple { name: "ST_Border", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["nil", "none", "single", "thick", "double", "dotted", "dashed", "dotDash", "dotDotDash", "triple", "thinThickSmallGap", "thickThinSmallGap", "thinThickThinSmallGap", "thinThickMediumGap", "thickThinMediumGap", "thinThickThinMediumGap", "thinThickLargeGap", "thickThinLargeGap", "thinThickThinLargeGap", "wave", "doubleWave", "dashSmallGap", "dashDotStroked", "threeDEmboss", "threeDEngrave", "outset", "inset", "apples", "archedScallops", "babyPacifier", "babyRattle", "balloons3Colors", "balloonsHotAir", "basicBlackDashes", "basicBlackDots", "basicBlackSquares", "basicThinLines", "basicWhiteDashes", "basicWhiteDots", "basicWhiteSquares", "basicWideInline", "basicWideMidline", "basicWideOutline", "bats", "birds", "birdsFlight", "cabins", "cakeSlice", "candyCorn", "celticKnotwork", "certificateBanner", "chainLink", "champagneBottle", "checkedBarBlack", "checkedBarColor", "checkered", "christmasTree", "circlesLines", "circlesRectangles", "classicalWave", "clocks", "compass", "confetti", "confettiGrays", "confettiOutline", "confettiStreamers", "confettiWhite", "cornerTriangles", "couponCutoutDashes", "couponCutoutDots", "crazyMaze", "creaturesButterfly", "creaturesFish", "creaturesInsects", "creaturesLadyBug", "crossStitch", "cup", "decoArch", "decoArchColor", "decoBlocks", "diamondsGray", "doubleD", "doubleDiamonds", "earth1", "earth2", "earth3", "eclipsingSquares1", "eclipsingSquares2", "eggsBlack", "fans", "film", "firecrackers", "flowersBlockPrint", "flowersDaisies", "flowersModern1", "flowersModern2", "flowersPansy", "flowersRedRose", "flowersRoses", "flowersTeacup", "flowersTiny", "gems", "gingerbreadMan", "gradient", "handmade1", "handmade2", "heartBalloon", "heartGray", "hearts", "heebieJeebies", "holly", "houseFunky", "hypnotic", "iceCreamCones", "lightBulb", "lightning1", "lightning2", "mapPins", "mapleLeaf", "mapleMuffins", "marquee", "marqueeToothed", "moons", "mosaic", "musicNotes", "northwest", "ovals", "packages", "palmsBlack", "palmsColor", "paperClips", "papyrus", "partyFavor", "partyGlass", "pencils", "people", "peopleWaving", "peopleHats", "poinsettias", "postageStamp", "pumpkin1", "pushPinNote2", "pushPinNote1", "pyramids", "pyramidsAbove", "quadrants", "rings", "safari", "sawtooth", "sawtoothGray", "scaredCat", "seattle", "shadowedSquares", "sharksTeeth", "shorebirdTracks", "skyrocket", "snowflakeFancy", "snowflakes", "sombrero", "southwest", "stars", "starsTop", "stars3d", "starsBlack", "starsShadowed", "sun", "swirligig", "tornPaper", "tornPaperBlack", "trees", "triangleParty", "triangles", "triangle1", "triangle2", "triangleCircle1", "triangleCircle2", "shapes1", "shapes2", "twistedLines1", "twistedLines2", "vine", "waveline", "weavingAngles", "weavingBraid", "weavingRibbon", "weavingStrips", "whiteFlowers", "woodwork", "xIllusions", "zanyTriangles", "zigZag", "zigZagStitch", "custom"])] } },
    // 49
    Simple { name: "ST_Shd", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["nil", "clear", "solid", "horzStripe", "vertStripe", "reverseDiagStripe", "diagStripe", "horzCross", "diagCross", "thinHorzStripe", "thinVertStripe", "thinReverseDiagStripe", "thinDiagStripe", "thinHorzCross", "thinDiagCross", "pct5", "pct10", "pct12", "pct15", "pct20", "pct25", "pct30", "pct35", "pct37", "pct40", "pct45", "pct50", "pct55", "pct60", "pct62", "pct65", "pct70", "pct75", "pct80", "pct85", "pct87", "pct90", "pct95"])] } },
    // 50
    Simple { name: "ST_Em", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "dot", "comma", "circle", "underDot"])] } },
    // 51
    Simple { name: "ST_CombineBrackets", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "round", "square", "angle", "curly"])] } },
    // 52
    Simple { name: "ST_HeightRule", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["auto", "exact", "atLeast"])] } },
    // 53
    Simple { name: "ST_Wrap", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["auto", "notBeside", "around", "tight", "through", "none"])] } },
    // 54
    Simple { name: "ST_VAnchor", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["text", "margin", "page"])] } },
    // 55
    Simple { name: "ST_HAnchor", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["text", "margin", "page"])] } },
    // 56
    Simple { name: "ST_DropCap", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "drop", "margin"])] } },
    // 57
    Simple { name: "ST_TabJc", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["clear", "start", "center", "end", "decimal", "bar", "num", "left", "right"])] } },
    // 58
    Simple { name: "ST_TabTlc", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "dot", "hyphen", "underscore", "heavy", "middleDot"])] } },
    // 59
    Simple { name: "ST_LineSpacingRule", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["auto", "exact", "atLeast"])] } },
    // 60
    Simple { name: "ST_Jc", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["start", "center", "end", "both", "mediumKashida", "distribute", "numTab", "highKashida", "lowKashida", "thaiDistribute", "left", "right"])] } },
    // 61
    Simple { name: "ST_JcTable", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["center", "end", "left", "right", "start"])] } },
    // 62
    Simple { name: "ST_View", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "print", "outline", "masterPages", "normal", "web"])] } },
    // 63
    Simple { name: "ST_Zoom", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "fullPage", "bestFit", "textFit"])] } },
    // 64
    Simple { name: "ST_Proof", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["clean", "dirty"])] } },
    // 65
    Simple { name: "ST_DocType", form: SimpleForm::Restriction { base: 1, facets: &[] } },
    // 66
    Simple { name: "ST_DocProtect", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "readOnly", "comments", "trackedChanges", "forms"])] } },
    // 67
    Simple { name: "ST_MailMergeDocType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["catalog", "envelopes", "mailingLabels", "formLetters", "email", "fax"])] } },
    // 68
    Simple { name: "ST_MailMergeDataType", form: SimpleForm::Restriction { base: 1, facets: &[] } },
    // 69
    Simple { name: "ST_MailMergeDest", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["newDocument", "printer", "email", "fax"])] } },
    // 70
    Simple { name: "ST_MailMergeOdsoFMDFieldType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["null", "dbColumn"])] } },
    // 71
    Simple { name: "ST_TextDirection", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["tb", "rl", "lr", "tbV", "rlV", "lrV", "btLr", "lrTb", "lrTbV", "tbLrV", "tbRl", "tbRlV"])] } },
    // 72
    Simple { name: "ST_TextAlignment", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["top", "center", "baseline", "bottom", "auto"])] } },
    // 73
    Simple { name: "ST_DisplacedByCustomXml", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["next", "prev"])] } },
    // 74
    Simple { name: "ST_AnnotationVMerge", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["cont", "rest"])] } },
    // 75
    Simple { name: "ST_TextboxTightWrap", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "allLines", "firstAndLastLine", "firstLineOnly", "lastLineOnly"])] } },
    // 76
    Simple { name: "ST_ObjectDrawAspect", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["content", "icon"])] } },
    // 77
    Simple { name: "ST_ObjectUpdateMode", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["always", "onCall"])] } },
    // 78
    Simple { name: "ST_FldCharType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["begin", "separate", "end"])] } },
    // 79
    Simple { name: "ST_InfoTextType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["text", "autoText"])] } },
    // 80
    Simple { name: "ST_FFHelpTextVal", form: SimpleForm::Restriction { base: 1, facets: &[Facet::MaxLength(256)] } },
    // 81
    Simple { name: "ST_FFStatusTextVal", form: SimpleForm::Restriction { base: 1, facets: &[Facet::MaxLength(140)] } },
    // 82
    Simple { name: "ST_FFName", form: SimpleForm::Restriction { base: 1, facets: &[Facet::MaxLength(65)] } },
    // 83
    Simple { name: "ST_FFTextType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["regular", "number", "date", "currentTime", "currentDate", "calculated"])] } },
    // 84
    Simple { name: "ST_SectionMark", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["nextPage", "nextColumn", "continuous", "evenPage", "oddPage"])] } },
    // 85
    Simple { name: "ST_NumberFormat", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["decimal", "upperRoman", "lowerRoman", "upperLetter", "lowerLetter", "ordinal", "cardinalText", "ordinalText", "hex", "chicago", "ideographDigital", "japaneseCounting", "aiueo", "iroha", "decimalFullWidth", "decimalHalfWidth", "japaneseLegal", "japaneseDigitalTenThousand", "decimalEnclosedCircle", "decimalFullWidth2", "aiueoFullWidth", "irohaFullWidth", "decimalZero", "bullet", "ganada", "chosung", "decimalEnclosedFullstop", "decimalEnclosedParen", "decimalEnclosedCircleChinese", "ideographEnclosedCircle", "ideographTraditional", "ideographZodiac", "ideographZodiacTraditional", "taiwaneseCounting", "ideographLegalTraditional", "taiwaneseCountingThousand", "taiwaneseDigital", "chineseCounting", "chineseLegalSimplified", "chineseCountingThousand", "koreanDigital", "koreanCounting", "koreanLegal", "koreanDigital2", "vietnameseCounting", "russianLower", "russianUpper", "none", "numberInDash", "hebrew1", "hebrew2", "arabicAlpha", "arabicAbjad", "hindiVowels", "hindiConsonants", "hindiNumbers", "hindiCounting", "thaiLetters", "thaiNumbers", "thaiCounting", "bahtText", "dollarText", "custom"])] } },
    // 86
    Simple { name: "ST_PageOrientation", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["portrait", "landscape"])] } },
    // 87
    Simple { name: "ST_PageBorderZOrder", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["front", "back"])] } },
    // 88
    Simple { name: "ST_PageBorderDisplay", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["allPages", "firstPage", "notFirstPage"])] } },
    // 89
    Simple { name: "ST_PageBorderOffset", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["page", "text"])] } },
    // 90
    Simple { name: "ST_ChapterSep", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["hyphen", "period", "colon", "emDash", "enDash"])] } },
    // 91
    Simple { name: "ST_LineNumberRestart", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["newPage", "newSection", "continuous"])] } },
    // 92
    Simple { name: "ST_VerticalJc", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["top", "center", "both", "bottom"])] } },
    // 93
    Simple { name: "ST_DocGrid", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["default", "lines", "linesAndChars", "snapToChars"])] } },
    // 94
    Simple { name: "ST_HdrFtr", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["even", "default", "first"])] } },
    // 95
    Simple { name: "ST_FtnEdn", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["normal", "separator", "continuationSeparator", "continuationNotice"])] } },
    // 96
    Simple { name: "ST_BrType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["page", "column", "textWrapping"])] } },
    // 97
    Simple { name: "ST_BrClear", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "left", "right", "all"])] } },
    // 98
    Simple { name: "ST_PTabAlignment", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["left", "center", "right"])] } },
    // 99
    Simple { name: "ST_PTabRelativeTo", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["margin", "indent"])] } },
    // 100
    Simple { name: "ST_PTabLeader", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "dot", "hyphen", "underscore", "middleDot"])] } },
    // 101
    Simple { name: "ST_ProofErr", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["spellStart", "spellEnd", "gramStart", "gramEnd"])] } },
    // 102
    Simple { name: "ST_EdGrp", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "everyone", "administrators", "contributors", "editors", "owners", "current"])] } },
    // 103
    Simple { name: "ST_Hint", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["default", "eastAsia"])] } },
    // 104
    Simple { name: "ST_Theme", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["majorEastAsia", "majorBidi", "majorAscii", "majorHAnsi", "minorEastAsia", "minorBidi", "minorAscii", "minorHAnsi"])] } },
    // 105
    Simple { name: "ST_RubyAlign", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["center", "distributeLetter", "distributeSpace", "left", "right", "rightVertical"])] } },
    // 106
    Simple { name: "ST_Lock", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["sdtLocked", "contentLocked", "unlocked", "sdtContentLocked"])] } },
    // 107
    Simple { name: "ST_SdtDateMappingType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["text", "date", "dateTime"])] } },
    // 108
    Simple { name: "ST_Direction", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["ltr", "rtl"])] } },
    // 109
    Simple { name: "ST_TblWidth", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["nil", "pct", "dxa", "auto"])] } },
    // 110
    Simple { name: "ST_MeasurementOrPercent", form: SimpleForm::Union(&[29, 409]) },
    // 111
    Simple { name: "ST_Merge", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["continue", "restart"])] } },
    // 112
    Simple { name: "ST_Cnf", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Length(12), Facet::Pattern(&["[01]*"])] } },
    // 113
    Simple { name: "ST_TblLayoutType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["fixed", "autofit"])] } },
    // 114
    Simple { name: "ST_TblOverlap", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["never", "overlap"])] } },
    // 115
    Simple { name: "ST_FtnPos", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["pageBottom", "beneathText", "sectEnd", "docEnd"])] } },
    // 116
    Simple { name: "ST_EdnPos", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["sectEnd", "docEnd"])] } },
    // 117
    Simple { name: "ST_RestartNumber", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["continuous", "eachSect", "eachPage"])] } },
    // 118
    Simple { name: "ST_MailMergeSourceType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["database", "addressBook", "document1", "document2", "text", "email", "native", "legacy", "master"])] } },
    // 119
    Simple { name: "ST_TargetScreenSz", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["544x376", "640x480", "720x512", "800x600", "1024x768", "1152x882", "1152x900", "1280x1024", "1600x1200", "1800x1440", "1920x1200"])] } },
    // 120
    Simple { name: "ST_CharacterSpacing", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["doNotCompress", "compressPunctuation", "compressPunctuationAndJapaneseKana"])] } },
    // 121
    Simple { name: "ST_WmlColorSchemeIndex", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["dark1", "light1", "dark2", "light2", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6", "hyperlink", "followedHyperlink"])] } },
    // 122
    Simple { name: "ST_StyleSort", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["name", "priority", "default", "font", "basedOn", "type", "0000", "0001", "0002", "0003", "0004", "0005"])] } },
    // 123
    Simple { name: "ST_FrameScrollbar", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["on", "off", "auto"])] } },
    // 124
    Simple { name: "ST_FrameLayout", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["rows", "cols", "none"])] } },
    // 125
    Simple { name: "ST_LevelSuffix", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["tab", "space", "nothing"])] } },
    // 126
    Simple { name: "ST_MultiLevelType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["singleLevel", "multilevel", "hybridMultilevel"])] } },
    // 127
    Simple { name: "ST_TblStyleOverrideType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["wholeTable", "firstRow", "lastRow", "firstCol", "lastCol", "band1Vert", "band2Vert", "band1Horz", "band2Horz", "neCell", "nwCell", "seCell", "swCell"])] } },
    // 128
    Simple { name: "ST_StyleType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["paragraph", "character", "table", "numbering"])] } },
    // 129
    Simple { name: "ST_FontFamily", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["decorative", "modern", "roman", "script", "swiss", "auto"])] } },
    // 130
    Simple { name: "ST_Pitch", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["fixed", "variable", "default"])] } },
    // 131
    Simple { name: "ST_ThemeColor", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["dark1", "light1", "dark2", "light2", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6", "hyperlink", "followedHyperlink", "none", "background1", "text1", "background2", "text2"])] } },
    // 132
    Simple { name: "ST_DocPartBehavior", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["content", "p", "pg"])] } },
    // 133
    Simple { name: "ST_DocPartType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "normal", "autoExp", "toolbar", "speller", "formFld", "bbPlcHdr"])] } },
    // 134
    Simple { name: "ST_DocPartGallery", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["placeholder", "any", "default", "docParts", "coverPg", "eq", "ftrs", "hdrs", "pgNum", "tbls", "watermarks", "autoTxt", "txtBox", "pgNumT", "pgNumB", "pgNumMargins", "tblOfContents", "bib", "custQuickParts", "custCoverPg", "custEq", "custFtrs", "custHdrs", "custPgNum", "custTbls", "custWatermarks", "custAutoTxt", "custTxtBox", "custPgNumT", "custPgNumB", "custPgNumMargins", "custTblOfContents", "custBib", "custom1", "custom2", "custom3", "custom4", "custom5"])] } },
    // 135
    Simple { name: "ST_CaptionPos", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["above", "below", "left", "right"])] } },
    // 136
    Simple { name: "ST_StyleMatrixColumnIndex", form: SimpleForm::Restriction { base: 16, facets: &[] } },
    // 137
    Simple { name: "ST_FontCollectionIndex", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["major", "minor", "none"])] } },
    // 138
    Simple { name: "ST_ColorSchemeIndex", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["dk1", "lt1", "dk2", "lt2", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6", "hlink", "folHlink"])] } },
    // 139
    Simple { name: "ST_Coordinate", form: SimpleForm::Union(&[140, 409]) },
    // 140
    Simple { name: "ST_CoordinateUnqualified", form: SimpleForm::Restriction { base: 11, facets: &[Facet::MinInclusive(Limit::Integer(-27_273_042_329_600)), Facet::MaxInclusive(Limit::Integer(27_273_042_316_900))] } },
    // 141
    Simple { name: "ST_Coordinate32", form: SimpleForm::Union(&[142, 409]) },
    // 142
    Simple { name: "ST_Coordinate32Unqualified", form: SimpleForm::Restriction { base: 12, facets: &[] } },
    // 143
    Simple { name: "ST_PositiveCoordinate", form: SimpleForm::Restriction { base: 11, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(27_273_042_316_900))] } },
    // 144
    Simple { name: "ST_PositiveCoordinate32", form: SimpleForm::Restriction { base: 142, facets: &[Facet::MinInclusive(Limit::Integer(0))] } },
    // 145
    Simple { name: "ST_Angle", form: SimpleForm::Restriction { base: 12, facets: &[] } },
    // 146
    Simple { name: "ST_FixedAngle", form: SimpleForm::Restriction { base: 145, facets: &[Facet::MinExclusive(Limit::Integer(-5_400_000)), Facet::MaxExclusive(Limit::Integer(5_400_000))] } },
    // 147
    Simple { name: "ST_PositiveFixedAngle", form: SimpleForm::Restriction { base: 145, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxExclusive(Limit::Integer(21_600_000))] } },
    // 148
    Simple { name: "ST_Percentage", form: SimpleForm::Union(&[149, 411]) },
    // 149
    Simple { name: "ST_PercentageDecimal", form: SimpleForm::Restriction { base: 12, facets: &[] } },
    // 150
    Simple { name: "ST_PositivePercentage", form: SimpleForm::Union(&[151, 413]) },
    // 151
    Simple { name: "ST_PositivePercentageDecimal", form: SimpleForm::Restriction { base: 149, facets: &[Facet::MinInclusive(Limit::Integer(0))] } },
    // 152
    Simple { name: "ST_FixedPercentage", form: SimpleForm::Union(&[153, 412]) },
    // 153
    Simple { name: "ST_FixedPercentageDecimal", form: SimpleForm::Restriction { base: 149, facets: &[Facet::MinInclusive(Limit::Integer(-100_000)), Facet::MaxInclusive(Limit::Integer(100_000))] } },
    // 154
    Simple { name: "ST_PositiveFixedPercentage", form: SimpleForm::Union(&[155, 414]) },
    // 155
    Simple { name: "ST_PositiveFixedPercentageDecimal", form: SimpleForm::Restriction { base: 149, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(100_000))] } },
    // 156
    Simple { name: "ST_SystemColorVal", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["scrollBar", "background", "activeCaption", "inactiveCaption", "menu", "window", "windowFrame", "menuText", "windowText", "captionText", "activeBorder", "inactiveBorder", "appWorkspace", "highlight", "highlightText", "btnFace", "btnShadow", "grayText", "btnText", "inactiveCaptionText", "btnHighlight", "3dDkShadow", "3dLight", "infoText", "infoBk", "hotLight", "gradientActiveCaption", "gradientInactiveCaption", "menuHighlight", "menuBar"])] } },
    // 157
    Simple { name: "ST_SchemeColorVal", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["bg1", "tx1", "bg2", "tx2", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6", "hlink", "folHlink", "phClr", "dk1", "lt1", "dk2", "lt2"])] } },
    // 158
    Simple { name: "ST_PresetColorVal", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["aliceBlue", "antiqueWhite", "aqua", "aquamarine", "azure", "beige", "bisque", "black", "blanchedAlmond", "blue", "blueViolet", "brown", "burlyWood", "cadetBlue", "chartreuse", "chocolate", "coral", "cornflowerBlue", "cornsilk", "crimson", "cyan", "darkBlue", "darkCyan", "darkGoldenrod", "darkGray", "darkGrey", "darkGreen", "darkKhaki", "darkMagenta", "darkOliveGreen", "darkOrange", "darkOrchid", "darkRed", "darkSalmon", "darkSeaGreen", "darkSlateBlue", "darkSlateGray", "darkSlateGrey", "darkTurquoise", "darkViolet", "dkBlue", "dkCyan", "dkGoldenrod", "dkGray", "dkGrey", "dkGreen", "dkKhaki", "dkMagenta", "dkOliveGreen", "dkOrange", "dkOrchid", "dkRed", "dkSalmon", "dkSeaGreen", "dkSlateBlue", "dkSlateGray", "dkSlateGrey", "dkTurquoise", "dkViolet", "deepPink", "deepSkyBlue", "dimGray", "dimGrey", "dodgerBlue", "firebrick", "floralWhite", "forestGreen", "fuchsia", "gainsboro", "ghostWhite", "gold", "goldenrod", "gray", "grey", "green", "greenYellow", "honeydew", "hotPink", "indianRed", "indigo", "ivory", "khaki", "lavender", "lavenderBlush", "lawnGreen", "lemonChiffon", "lightBlue", "lightCoral", "lightCyan", "lightGoldenrodYellow", "lightGray", "lightGrey", "lightGreen", "lightPink", "lightSalmon", "lightSeaGreen", "lightSkyBlue", "lightSlateGray", "lightSlateGrey", "lightSteelBlue", "lightYellow", "ltBlue", "ltCoral", "ltCyan", "ltGoldenrodYellow", "ltGray", "ltGrey", "ltGreen", "ltPink", "ltSalmon", "ltSeaGreen", "ltSkyBlue", "ltSlateGray", "ltSlateGrey", "ltSteelBlue", "ltYellow", "lime", "limeGreen", "linen", "magenta", "maroon", "medAquamarine", "medBlue", "medOrchid", "medPurple", "medSeaGreen", "medSlateBlue", "medSpringGreen", "medTurquoise", "medVioletRed", "mediumAquamarine", "mediumBlue", "mediumOrchid", "mediumPurple", "mediumSeaGreen", "mediumSlateBlue", "mediumSpringGreen", "mediumTurquoise", "mediumVioletRed", "midnightBlue", "mintCream", "mistyRose", "moccasin", "navajoWhite", "navy", "oldLace", "olive", "oliveDrab", "orange", "orangeRed", "orchid", "paleGoldenrod", "paleGreen", "paleTurquoise", "paleVioletRed", "papayaWhip", "peachPuff", "peru", "pink", "plum", "powderBlue", "purple", "red", "rosyBrown", "royalBlue", "saddleBrown", "salmon", "sandyBrown", "seaGreen", "seaShell", "sienna", "silver", "skyBlue", "slateBlue", "slateGray", "slateGrey", "snow", "springGreen", "steelBlue", "tan", "teal", "thistle", "tomato", "turquoise", "violet", "wheat", "white", "whiteSmoke", "yellow", "yellowGreen"])] } },
    // 159
    Simple { name: "ST_RectAlignment", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["tl", "t", "tr", "l", "ctr", "r", "bl", "b", "br"])] } },
    // 160
    Simple { name: "ST_BlackWhiteMode", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["clr", "auto", "gray", "ltGray", "invGray", "grayWhite", "blackGray", "blackWhite", "black", "white", "hidden"])] } },
    // 161
    Simple { name: "ST_DrawingElementId", form: SimpleForm::Restriction { base: 16, facets: &[] } },
    // 162
    Simple { name: "ST_ChartBuildStep", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["category", "ptInCategory", "series", "ptInSeries", "allPts", "gridLegend"])] } },
    // 163
    Simple { name: "ST_DgmBuildStep", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["sp", "bg"])] } },
    // 164
    Simple { name: "ST_AnimationBuildType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["allAtOnce"])] } },
    // 165
    Simple { name: "ST_AnimationDgmOnlyBuildType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["one", "lvlOne", "lvlAtOnce"])] } },
    // 166
    Simple { name: "ST_AnimationDgmBuildType", form: SimpleForm::Union(&[164, 165]) },
    // 167
    Simple { name: "ST_AnimationChartOnlyBuildType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["series", "category", "seriesEl", "categoryEl"])] } },
    // 168
    Simple { name: "ST_AnimationChartBuildType", form: SimpleForm::Union(&[164, 167]) },
    // 169
    Simple { name: "ST_PresetCameraType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["legacyObliqueTopLeft", "legacyObliqueTop", "legacyObliqueTopRight", "legacyObliqueLeft", "legacyObliqueFront", "legacyObliqueRight", "legacyObliqueBottomLeft", "legacyObliqueBottom", "legacyObliqueBottomRight", "legacyPerspectiveTopLeft", "legacyPerspectiveTop", "legacyPerspectiveTopRight", "legacyPerspectiveLeft", "legacyPerspectiveFront", "legacyPerspectiveRight", "legacyPerspectiveBottomLeft", "legacyPerspectiveBottom", "legacyPerspectiveBottomRight", "orthographicFront", "isometricTopUp", "isometricTopDown", "isometricBottomUp", "isometricBottomDown", "isometricLeftUp", "isometricLeftDown", "isometricRightUp", "isometricRightDown", "isometricOffAxis1Left", "isometricOffAxis1Right", "isometricOffAxis1Top", "isometricOffAxis2Left", "isometricOffAxis2Right", "isometricOffAxis2Top", "isometricOffAxis3Left", "isometricOffAxis3Right", "isometricOffAxis3Bottom", "isometricOffAxis4Left", "isometricOffAxis4Right", "isometricOffAxis4Bottom", "obliqueTopLeft", "obliqueTop", "obliqueTopRight", "obliqueLeft", "obliqueRight", "obliqueBottomLeft", "obliqueBottom", "obliqueBottomRight", "perspectiveFront", "perspectiveLeft", "perspectiveRight", "perspectiveAbove", "perspectiveBelow", "perspectiveAboveLeftFacing", "perspectiveAboveRightFacing", "perspectiveContrastingLeftFacing", "perspectiveContrastingRightFacing", "perspectiveHeroicLeftFacing", "perspectiveHeroicRightFacing", "perspectiveHeroicExtremeLeftFacing", "perspectiveHeroicExtremeRightFacing", "perspectiveRelaxed", "perspectiveRelaxedModerately"])] } },
    // 170
    Simple { name: "ST_FOVAngle", form: SimpleForm::Restriction { base: 145, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(10_800_000))] } },
    // 171
    Simple { name: "ST_LightRigDirection", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["tl", "t", "tr", "l", "r", "bl", "b", "br"])] } },
    // 172
    Simple { name: "ST_LightRigType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["legacyFlat1", "legacyFlat2", "legacyFlat3", "legacyFlat4", "legacyNormal1", "legacyNormal2", "legacyNormal3", "legacyNormal4", "legacyHarsh1", "legacyHarsh2", "legacyHarsh3", "legacyHarsh4", "threePt", "balanced", "soft", "harsh", "flood", "contrasting", "morning", "sunrise", "sunset", "chilly", "freezing", "flat", "twoPt", "glow", "brightRoom"])] } },
    // 173
    Simple { name: "ST_BevelPresetType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["relaxedInset", "circle", "slope", "cross", "angle", "softRound", "convex", "coolSlant", "divot", "riblet", "hardEdge", "artDeco"])] } },
    // 174
    Simple { name: "ST_PresetMaterialType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["legacyMatte", "legacyPlastic", "legacyMetal", "legacyWireframe", "matte", "plastic", "metal", "warmMatte", "translucentPowder", "powder", "dkEdge", "softEdge", "clear", "flat", "softmetal"])] } },
    // 175
    Simple { name: "ST_PresetShadowVal", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["shdw1", "shdw2", "shdw3", "shdw4", "shdw5", "shdw6", "shdw7", "shdw8", "shdw9", "shdw10", "shdw11", "shdw12", "shdw13", "shdw14", "shdw15", "shdw16", "shdw17", "shdw18", "shdw19", "shdw20"])] } },
    // 176
    Simple { name: "ST_PathShadeType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["shape", "circle", "rect"])] } },
    // 177
    Simple { name: "ST_TileFlipMode", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "x", "y", "xy"])] } },
    // 178
    Simple { name: "ST_BlipCompression", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["email", "screen", "print", "hqprint", "none"])] } },
    // 179
    Simple { name: "ST_PresetPatternVal", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["pct5", "pct10", "pct20", "pct25", "pct30", "pct40", "pct50", "pct60", "pct70", "pct75", "pct80", "pct90", "horz", "vert", "ltHorz", "ltVert", "dkHorz", "dkVert", "narHorz", "narVert", "dashHorz", "dashVert", "cross", "dnDiag", "upDiag", "ltDnDiag", "ltUpDiag", "dkDnDiag", "dkUpDiag", "wdDnDiag", "wdUpDiag", "dashDnDiag", "dashUpDiag", "diagCross", "smCheck", "lgCheck", "smGrid", "lgGrid", "dotGrid", "smConfetti", "lgConfetti", "horzBrick", "diagBrick", "solidDmnd", "openDmnd", "dotDmnd", "plaid", "sphere", "weave", "divot", "shingle", "wave", "trellis", "zigZag"])] } },
    // 180
    Simple { name: "ST_BlendMode", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["over", "mult", "screen", "darken", "lighten"])] } },
    // 181
    Simple { name: "ST_EffectContainerType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["sib", "tree"])] } },
    // 182
    Simple { name: "ST_ShapeType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["line", "lineInv", "triangle", "rtTriangle", "rect", "diamond", "parallelogram", "trapezoid", "nonIsoscelesTrapezoid", "pentagon", "hexagon", "heptagon", "octagon", "decagon", "dodecagon", "star4", "star5", "star6", "star7", "star8", "star10", "star12", "star16", "star24", "star32", "roundRect", "round1Rect", "round2SameRect", "round2DiagRect", "snipRoundRect", "snip1Rect", "snip2SameRect", "snip2DiagRect", "plaque", "ellipse", "teardrop", "homePlate", "chevron", "pieWedge", "pie", "blockArc", "donut", "noSmoking", "rightArrow", "leftArrow", "upArrow", "downArrow", "stripedRightArrow", "notchedRightArrow", "bentUpArrow", "leftRightArrow", "upDownArrow", "leftUpArrow", "leftRightUpArrow", "quadArrow", "leftArrowCallout", "rightArrowCallout", "upArrowCallout", "downArrowCallout", "leftRightArrowCallout", "upDownArrowCallout", "quadArrowCallout", "bentArrow", "uturnArrow", "circularArrow", "leftCircularArrow", "leftRightCircularArrow", "curvedRightArrow", "curvedLeftArrow", "curvedUpArrow", "curvedDownArrow", "swooshArrow", "cube", "can", "lightningBolt", "heart", "sun", "moon", "smileyFace", "irregularSeal1", "irregularSeal2", "foldedCorner", "bevel", "frame", "halfFrame", "corner", "diagStripe", "chord", "arc", "leftBracket", "rightBracket", "leftBrace", "rightBrace", "bracketPair", "bracePair", "straightConnector1", "bentConnector2", "bentConnector3", "bentConnector4", "bentConnector5", "curvedConnector2", "curvedConnector3", "curvedConnector4", "curvedConnector5", "callout1", "callout2", "callout3", "accentCallout1", "accentCallout2", "accentCallout3", "borderCallout1", "borderCallout2", "borderCallout3", "accentBorderCallout1", "accentBorderCallout2", "accentBorderCallout3", "wedgeRectCallout", "wedgeRoundRectCallout", "wedgeEllipseCallout", "cloudCallout", "cloud", "ribbon", "ribbon2", "ellipseRibbon", "ellipseRibbon2", "leftRightRibbon", "verticalScroll", "horizontalScroll", "wave", "doubleWave", "plus", "flowChartProcess", "flowChartDecision", "flowChartInputOutput", "flowChartPredefinedProcess", "flowChartInternalStorage", "flowChartDocument", "flowChartMultidocument", "flowChartTerminator", "flowChartPreparation", "flowChartManualInput", "flowChartManualOperation", "flowChartConnector", "flowChartPunchedCard", "flowChartPunchedTape", "flowChartSummingJunction", "flowChartOr", "flowChartCollate", "flowChartSort", "flowChartExtract", "flowChartMerge", "flowChartOfflineStorage", "flowChartOnlineStorage", "flowChartMagneticTape", "flowChartMagneticDisk", "flowChartMagneticDrum", "flowChartDisplay", "flowChartDelay", "flowChartAlternateProcess", "flowChartOffpageConnector", "actionButtonBlank", "actionButtonHome", "actionButtonHelp", "actionButtonInformation", "actionButtonForwardNext", "actionButtonBackPrevious", "actionButtonEnd", "actionButtonBeginning", "actionButtonReturn", "actionButtonDocument", "actionButtonSound", "actionButtonMovie", "gear6", "gear9", "funnel", "mathPlus", "mathMinus", "mathMultiply", "mathDivide", "mathEqual", "mathNotEqual", "cornerTabs", "squareTabs", "plaqueTabs", "chartX", "chartStar", "chartPlus"])] } },
    // 183
    Simple { name: "ST_TextShapeType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["textNoShape", "textPlain", "textStop", "textTriangle", "textTriangleInverted", "textChevron", "textChevronInverted", "textRingInside", "textRingOutside", "textArchUp", "textArchDown", "textCircle", "textButton", "textArchUpPour", "textArchDownPour", "textCirclePour", "textButtonPour", "textCurveUp", "textCurveDown", "textCanUp", "textCanDown", "textWave1", "textWave2", "textDoubleWave1", "textWave4", "textInflate", "textDeflate", "textInflateBottom", "textDeflateBottom", "textInflateTop", "textDeflateTop", "textDeflateInflate", "textDeflateInflateDeflate", "textFadeRight", "textFadeLeft", "textFadeUp", "textFadeDown", "textSlantUp", "textSlantDown", "textCascadeUp", "textCascadeDown"])] } },
    // 184
    Simple { name: "ST_GeomGuideName", form: SimpleForm::Restriction { base: 2, facets: &[] } },
    // 185
    Simple { name: "ST_GeomGuideFormula", form: SimpleForm::Restriction { base: 1, facets: &[] } },
    // 186
    Simple { name: "ST_AdjCoordinate", form: SimpleForm::Union(&[139, 184]) },
    // 187
    Simple { name: "ST_AdjAngle", form: SimpleForm::Union(&[145, 184]) },
    // 188
    Simple { name: "ST_PathFillMode", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "norm", "lighten", "lightenLess", "darken", "darkenLess"])] } },
    // 189
    Simple { name: "ST_LineEndType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "triangle", "stealth", "diamond", "oval", "arrow"])] } },
    // 190
    Simple { name: "ST_LineEndWidth", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["sm", "med", "lg"])] } },
    // 191
    Simple { name: "ST_LineEndLength", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["sm", "med", "lg"])] } },
    // 192
    Simple { name: "ST_PresetLineDashVal", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["solid", "dot", "dash", "lgDash", "dashDot", "lgDashDot", "lgDashDotDot", "sysDash", "sysDot", "sysDashDot", "sysDashDotDot"])] } },
    // 193
    Simple { name: "ST_LineCap", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["rnd", "sq", "flat"])] } },
    // 194
    Simple { name: "ST_LineWidth", form: SimpleForm::Restriction { base: 142, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(20_116_800))] } },
    // 195
    Simple { name: "ST_PenAlignment", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["ctr", "in"])] } },
    // 196
    Simple { name: "ST_CompoundLine", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["sng", "dbl", "thickThin", "thinThick", "tri"])] } },
    // 197
    Simple { name: "ST_ShapeID", form: SimpleForm::Restriction { base: 2, facets: &[] } },
    // 198
    Simple { name: "ST_OnOffStyleType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["on", "off", "def"])] } },
    // 199
    Simple { name: "ST_TextAnchoringType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["t", "ctr", "b", "just", "dist"])] } },
    // 200
    Simple { name: "ST_TextVertOverflowType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["overflow", "ellipsis", "clip"])] } },
    // 201
    Simple { name: "ST_TextHorzOverflowType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["overflow", "clip"])] } },
    // 202
    Simple { name: "ST_TextVerticalType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["horz", "vert", "vert270", "wordArtVert", "eaVert", "mongolianVert", "wordArtVertRtl"])] } },
    // 203
    Simple { name: "ST_TextWrappingType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "square"])] } },
    // 204
    Simple { name: "ST_TextColumnCount", form: SimpleForm::Restriction { base: 12, facets: &[Facet::MinInclusive(Limit::Integer(1)), Facet::MaxInclusive(Limit::Integer(16))] } },
    // 205
    Simple { name: "ST_TextFontScalePercentOrPercentString", form: SimpleForm::Union(&[206, 411]) },
    // 206
    Simple { name: "ST_TextFontScalePercent", form: SimpleForm::Restriction { base: 149, facets: &[Facet::MinInclusive(Limit::Integer(1000)), Facet::MaxInclusive(Limit::Integer(100_000))] } },
    // 207
    Simple { name: "ST_TextBulletStartAtNum", form: SimpleForm::Restriction { base: 12, facets: &[Facet::MinInclusive(Limit::Integer(1)), Facet::MaxInclusive(Limit::Integer(32767))] } },
    // 208
    Simple { name: "ST_TextAutonumberScheme", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["alphaLcParenBoth", "alphaUcParenBoth", "alphaLcParenR", "alphaUcParenR", "alphaLcPeriod", "alphaUcPeriod", "arabicParenBoth", "arabicParenR", "arabicPeriod", "arabicPlain", "romanLcParenBoth", "romanUcParenBoth", "romanLcParenR", "romanUcParenR", "romanLcPeriod", "romanUcPeriod", "circleNumDbPlain", "circleNumWdBlackPlain", "circleNumWdWhitePlain", "arabicDbPeriod", "arabicDbPlain", "ea1ChsPeriod", "ea1ChsPlain", "ea1ChtPeriod", "ea1ChtPlain", "ea1JpnChsDbPeriod", "ea1JpnKorPlain", "ea1JpnKorPeriod", "arabic1Minus", "arabic2Minus", "hebrew2Minus", "thaiAlphaPeriod", "thaiAlphaParenR", "thaiAlphaParenBoth", "thaiNumPeriod", "thaiNumParenR", "thaiNumParenBoth", "hindiAlphaPeriod", "hindiNumPeriod", "hindiNumParenR", "hindiAlpha1Period"])] } },
    // 209
    Simple { name: "ST_TextBulletSize", form: SimpleForm::Union(&[210, 211]) },
    // 210
    Simple { name: "ST_TextBulletSizePercent", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["0*((2[5-9])|([3-9][0-9])|([1-3][0-9][0-9])|400)%"])] } },
    // 211
    Simple { name: "ST_TextBulletSizeDecimal", form: SimpleForm::Restriction { base: 149, facets: &[Facet::MinInclusive(Limit::Integer(25000)), Facet::MaxInclusive(Limit::Integer(400_000))] } },
    // 212
    Simple { name: "ST_TextPoint", form: SimpleForm::Union(&[213, 409]) },
    // 213
    Simple { name: "ST_TextPointUnqualified", form: SimpleForm::Restriction { base: 12, facets: &[Facet::MinInclusive(Limit::Integer(-400_000)), Facet::MaxInclusive(Limit::Integer(400_000))] } },
    // 214
    Simple { name: "ST_TextNonNegativePoint", form: SimpleForm::Restriction { base: 12, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(400_000))] } },
    // 215
    Simple { name: "ST_TextFontSize", form: SimpleForm::Restriction { base: 12, facets: &[Facet::MinInclusive(Limit::Integer(100)), Facet::MaxInclusive(Limit::Integer(400_000))] } },
    // 216
    Simple { name: "ST_TextTypeface", form: SimpleForm::Restriction { base: 1, facets: &[] } },
    // 217
    Simple { name: "ST_PitchFamily", form: SimpleForm::Restriction { base: 14, facets: &[Facet::Enumeration(&["00", "01", "02", "16", "17", "18", "32", "33", "34", "48", "49", "50", "64", "65", "66", "80", "81", "82"])] } },
    // 218
    Simple { name: "ST_TextUnderlineType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "words", "sng", "dbl", "heavy", "dotted", "dottedHeavy", "dash", "dashHeavy", "dashLong", "dashLongHeavy", "dotDash", "dotDashHeavy", "dotDotDash", "dotDotDashHeavy", "wavy", "wavyHeavy", "wavyDbl"])] } },
    // 219
    Simple { name: "ST_TextStrikeType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["noStrike", "sngStrike", "dblStrike"])] } },
    // 220
    Simple { name: "ST_TextCapsType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "small", "all"])] } },
    // 221
    Simple { name: "ST_TextSpacingPoint", form: SimpleForm::Restriction { base: 12, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(158_400))] } },
    // 222
    Simple { name: "ST_TextSpacingPercentOrPercentString", form: SimpleForm::Union(&[223, 411]) },
    // 223
    Simple { name: "ST_TextSpacingPercent", form: SimpleForm::Restriction { base: 149, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(13_200_000))] } },
    // 224
    Simple { name: "ST_TextMargin", form: SimpleForm::Restriction { base: 142, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(51_206_400))] } },
    // 225
    Simple { name: "ST_TextIndent", form: SimpleForm::Restriction { base: 142, facets: &[Facet::MinInclusive(Limit::Integer(-51_206_400)), Facet::MaxInclusive(Limit::Integer(51_206_400))] } },
    // 226
    Simple { name: "ST_TextTabAlignType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["l", "ctr", "r", "dec"])] } },
    // 227
    Simple { name: "ST_TextAlignType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["l", "ctr", "r", "just", "justLow", "dist", "thaiDist"])] } },
    // 228
    Simple { name: "ST_TextFontAlignType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["auto", "t", "ctr", "base", "b"])] } },
    // 229
    Simple { name: "ST_TextIndentLevelType", form: SimpleForm::Restriction { base: 12, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(8))] } },
    // 230
    Simple { name: "ST_WrapDistance", form: SimpleForm::Restriction { base: 16, facets: &[] } },
    // 231
    Simple { name: "ST_WrapText", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["bothSides", "left", "right", "largest"])] } },
    // 232
    Simple { name: "ST_PositionOffset", form: SimpleForm::Restriction { base: 12, facets: &[] } },
    // 233
    Simple { name: "ST_AlignH", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["left", "right", "center", "inside", "outside"])] } },
    // 234
    Simple { name: "ST_RelFromH", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["margin", "page", "column", "character", "leftMargin", "rightMargin", "insideMargin", "outsideMargin"])] } },
    // 235
    Simple { name: "ST_AlignV", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["top", "bottom", "center", "inside", "outside"])] } },
    // 236
    Simple { name: "ST_RelFromV", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["margin", "page", "paragraph", "line", "topMargin", "bottomMargin", "insideMargin", "outsideMargin"])] } },
    // 237
    Simple { name: "ST_LayoutTarget", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["inner", "outer"])] } },
    // 238
    Simple { name: "ST_LayoutMode", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["edge", "factor"])] } },
    // 239
    Simple { name: "ST_RotX", form: SimpleForm::Restriction { base: 14, facets: &[Facet::MinInclusive(Limit::Integer(-90)), Facet::MaxInclusive(Limit::Integer(90))] } },
    // 240
    Simple { name: "ST_HPercent", form: SimpleForm::Union(&[241, 242]) },
    // 241
    Simple { name: "ST_HPercentWithSymbol", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["0*(([5-9])|([1-9][0-9])|([1-4][0-9][0-9])|500)%"])] } },
    // 242
    Simple { name: "ST_HPercentUShort", form: SimpleForm::Restriction { base: 17, facets: &[Facet::MinInclusive(Limit::Integer(5)), Facet::MaxInclusive(Limit::Integer(500))] } },
    // 243
    Simple { name: "ST_RotY", form: SimpleForm::Restriction { base: 17, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(360))] } },
    // 244
    Simple { name: "ST_DepthPercent", form: SimpleForm::Union(&[245, 246]) },
    // 245
    Simple { name: "ST_DepthPercentWithSymbol", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["0*(([2-9][0-9])|([1-9][0-9][0-9])|(1[0-9][0-9][0-9])|2000)%"])] } },
    // 246
    Simple { name: "ST_DepthPercentUShort", form: SimpleForm::Restriction { base: 17, facets: &[Facet::MinInclusive(Limit::Integer(20)), Facet::MaxInclusive(Limit::Integer(2000))] } },
    // 247
    Simple { name: "ST_Perspective", form: SimpleForm::Restriction { base: 18, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(240))] } },
    // 248
    Simple { name: "ST_Thickness", form: SimpleForm::Union(&[249, 16]) },
    // 249
    Simple { name: "ST_ThicknessPercent", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["([0-9]+)%"])] } },
    // 250
    Simple { name: "ST_GapAmount", form: SimpleForm::Union(&[251, 252]) },
    // 251
    Simple { name: "ST_GapAmountPercent", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["0*(([0-9])|([1-9][0-9])|([1-4][0-9][0-9])|500)%"])] } },
    // 252
    Simple { name: "ST_GapAmountUShort", form: SimpleForm::Restriction { base: 17, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(500))] } },
    // 253
    Simple { name: "ST_Overlap", form: SimpleForm::Union(&[254, 255]) },
    // 254
    Simple { name: "ST_OverlapPercent", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["(-?0*(([0-9])|([1-9][0-9])|100))%"])] } },
    // 255
    Simple { name: "ST_OverlapByte", form: SimpleForm::Restriction { base: 14, facets: &[Facet::MinInclusive(Limit::Integer(-100)), Facet::MaxInclusive(Limit::Integer(100))] } },
    // 256
    Simple { name: "ST_BubbleScale", form: SimpleForm::Union(&[257, 258]) },
    // 257
    Simple { name: "ST_BubbleScalePercent", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["0*(([0-9])|([1-9][0-9])|([1-2][0-9][0-9])|300)%"])] } },
    // 258
    Simple { name: "ST_BubbleScaleUInt", form: SimpleForm::Restriction { base: 16, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(300))] } },
    // 259
    Simple { name: "ST_SizeRepresents", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["area", "w"])] } },
    // 260
    Simple { name: "ST_FirstSliceAng", form: SimpleForm::Restriction { base: 17, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(360))] } },
    // 261
    Simple { name: "ST_HoleSize", form: SimpleForm::Union(&[262, 263]) },
    // 262
    Simple { name: "ST_HoleSizePercent", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["0*([1-9]|([1-8][0-9])|90)%"])] } },
    // 263
    Simple { name: "ST_HoleSizeUByte", form: SimpleForm::Restriction { base: 18, facets: &[Facet::MinInclusive(Limit::Integer(1)), Facet::MaxInclusive(Limit::Integer(90))] } },
    // 264
    Simple { name: "ST_SplitType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["auto", "cust", "percent", "pos", "val"])] } },
    // 265
    Simple { name: "ST_SecondPieSize", form: SimpleForm::Union(&[266, 267]) },
    // 266
    Simple { name: "ST_SecondPieSizePercent", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["0*(([5-9])|([1-9][0-9])|(1[0-9][0-9])|200)%"])] } },
    // 267
    Simple { name: "ST_SecondPieSizeUShort", form: SimpleForm::Restriction { base: 17, facets: &[Facet::MinInclusive(Limit::Integer(5)), Facet::MaxInclusive(Limit::Integer(200))] } },
    // 268
    Simple { name: "ST_LblAlgn", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["ctr", "l", "r"])] } },
    // 269
    Simple { name: "ST_DLblPos", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["bestFit", "b", "ctr", "inBase", "inEnd", "l", "outEnd", "r", "t"])] } },
    // 270
    Simple { name: "ST_MarkerStyle", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["circle", "dash", "diamond", "dot", "none", "picture", "plus", "square", "star", "triangle", "x", "auto"])] } },
    // 271
    Simple { name: "ST_MarkerSize", form: SimpleForm::Restriction { base: 18, facets: &[Facet::MinInclusive(Limit::Integer(2)), Facet::MaxInclusive(Limit::Integer(72))] } },
    // 272
    Simple { name: "ST_TrendlineType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["exp", "linear", "log", "movingAvg", "poly", "power"])] } },
    // 273
    Simple { name: "ST_Order", form: SimpleForm::Restriction { base: 18, facets: &[Facet::MinInclusive(Limit::Integer(2)), Facet::MaxInclusive(Limit::Integer(6))] } },
    // 274
    Simple { name: "ST_Period", form: SimpleForm::Restriction { base: 16, facets: &[Facet::MinInclusive(Limit::Integer(2))] } },
    // 275
    Simple { name: "ST_ErrDir", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["x", "y"])] } },
    // 276
    Simple { name: "ST_ErrBarType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["both", "minus", "plus"])] } },
    // 277
    Simple { name: "ST_ErrValType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["cust", "fixedVal", "percentage", "stdDev", "stdErr"])] } },
    // 278
    Simple { name: "ST_Grouping", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["percentStacked", "standard", "stacked"])] } },
    // 279
    Simple { name: "ST_ScatterStyle", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "line", "lineMarker", "marker", "smooth", "smoothMarker"])] } },
    // 280
    Simple { name: "ST_RadarStyle", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["standard", "marker", "filled"])] } },
    // 281
    Simple { name: "ST_BarGrouping", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["percentStacked", "clustered", "standard", "stacked"])] } },
    // 282
    Simple { name: "ST_BarDir", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["bar", "col"])] } },
    // 283
    Simple { name: "ST_Shape", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["cone", "coneToMax", "box", "cylinder", "pyramid", "pyramidToMax"])] } },
    // 284
    Simple { name: "ST_OfPieType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["pie", "bar"])] } },
    // 285
    Simple { name: "ST_AxPos", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["b", "l", "r", "t"])] } },
    // 286
    Simple { name: "ST_Crosses", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["autoZero", "max", "min"])] } },
    // 287
    Simple { name: "ST_CrossBetween", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["between", "midCat"])] } },
    // 288
    Simple { name: "ST_TickMark", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["cross", "in", "none", "out"])] } },
    // 289
    Simple { name: "ST_TickLblPos", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["high", "low", "nextTo", "none"])] } },
    // 290
    Simple { name: "ST_Skip", form: SimpleForm::Restriction { base: 16, facets: &[Facet::MinInclusive(Limit::Integer(1))] } },
    // 291
    Simple { name: "ST_TimeUnit", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["days", "months", "years"])] } },
    // 292
    Simple { name: "ST_AxisUnit", form: SimpleForm::Restriction { base: 20, facets: &[Facet::MinExclusive(Limit::Integer(0))] } },
    // 293
    Simple { name: "ST_BuiltInUnit", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["hundreds", "thousands", "tenThousands", "hundredThousands", "millions", "tenMillions", "hundredMillions", "billions", "trillions"])] } },
    // 294
    Simple { name: "ST_PictureFormat", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["stretch", "stack", "stackScale"])] } },
    // 295
    Simple { name: "ST_PictureStackUnit", form: SimpleForm::Restriction { base: 20, facets: &[Facet::MinExclusive(Limit::Integer(0))] } },
    // 296
    Simple { name: "ST_Orientation", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["maxMin", "minMax"])] } },
    // 297
    Simple { name: "ST_LogBase", form: SimpleForm::Restriction { base: 20, facets: &[Facet::MinInclusive(Limit::Integer(2)), Facet::MaxInclusive(Limit::Integer(1000))] } },
    // 298
    Simple { name: "ST_LblOffset", form: SimpleForm::Union(&[299, 300]) },
    // 299
    Simple { name: "ST_LblOffsetPercent", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["0*(([0-9])|([1-9][0-9])|([1-9][0-9][0-9])|1000)%"])] } },
    // 300
    Simple { name: "ST_LblOffsetUShort", form: SimpleForm::Restriction { base: 17, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(1000))] } },
    // 301
    Simple { name: "ST_LegendPos", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["b", "tr", "l", "r", "t"])] } },
    // 302
    Simple { name: "ST_DispBlanksAs", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["span", "gap", "zero"])] } },
    // 303
    Simple { name: "ST_Style", form: SimpleForm::Restriction { base: 18, facets: &[Facet::MinInclusive(Limit::Integer(1)), Facet::MaxInclusive(Limit::Integer(48))] } },
    // 304
    Simple { name: "ST_PageSetupOrientation", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["default", "portrait", "landscape"])] } },
    // 305
    Simple { name: "ST_MarkerCoordinate", form: SimpleForm::Restriction { base: 20, facets: &[Facet::MinInclusive(Limit::Decimal(0.0)), Facet::MaxInclusive(Limit::Decimal(1.0))] } },
    // 306
    Simple { name: "ST_ClrAppMethod", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["span", "cycle", "repeat"])] } },
    // 307
    Simple { name: "ST_HueDir", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["cw", "ccw"])] } },
    // 308
    Simple { name: "ST_PtType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["node", "asst", "doc", "pres", "parTrans", "sibTrans"])] } },
    // 309
    Simple { name: "ST_CxnType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["parOf", "presOf", "presParOf", "unknownRelationship"])] } },
    // 310
    Simple { name: "ST_LayoutShapeType", form: SimpleForm::Union(&[182, 371]) },
    // 311
    Simple { name: "ST_Index1", form: SimpleForm::Restriction { base: 16, facets: &[Facet::MinInclusive(Limit::Integer(1))] } },
    // 312
    Simple { name: "ST_ParameterVal", form: SimpleForm::Union(&[336, 337, 338, 339, 340, 341, 342, 343, 346, 347, 348, 349, 344, 345, 351, 352, 353, 354, 355, 356, 357, 358, 359, 360, 361, 362, 363, 364, 365, 366, 367, 12, 20, 7, 1, 350]) },
    // 313
    Simple { name: "ST_ModelId", form: SimpleForm::Union(&[12, 395]) },
    // 314
    Simple { name: "ST_PrSetCustVal", form: SimpleForm::Union(&[411, 12]) },
    // 315
    Simple { name: "ST_Direction", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["norm", "rev"])] } },
    // 316
    Simple { name: "ST_HierBranchStyle", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["l", "r", "hang", "std", "init"])] } },
    // 317
    Simple { name: "ST_AnimOneStr", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "one", "branch"])] } },
    // 318
    Simple { name: "ST_AnimLvlStr", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "lvl", "ctr"])] } },
    // 319
    Simple { name: "ST_NodeCount", form: SimpleForm::Restriction { base: 12, facets: &[Facet::MinInclusive(Limit::Integer(-1))] } },
    // 320
    Simple { name: "ST_ResizeHandlesStr", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["exact", "rel"])] } },
    // 321
    Simple { name: "ST_AlgorithmType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["composite", "conn", "cycle", "hierChild", "hierRoot", "pyra", "lin", "sp", "tx", "snake"])] } },
    // 322
    Simple { name: "ST_AxisType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["self", "ch", "des", "desOrSelf", "par", "ancst", "ancstOrSelf", "followSib", "precedSib", "follow", "preced", "root", "none"])] } },
    // 323
    Simple { name: "ST_AxisTypes", form: SimpleForm::List(322) },
    // 324
    Simple { name: "ST_BoolOperator", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "equ", "gte", "lte"])] } },
    // 325
    Simple { name: "ST_ChildOrderType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["b", "t"])] } },
    // 326
    Simple { name: "ST_ConstraintType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "alignOff", "begMarg", "bendDist", "begPad", "b", "bMarg", "bOff", "ctrX", "ctrXOff", "ctrY", "ctrYOff", "connDist", "diam", "endMarg", "endPad", "h", "hArH", "hOff", "l", "lMarg", "lOff", "r", "rMarg", "rOff", "primFontSz", "pyraAcctRatio", "secFontSz", "sibSp", "secSibSp", "sp", "stemThick", "t", "tMarg", "tOff", "userA", "userB", "userC", "userD", "userE", "userF", "userG", "userH", "userI", "userJ", "userK", "userL", "userM", "userN", "userO", "userP", "userQ", "userR", "userS", "userT", "userU", "userV", "userW", "userX", "userY", "userZ", "w", "wArH", "wOff"])] } },
    // 327
    Simple { name: "ST_ConstraintRelationship", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["self", "ch", "des"])] } },
    // 328
    Simple { name: "ST_ElementType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["all", "doc", "node", "norm", "nonNorm", "asst", "nonAsst", "parTrans", "pres", "sibTrans"])] } },
    // 329
    Simple { name: "ST_ElementTypes", form: SimpleForm::List(328) },
    // 330
    Simple { name: "ST_ParameterId", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["horzAlign", "vertAlign", "chDir", "chAlign", "secChAlign", "linDir", "secLinDir", "stElem", "bendPt", "connRout", "begSty", "endSty", "dim", "rotPath", "ctrShpMap", "nodeHorzAlign", "nodeVertAlign", "fallback", "txDir", "pyraAcctPos", "pyraAcctTxMar", "txBlDir", "txAnchorHorz", "txAnchorVert", "txAnchorHorzCh", "txAnchorVertCh", "parTxLTRAlign", "parTxRTLAlign", "shpTxLTRAlignCh", "shpTxRTLAlignCh", "autoTxRot", "grDir", "flowDir", "contDir", "bkpt", "off", "hierAlign", "bkPtFixedVal", "stBulletLvl", "stAng", "spanAng", "ar", "lnSpPar", "lnSpAfParP", "lnSpCh", "lnSpAfChP", "rtShortDist", "alignTx", "pyraLvlNode", "pyraAcctBkgdNode", "pyraAcctTxNode", "srcNode", "dstNode", "begPts", "endPts"])] } },
    // 331
    Simple { name: "ST_Ints", form: SimpleForm::List(12) },
    // 332
    Simple { name: "ST_UnsignedInts", form: SimpleForm::List(16) },
    // 333
    Simple { name: "ST_Booleans", form: SimpleForm::List(7) },
    // 334
    Simple { name: "ST_FunctionType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["cnt", "pos", "revPos", "posEven", "posOdd", "var", "depth", "maxDepth"])] } },
    // 335
    Simple { name: "ST_FunctionOperator", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["equ", "neq", "gt", "lt", "gte", "lte"])] } },
    // 336
    Simple { name: "ST_DiagramHorizontalAlignment", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["l", "ctr", "r", "none"])] } },
    // 337
    Simple { name: "ST_VerticalAlignment", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["t", "mid", "b", "none"])] } },
    // 338
    Simple { name: "ST_ChildDirection", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["horz", "vert"])] } },
    // 339
    Simple { name: "ST_ChildAlignment", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["t", "b", "l", "r"])] } },
    // 340
    Simple { name: "ST_SecondaryChildAlignment", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "t", "b", "l", "r"])] } },
    // 341
    Simple { name: "ST_LinearDirection", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["fromL", "fromR", "fromT", "fromB"])] } },
    // 342
    Simple { name: "ST_SecondaryLinearDirection", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "fromL", "fromR", "fromT", "fromB"])] } },
    // 343
    Simple { name: "ST_StartingElement", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["node", "trans"])] } },
    // 344
    Simple { name: "ST_RotationPath", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "alongPath"])] } },
    // 345
    Simple { name: "ST_CenterShapeMapping", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "fNode"])] } },
    // 346
    Simple { name: "ST_BendPoint", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["beg", "def", "end"])] } },
    // 347
    Simple { name: "ST_ConnectorRouting", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["stra", "bend", "curve", "longCurve"])] } },
    // 348
    Simple { name: "ST_ArrowheadStyle", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["auto", "arr", "noArr"])] } },
    // 349
    Simple { name: "ST_ConnectorDimension", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["1D", "2D", "cust"])] } },
    // 350
    Simple { name: "ST_ConnectorPoint", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["auto", "bCtr", "ctr", "midL", "midR", "tCtr", "bL", "bR", "tL", "tR", "radial"])] } },
    // 351
    Simple { name: "ST_NodeHorizontalAlignment", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["l", "ctr", "r"])] } },
    // 352
    Simple { name: "ST_NodeVerticalAlignment", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["t", "mid", "b"])] } },
    // 353
    Simple { name: "ST_FallbackDimension", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["1D", "2D"])] } },
    // 354
    Simple { name: "ST_TextDirection", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["fromT", "fromB"])] } },
    // 355
    Simple { name: "ST_PyramidAccentPosition", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["bef", "aft"])] } },
    // 356
    Simple { name: "ST_PyramidAccentTextMargin", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["step", "stack"])] } },
    // 357
    Simple { name: "ST_TextBlockDirection", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["horz", "vert"])] } },
    // 358
    Simple { name: "ST_TextAnchorHorizontal", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "ctr"])] } },
    // 359
    Simple { name: "ST_TextAnchorVertical", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["t", "mid", "b"])] } },
    // 360
    Simple { name: "ST_DiagramTextAlignment", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["l", "ctr", "r"])] } },
    // 361
    Simple { name: "ST_AutoTextRotation", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "upr", "grav"])] } },
    // 362
    Simple { name: "ST_GrowDirection", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["tL", "tR", "bL", "bR"])] } },
    // 363
    Simple { name: "ST_FlowDirection", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["row", "col"])] } },
    // 364
    Simple { name: "ST_ContinueDirection", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["revDir", "sameDir"])] } },
    // 365
    Simple { name: "ST_Breakpoint", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["endCnv", "bal", "fixed"])] } },
    // 366
    Simple { name: "ST_Offset", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["ctr", "off"])] } },
    // 367
    Simple { name: "ST_HierarchyAlignment", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["tL", "tR", "tCtrCh", "tCtrDes", "bL", "bR", "bCtrCh", "bCtrDes", "lT", "lB", "lCtrCh", "lCtrDes", "rT", "rB", "rCtrCh", "rCtrDes"])] } },
    // 368
    Simple { name: "ST_FunctionValue", form: SimpleForm::Union(&[12, 7, 315, 316, 317, 318, 320]) },
    // 369
    Simple { name: "ST_VariableType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "orgChart", "chMax", "chPref", "bulEnabled", "dir", "hierBranch", "animOne", "animLvl", "resizeHandles"])] } },
    // 370
    Simple { name: "ST_FunctionArgument", form: SimpleForm::Union(&[369]) },
    // 371
    Simple { name: "ST_OutputShapeType", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Enumeration(&["none", "conn"])] } },
    // 372
    Simple { name: "ST_Integer255", form: SimpleForm::Restriction { base: 8, facets: &[Facet::MinInclusive(Limit::Integer(1)), Facet::MaxInclusive(Limit::Integer(255))] } },
    // 373
    Simple { name: "ST_Integer2", form: SimpleForm::Restriction { base: 8, facets: &[Facet::MinInclusive(Limit::Integer(-2)), Facet::MaxInclusive(Limit::Integer(2))] } },
    // 374
    Simple { name: "ST_SpacingRule", form: SimpleForm::Restriction { base: 8, facets: &[Facet::MinInclusive(Limit::Integer(0)), Facet::MaxInclusive(Limit::Integer(4))] } },
    // 375
    Simple { name: "ST_UnSignedInteger", form: SimpleForm::Restriction { base: 16, facets: &[] } },
    // 376
    Simple { name: "ST_Char", form: SimpleForm::Restriction { base: 1, facets: &[Facet::MaxLength(1)] } },
    // 377
    Simple { name: "ST_Shp", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["centered", "match"])] } },
    // 378
    Simple { name: "ST_FType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["bar", "skw", "lin", "noBar"])] } },
    // 379
    Simple { name: "ST_LimLoc", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["undOvr", "subSup"])] } },
    // 380
    Simple { name: "ST_TopBot", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["top", "bot"])] } },
    // 381
    Simple { name: "ST_Script", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["roman", "script", "fraktur", "double-struck", "sans-serif", "monospace"])] } },
    // 382
    Simple { name: "ST_Style", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["p", "b", "i", "bi"])] } },
    // 383
    Simple { name: "ST_Jc", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["left", "right", "center", "centerGroup"])] } },
    // 384
    Simple { name: "ST_BreakBin", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["before", "after", "repeat"])] } },
    // 385
    Simple { name: "ST_BreakBinSub", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["--", "-+", "+-"])] } },
    // 386
    Simple { name: "ST_RelationshipId", form: SimpleForm::Restriction { base: 1, facets: &[] } },
    // 387
    Simple { name: "ST_Lang", form: SimpleForm::Restriction { base: 1, facets: &[] } },
    // 388
    Simple { name: "ST_HexColorRGB", form: SimpleForm::Restriction { base: 22, facets: &[Facet::Length(3)] } },
    // 389
    Simple { name: "ST_Panose", form: SimpleForm::Restriction { base: 22, facets: &[Facet::Length(10)] } },
    // 390
    Simple { name: "ST_CalendarType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["gregorian", "gregorianUs", "gregorianMeFrench", "gregorianArabic", "hijri", "hebrew", "taiwan", "japan", "thai", "korea", "saka", "gregorianXlitEnglish", "gregorianXlitFrench", "none"])] } },
    // 391
    Simple { name: "ST_AlgClass", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["hash", "custom"])] } },
    // 392
    Simple { name: "ST_CryptProv", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["rsaAES", "rsaFull", "custom"])] } },
    // 393
    Simple { name: "ST_AlgType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["typeAny", "custom"])] } },
    // 394
    Simple { name: "ST_ColorType", form: SimpleForm::Restriction { base: 1, facets: &[] } },
    // 395
    Simple { name: "ST_Guid", form: SimpleForm::Restriction { base: 2, facets: &[Facet::Pattern(&["\\{[0-9A-F]{8}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{12}\\}"])] } },
    // 396
    Simple { name: "ST_OnOff", form: SimpleForm::Union(&[7, 397]) },
    // 397
    Simple { name: "ST_OnOff1", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["on", "off"])] } },
    // 398
    Simple { name: "ST_String", form: SimpleForm::Restriction { base: 1, facets: &[] } },
    // 399
    Simple { name: "ST_XmlName", form: SimpleForm::Restriction { base: 3, facets: &[Facet::MinLength(1), Facet::MaxLength(255)] } },
    // 400
    Simple { name: "ST_TrueFalse", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["t", "f", "true", "false"])] } },
    // 401
    Simple { name: "ST_TrueFalseBlank", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["t", "f", "true", "false", "", "True", "False"])] } },
    // 402
    Simple { name: "ST_UnsignedDecimalNumber", form: SimpleForm::Restriction { base: 15, facets: &[] } },
    // 403
    Simple { name: "ST_TwipsMeasure", form: SimpleForm::Union(&[402, 410]) },
    // 404
    Simple { name: "ST_VerticalAlignRun", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["baseline", "superscript", "subscript"])] } },
    // 405
    Simple { name: "ST_Xstring", form: SimpleForm::Restriction { base: 1, facets: &[] } },
    // 406
    Simple { name: "ST_XAlign", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["left", "center", "right", "inside", "outside"])] } },
    // 407
    Simple { name: "ST_YAlign", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["inline", "top", "center", "bottom", "inside", "outside"])] } },
    // 408
    Simple { name: "ST_ConformanceClass", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["strict", "transitional"])] } },
    // 409
    Simple { name: "ST_UniversalMeasure", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["-?[0-9]+(\\.[0-9]+)?(mm|cm|in|pt|pc|pi)"])] } },
    // 410
    Simple { name: "ST_PositiveUniversalMeasure", form: SimpleForm::Restriction { base: 409, facets: &[Facet::Pattern(&["[0-9]+(\\.[0-9]+)?(mm|cm|in|pt|pc|pi)"])] } },
    // 411
    Simple { name: "ST_Percentage", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["-?[0-9]+(\\.[0-9]+)?%"])] } },
    // 412
    Simple { name: "ST_FixedPercentage", form: SimpleForm::Restriction { base: 411, facets: &[Facet::Pattern(&["-?((100)|([0-9][0-9]?))(\\.[0-9][0-9]?)?%"])] } },
    // 413
    Simple { name: "ST_PositivePercentage", form: SimpleForm::Restriction { base: 411, facets: &[Facet::Pattern(&["[0-9]+(\\.[0-9]+)?%"])] } },
    // 414
    Simple { name: "ST_PositiveFixedPercentage", form: SimpleForm::Restriction { base: 411, facets: &[Facet::Pattern(&["((100)|([0-9][0-9]?))(\\.[0-9][0-9]?)?%"])] } },
    // 415
    Simple { name: "ST_VectorBaseType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["variant", "i1", "i2", "i4", "i8", "ui1", "ui2", "ui4", "ui8", "r4", "r8", "lpstr", "lpwstr", "bstr", "date", "filetime", "bool", "cy", "error", "clsid"])] } },
    // 416
    Simple { name: "ST_ArrayBaseType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["variant", "i1", "i2", "i4", "int", "ui1", "ui2", "ui4", "uint", "r4", "r8", "decimal", "bstr", "date", "bool", "cy", "error"])] } },
    // 417
    Simple { name: "ST_Cy", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["\\s*[0-9]*\\.[0-9]{4}\\s*"])] } },
    // 418
    Simple { name: "ST_Error", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["\\s*0x[0-9A-Za-z]{8}\\s*"])] } },
    // 419
    Simple { name: "ST_SourceType", form: SimpleForm::Restriction { base: 398, facets: &[Facet::Enumeration(&["ArticleInAPeriodical", "Book", "BookSection", "JournalArticle", "ConferenceProceedings", "Report", "SoundRecording", "Performance", "Art", "DocumentFromInternetSite", "InternetSite", "Film", "Interview", "Patent", "ElectronicSource", "Case", "Misc"])] } },
    // 420
    Simple { name: "ST_Relation", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["ge", "le", "gt", "lt", "eq"])] } },
    // 421
    Simple { name: "ST_Ext", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["view", "edit", "backwardCompatible"])] } },
    // 422
    Simple { name: "ST_FillType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["solid", "gradient", "gradientRadial", "tile", "pattern", "frame"])] } },
    // 423
    Simple { name: "ST_FillMethod", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "linear", "sigma", "any", "linear sigma"])] } },
    // 424
    Simple { name: "ST_ShadowType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["single", "double", "emboss", "perspective"])] } },
    // 425
    Simple { name: "ST_StrokeLineStyle", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["single", "thinThin", "thinThick", "thickThin", "thickBetweenThin"])] } },
    // 426
    Simple { name: "ST_StrokeJoinStyle", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["round", "bevel", "miter"])] } },
    // 427
    Simple { name: "ST_StrokeEndCap", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["flat", "square", "round"])] } },
    // 428
    Simple { name: "ST_StrokeArrowLength", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["short", "medium", "long"])] } },
    // 429
    Simple { name: "ST_StrokeArrowWidth", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["narrow", "medium", "wide"])] } },
    // 430
    Simple { name: "ST_StrokeArrowType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "block", "classic", "oval", "diamond", "open"])] } },
    // 431
    Simple { name: "ST_ImageAspect", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["ignore", "atMost", "atLeast"])] } },
    // 432
    Simple { name: "ST_EditAs", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["canvas", "orgchart", "radial", "cycle", "stacked", "venn", "bullseye"])] } },
    // 433
    Simple { name: "ST_AlternateMathContentType", form: SimpleForm::Restriction { base: 1, facets: &[] } },
    // 434
    Simple { name: "ST_RType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["arc", "callout", "connector", "align"])] } },
    // 435
    Simple { name: "ST_How", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["top", "middle", "bottom", "left", "center", "right"])] } },
    // 436
    Simple { name: "ST_BWMode", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["color", "auto", "grayScale", "lightGrayscale", "inverseGray", "grayOutline", "highContrast", "black", "white", "hide", "undrawn", "blackTextAndLines"])] } },
    // 437
    Simple { name: "ST_ScreenSize", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["544,376", "640,480", "720,512", "800,600", "1024,768", "1152,862"])] } },
    // 438
    Simple { name: "ST_InsetMode", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["auto", "custom"])] } },
    // 439
    Simple { name: "ST_ColorMode", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["auto", "custom"])] } },
    // 440
    Simple { name: "ST_ContentType", form: SimpleForm::Restriction { base: 1, facets: &[] } },
    // 441
    Simple { name: "ST_DiagramLayout", form: SimpleForm::Restriction { base: 8, facets: &[Facet::Enumeration(&["0", "1", "2", "3"])] } },
    // 442
    Simple { name: "ST_ExtrusionType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["perspective", "parallel"])] } },
    // 443
    Simple { name: "ST_ExtrusionRender", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["solid", "wireFrame", "boundingCube"])] } },
    // 444
    Simple { name: "ST_ExtrusionPlane", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["XY", "ZX", "YZ"])] } },
    // 445
    Simple { name: "ST_Angle", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["any", "30", "45", "60", "90", "auto"])] } },
    // 446
    Simple { name: "ST_CalloutDrop", form: SimpleForm::Restriction { base: 1, facets: &[] } },
    // 447
    Simple { name: "ST_CalloutPlacement", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["top", "center", "bottom", "user"])] } },
    // 448
    Simple { name: "ST_ConnectorType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "straight", "elbow", "curved"])] } },
    // 449
    Simple { name: "ST_HrAlign", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["left", "right", "center"])] } },
    // 450
    Simple { name: "ST_ConnectType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "rect", "segments", "custom"])] } },
    // 451
    Simple { name: "ST_OLELinkType", form: SimpleForm::Restriction { base: 1, facets: &[] } },
    // 452
    Simple { name: "ST_OLEType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["Embed", "Link"])] } },
    // 453
    Simple { name: "ST_OLEDrawAspect", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["Content", "Icon"])] } },
    // 454
    Simple { name: "ST_OLEUpdateMode", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["Always", "OnCall"])] } },
    // 455
    Simple { name: "ST_FillType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["gradientCenter", "solid", "pattern", "tile", "frame", "gradientUnscaled", "gradientRadial", "gradient", "background"])] } },
    // 456
    Simple { name: "ST_BorderType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["none", "single", "thick", "double", "hairline", "dot", "dash", "dotDash", "dashDotDot", "triple", "thinThickSmall", "thickThinSmall", "thickBetweenThinSmall", "thinThick", "thickThin", "thickBetweenThin", "thinThickLarge", "thickThinLarge", "thickBetweenThinLarge", "wave", "doubleWave", "dashedSmall", "dashDotStroked", "threeDEmboss", "threeDEngrave", "HTMLOutset", "HTMLInset"])] } },
    // 457
    Simple { name: "ST_BorderShadow", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["t", "true", "f", "false"])] } },
    // 458
    Simple { name: "ST_WrapType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["topAndBottom", "square", "none", "tight", "through"])] } },
    // 459
    Simple { name: "ST_WrapSide", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["both", "left", "right", "largest"])] } },
    // 460
    Simple { name: "ST_HorizontalAnchor", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["margin", "page", "text", "char"])] } },
    // 461
    Simple { name: "ST_VerticalAnchor", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["margin", "page", "text", "line"])] } },
    // 462
    Simple { name: "ST_CF", form: SimpleForm::Restriction { base: 1, facets: &[] } },
    // 463
    Simple { name: "ST_ObjectType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["Button", "Checkbox", "Dialog", "Drop", "Edit", "GBox", "Label", "LineA", "List", "Movie", "Note", "Pict", "Radio", "RectA", "Scroll", "Spin", "Shape", "Group", "Rect"])] } },
    // 464
    Simple { name: "ST_ContentType", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["(((([\\p{IsBasicLatin}-[\\p{Cc}\u{7f}\\(\\)<>@,;:\\\\\"/\\[\\]\\?=\\{\\}\\s\\t]])+))/((([\\p{IsBasicLatin}-[\\p{Cc}\u{7f}\\(\\)<>@,;:\\\\\"/\\[\\]\\?=\\{\\}\\s\\t]])+))((\\s+)*;(\\s+)*(((([\\p{IsBasicLatin}-[\\p{Cc}\u{7f}\\(\\)<>@,;:\\\\\"/\\[\\]\\?=\\{\\}\\s\\t]])+))=((([\\p{IsBasicLatin}-[\\p{Cc}\u{7f}\\(\\)<>@,;:\\\\\"/\\[\\]\\?=\\{\\}\\s\\t]])+)|(\"(([\\p{IsLatin-1Supplement}\\p{IsBasicLatin}-[\\p{Cc}\u{7f}\"\\n\\r]]|(\\s+))|(\\\\[\\p{IsBasicLatin}]))*\"))))*)"])] } },
    // 465
    Simple { name: "ST_Extension", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Pattern(&["([!$&'\\(\\)\\*\\+,:=]|(%[0-9a-fA-F][0-9a-fA-F])|[:@]|[a-zA-Z0-9\\-_~])+"])] } },
    // 466
    Simple { name: "ST_TargetMode", form: SimpleForm::Restriction { base: 1, facets: &[Facet::Enumeration(&["External", "Internal"])] } },
];
