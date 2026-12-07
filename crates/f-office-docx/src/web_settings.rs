//! The HTML divs of the web settings part (`w:divs` of `w:webSettings`, ECMA-376 Part 1,
//! 17.15.2), which a document that was a web page keeps: blocks of paragraphs, one inside
//! another, with margins and borders that Word adds to the paragraphs that name them
//! (`w:divId`, 17.3.1.10).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use f_office_opc::Package;
use f_office_units::Length;
use f_office_xml::NodeId;

use crate::body::ParagraphIds;
use crate::ns::W;
use crate::numbers;
use crate::parts::{self, Role};
use crate::reader::PartReader;
use crate::reader::settings::ReaderSettings;
use crate::{Error, Warnings};

/// The sides of a div's borders (`w:divBdr`, 17.15.2.7).
const SIDES: [&str; 4] = ["top", "left", "bottom", "right"];

/// One HTML div entry (`w:div`) in `word/webSettings.xml`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct DivBox {
    parent: Option<i64>,
    left: Length,
    right: Length,
    top: Length,
    bottom: Length,
    has_border: bool,
}

/// Result of parsing `word/webSettings.xml` into its div table and warnings.
pub(crate) type DivRead = Result<(BTreeMap<i64, DivBox>, Warnings), Error>;

/// The HTML divs of a document (`w:divs` of `word/webSettings.xml`). Word adds a div's horizontal
/// margins (`w:marLeft`, `w:marRight`) and those of its enclosing divs to each paragraph that
/// names it, collapses entered `w:marTop` / exited `w:marBottom` with paragraph spacing at div
/// boundaries, and draws `w:divBdr` borders around the div; F-Office applies the margins and warns
/// on each paragraph of a div with borders.
///
/// The divs are read from the web settings part on the first question about a div, as the
/// package reads a relationships part on its first use. Few paragraphs name a div, and a
/// document saved from HTML can carry a large `webSettings.xml` part that no paragraph references,
/// so parsing it lazily avoids unnecessary work.
#[derive(Debug, Default)]
pub struct HtmlDivs<'p> {
    /// The package and the name of its web settings part, when it has one, with the
    /// document's source of paragraph IDs and its reader's settings, which every part reader
    /// takes.
    part: Option<(&'p Package, String, &'p ParagraphIds, ReaderSettings)>,
    /// The parsed divs indexed by `w:id`, with the warnings of the part's values, once a
    /// question has read the part.
    read: OnceLock<DivRead>,
}

/// Cached result of lazily reading `webSettings.xml`, preserved across incremental steps.
pub(crate) type HtmlDivsCache = Option<DivRead>;

impl<'p> HtmlDivs<'p> {
    /// Rehydrates lazy web-settings state from a previously cached read result.
    pub(crate) fn from_cache(
        package: &'p Package,
        name: Option<String>,
        (ids, settings): (&'p ParagraphIds, ReaderSettings),
        cache: HtmlDivsCache,
    ) -> Self {
        let read = OnceLock::new();
        if let Some(value) = cache {
            let _ = read.set(value);
        }
        Self {
            part: name.map(|name| (package, name, ids, settings)),
            read,
        }
    }

    /// Extracts the cached read result without dropping it.
    pub(crate) fn into_cache(self) -> HtmlDivsCache {
        self.read.into_inner()
    }

    /// No div, as in a document without a web settings part: the context of the layout's
    /// tests.
    #[cfg(test)]
    #[must_use]
    pub(crate) const fn none() -> Self {
        Self {
            part: None,
            read: OnceLock::new(),
        }
    }

    /// The divs of the web settings part `name` of `package`, which the first question reads
    /// with the document's source of paragraph IDs `ids` and its reader's settings `settings`.
    pub(crate) fn of_part(
        package: &'p Package,
        name: Option<String>,
        (ids, settings): (&'p ParagraphIds, ReaderSettings),
    ) -> Self {
        Self {
            part: name.map(|name| (package, name, ids, settings)),
            read: OnceLock::new(),
        }
    }

    /// The cumulative `(marLeft, marRight)` of div `id` and all enclosing `w:divsChild` ancestors.
    #[must_use]
    pub(crate) fn indents(&self, id: i64) -> (Length, Length) {
        let Ok((divs, _)) = self.read() else {
            return (Length::ZERO, Length::ZERO);
        };
        ancestors(divs, id)
            .into_iter()
            .fold((Length::ZERO, Length::ZERO), |(left, right), (_, div)| {
                (left + div.left, right + div.right)
            })
    }

    /// The collapsed `w:marTop` of all divs entered when moving from `prev` to `cur`.
    #[must_use]
    pub(crate) fn entered_top(&self, prev: Option<i64>, cur: i64) -> Length {
        if prev == Some(cur) {
            return Length::ZERO;
        }
        let Ok((divs, _)) = self.read() else {
            return Length::ZERO;
        };
        let prev_ancestors = prev.map_or_default(|id| ancestors(divs, id));
        ancestors(divs, cur)
            .into_iter()
            .filter(|&(id, _)| !prev_ancestors.iter().any(|&(seen, _)| seen == id))
            .map(|(_, div)| div.top.max(Length::ZERO))
            .max()
            .unwrap_or(Length::ZERO)
    }

    /// The collapsed `w:marBottom` of all divs exited when moving from `cur` to `next`.
    #[must_use]
    pub(crate) fn exited_bottom(&self, cur: i64, next: Option<i64>) -> Length {
        if next == Some(cur) {
            return Length::ZERO;
        }
        let Ok((divs, _)) = self.read() else {
            return Length::ZERO;
        };
        let next_ancestors = next.map_or_default(|id| ancestors(divs, id));
        ancestors(divs, cur)
            .into_iter()
            .filter(|&(id, _)| !next_ancestors.iter().any(|&(seen, _)| seen == id))
            .map(|(_, div)| div.bottom.max(Length::ZERO))
            .max()
            .unwrap_or(Length::ZERO)
    }

    /// Whether the div `id`, or a div around it, has a border line (`w:divBdr`).
    #[must_use]
    pub(crate) fn has_border(&self, id: i64) -> bool {
        self.read()
            .as_ref()
            .is_ok_and(|(divs, _)| ancestors(divs, id).iter().any(|(_, div)| div.has_border))
    }

    /// The parsed divs, read on the first call.
    fn read(&self) -> &DivRead {
        self.read.get_or_init(|| {
            let mut warnings = Warnings::new();
            let Some((package, name, ids, settings)) = &self.part else {
                return Ok((BTreeMap::new(), warnings));
            };
            let role = (Role::WebSettings, Some(name.clone()));
            let mut reading = parts::Reading {
                warnings: &mut warnings,
                ids,
                settings: *settings,
                notes: None,
                colors: f_office_drawingml::color::SchemeColors::default(),
                styles: None,
                small_frac: crate::props::SmallFractions::Off,
            };
            parts::read(package, role, &mut reading, read_divs).map(|divs| (divs, warnings))
        })
    }

    /// The warnings of the web settings part, when a question read it, and none otherwise.
    ///
    /// # Errors
    ///
    /// When a question read the part and it did not read, as for any part whose role stops
    /// the document.
    pub(crate) fn finish(self) -> Result<Warnings, Error> {
        self.read.into_inner().map_or_else(
            || Ok(Warnings::new()),
            |read| read.map(|(_, warnings)| warnings),
        )
    }
}

/// Walks the ancestor chain of `start` (`start`, its parent, ...), stopping on missing IDs or
/// duplicate-ID cycles.
fn ancestors(divs: &BTreeMap<i64, DivBox>, start: i64) -> Vec<(i64, DivBox)> {
    let mut chain = Vec::new();
    let mut current = Some(start);
    while let Some(id) = current {
        if chain.iter().any(|&(seen, _)| seen == id) {
            break;
        }
        let Some(&div) = divs.get(&id) else {
            break;
        };
        chain.push((id, div));
        current = div.parent;
    }
    chain
}

/// Reads all `w:div` elements under `w:webSettings/w:divs` (and nested `w:divsChild` lists)
/// iteratively using a stack so deeply nested divs take no call-stack depth.
fn read_divs(reader: &mut PartReader, root: NodeId) -> BTreeMap<i64, DivBox> {
    let doc = reader.doc;
    let mut divs = BTreeMap::new();
    let mut lists: Vec<(NodeId, Option<i64>)> = doc
        .child(root, W, "divs")
        .map(|list| (list, None))
        .into_iter()
        .collect();
    while let Some((list, parent)) = lists.pop() {
        for div in doc
            .child_elements(list)
            .filter(|&div| doc.is(div, W, "div"))
        {
            let box_ = read_div(reader, div, parent);
            let id = reader.number(div, "id", numbers::ANY);
            if let Some(id) = id {
                divs.insert(id, box_);
            }
            if let Some(inner) = doc.child(div, W, "divsChild") {
                lists.push((inner, id.or(parent)));
            }
        }
    }
    divs
}

/// Reads the margins and border presence of a single `w:div` element.
fn read_div(reader: &mut PartReader, div: NodeId, parent: Option<i64>) -> DivBox {
    let doc = reader.doc;
    let margin = |reader: &mut PartReader, name: &str| {
        doc.child(div, W, name)
            .and_then(|node| reader.twips(node, "val"))
            .unwrap_or(Length::ZERO)
    };
    let left = margin(reader, "marLeft");
    let right = margin(reader, "marRight");
    let top = margin(reader, "marTop");
    let bottom = margin(reader, "marBottom");
    let has_border = doc.child(div, W, "divBdr").is_some_and(|borders| {
        SIDES.iter().any(|&name| {
            doc.child(borders, W, name)
                .and_then(|side| crate::props::read_border(reader, side))
                .is_some()
        })
    });
    DivBox {
        parent,
        left,
        right,
        top,
        bottom,
        has_border,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use f_office_units::Length;
    use f_office_xml::{Document, Limits};

    use super::{DivBox, HtmlDivs, read_divs};
    use crate::ns::W;
    use crate::reader::PartReader;

    fn parse(inner: &str) -> HtmlDivs<'static> {
        let xml =
            format!(r#"<w:webSettings xmlns:w="{W}"><w:divs>{inner}</w:divs></w:webSettings>"#);
        let doc = Document::parse(xml.as_bytes(), &Limits::default()).unwrap();
        let mut reader = PartReader::new(&doc);
        let divs: BTreeMap<i64, DivBox> = read_divs(&mut reader, doc.root().unwrap());
        let html = HtmlDivs::none();
        let _ = html.read.set(Ok((divs, crate::Warnings::new())));
        html
    }

    #[test]
    fn nested_divs_accumulate_indents_and_collapse_vertical_margins() {
        let divs = parse(concat!(
            r#"<w:div w:id="1"><w:marLeft w:val="240"/><w:marRight w:val="120"/>"#,
            r#"<w:marTop w:val="200"/><w:marBottom w:val="180"/>"#,
            r#"<w:divsChild><w:div w:id="2"><w:marLeft w:val="360"/><w:marTop w:val="160"/>"#,
            r#"<w:marBottom w:val="220"/></w:div></w:divsChild></w:div>"#,
        ));
        let twips = |n| Length::from_twips(n).unwrap();
        assert_eq!(divs.indents(2), (twips(600), twips(120)));
        assert_eq!(
            (
                divs.entered_top(None, 2),
                divs.entered_top(Some(1), 2),
                divs.entered_top(Some(2), 2),
            ),
            (twips(200), twips(160), Length::ZERO)
        );
        assert_eq!(
            (
                divs.exited_bottom(2, None),
                divs.exited_bottom(2, Some(1)),
                divs.exited_bottom(1, Some(2)),
            ),
            (twips(220), twips(220), Length::ZERO)
        );
    }

    #[test]
    fn div_borders_propagate_to_inner_divs() {
        let divs = parse(concat!(
            r#"<w:div w:id="1"><w:marLeft w:val="240"/>"#,
            r#"<w:divBdr><w:top w:val="none" w:sz="0" w:space="0" w:color="auto"/></w:divBdr></w:div>"#,
            r#"<w:div w:id="3"><w:divBdr><w:left w:val="single" w:sz="4" w:space="0" w:color="auto"/></w:divBdr>"#,
            r#"<w:divsChild><w:div w:id="4"/></w:divsChild></w:div>"#,
        ));
        assert_eq!(
            (divs.has_border(1), divs.has_border(3), divs.has_border(4)),
            (false, true, true)
        );
    }

    #[test]
    fn no_web_settings_part_gives_zero_margins_no_border_and_no_warning() {
        let none = HtmlDivs::none();
        assert_eq!(none.indents(1), (Length::ZERO, Length::ZERO));
        assert_eq!(none.entered_top(None, 1), Length::ZERO);
        assert_eq!(none.exited_bottom(1, None), Length::ZERO);
        assert!(!none.has_border(1));
        assert!(none.finish().unwrap().is_empty());
        assert_eq!(parse("").indents(1), (Length::ZERO, Length::ZERO));
    }
}
