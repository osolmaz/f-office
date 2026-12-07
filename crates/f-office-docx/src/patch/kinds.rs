//! The kinds of parts that a patch adds as a whole, each with its content type and the end of
//! its relationship type: an XML part by its root element, a binary part by its first bytes
//! (ECMA-376 Part 1, 11 and 15.2; the image formats by their signatures).

use f_office_paint::ImageFormat;
use f_office_xml::Document;

use crate::ns::{A, W};

/// A kind of part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Kind {
    /// The content type.
    pub(super) content_type: &'static str,
    /// The relationship type after the base of the package's types, such as `header`.
    pub(super) relationship: &'static str,
    /// Whether a binary part, whose content type a default for its extension may give.
    pub(super) binary: bool,
}

/// An XML kind: the root element's namespace and local name, the content type and the end of
/// the relationship type.
const XML_KINDS: [(&str, &str, &str, &str); 11] = [
    (
        W,
        "hdr",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.header+xml",
        "header",
    ),
    (
        W,
        "ftr",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml",
        "footer",
    ),
    (
        W,
        "footnotes",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.footnotes+xml",
        "footnotes",
    ),
    (
        W,
        "endnotes",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.endnotes+xml",
        "endnotes",
    ),
    (
        W,
        "comments",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml",
        "comments",
    ),
    (
        W,
        "numbering",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml",
        "numbering",
    ),
    (
        W,
        "styles",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml",
        "styles",
    ),
    (
        W,
        "settings",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml",
        "settings",
    ),
    (
        W,
        "fonts",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.fontTable+xml",
        "fontTable",
    ),
    (
        W,
        "webSettings",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.webSettings+xml",
        "webSettings",
    ),
    (
        A,
        "theme",
        "application/vnd.openxmlformats-officedocument.theme+xml",
        "theme",
    ),
];

/// The kind of the XML part `doc`, by its root element, if F-Office knows it.
pub(super) fn of_xml(doc: &Document) -> Option<Kind> {
    let root = doc.root().ok()?;
    XML_KINDS
        .iter()
        .find(|(namespace, local, _, _)| doc.is(root, namespace, local))
        .map(|(_, _, content_type, relationship)| Kind {
            content_type,
            relationship,
            binary: false,
        })
}

/// The kind of the binary part `data`, by its first bytes, if F-Office knows it: a picture.
pub(super) fn of_file(data: &[u8]) -> Option<Kind> {
    let content_type = match ImageFormat::detect(data) {
        ImageFormat::Png => "image/png",
        ImageFormat::Jpeg => "image/jpeg",
        ImageFormat::Gif => "image/gif",
        ImageFormat::Bmp => "image/bmp",
        ImageFormat::Tiff => "image/tiff",
        ImageFormat::Emf => "image/x-emf",
        ImageFormat::Wmf => "image/x-wmf",
        ImageFormat::Svg => "image/svg+xml",
        _ => return None,
    };
    Some(Kind {
        content_type,
        relationship: "image",
        binary: true,
    })
}
