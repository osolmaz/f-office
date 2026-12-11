//! The pages of the commands: the range of `--pages` checked against a document, and the pages
//! that changed between two layouts, which `foffice edit` and `foffice diff` print.

use std::ops::RangeInclusive;

use f_office::Page;

use crate::args::PageRange;
use crate::failure::{Choice, ErrorKind, Failure, Piece, text};

/// Points in an inch, for the boxes of the pages in points that replies give.
pub(crate) const POINTS_PER_INCH: f64 = 72.0;

/// The pages of `pages`, from 1, or every page of a document of `count` pages.
///
/// # Errors
///
/// When the last page of `pages` lies past `count`.
pub(crate) fn page_span(
    pages: Option<PageRange>,
    count: usize,
) -> Result<RangeInclusive<usize>, Failure> {
    let Some(pages) = pages else {
        return Ok(1..=count);
    };
    let (first, last) = (pages.first().get(), pages.last().get());
    if last > count {
        return Err(out_of_range(last, count));
    }
    Ok(first..=last)
}

/// The failure of the page `page` past the last page of a document of `count` pages.
pub(crate) fn out_of_range(page: usize, count: usize) -> Failure {
    Failure::of(
        ErrorKind::PageOutOfRange,
        vec![
            text(format!(
                "page {page} is past the last page: the document has {count} pages, so "
            )),
            Piece::Choice(Choice::Pages),
            text(format!(" takes pages from 1 to {count}")),
        ],
    )
}

/// The pages that differ between two layouts, each from 1 and paired by number: those that both
/// have and whose display lists differ, and those past the end of the shorter one.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct PageChanges {
    /// The pages that both layouts have and whose display lists differ.
    pub(crate) changed: Vec<usize>,
    /// The pages of the second layout past the last page of the first.
    pub(crate) added: Vec<usize>,
    /// The pages of the first layout past the last page of the second.
    pub(crate) removed: Vec<usize>,
}

impl PageChanges {
    /// The changes from the pages `before` to the pages `after`.
    pub(crate) fn between(before: &[Page], after: &[Page]) -> Self {
        let changed = before
            .iter()
            .zip(after)
            .enumerate()
            .filter(|(_, (old, new))| old != new)
            .map(|(index, _)| index + 1)
            .collect();
        let numbers =
            |pages: &[Page], from: usize| (from + 1..=pages.len()).collect::<Vec<usize>>();
        Self {
            changed,
            added: numbers(after, before.len()),
            removed: numbers(before, after.len()),
        }
    }

    /// The changes of the pages of `span` only.
    pub(crate) fn within(self, span: &RangeInclusive<usize>) -> Self {
        let keep = |pages: Vec<usize>| -> Vec<usize> {
            pages
                .into_iter()
                .filter(|page| span.contains(page))
                .collect()
        };
        Self {
            changed: keep(self.changed),
            added: keep(self.added),
            removed: keep(self.removed),
        }
    }

    /// The first and the last page of the second layout that changed or was added, if any.
    pub(crate) fn span(&self) -> Option<(usize, usize)> {
        let pages = self.changed.iter().chain(&self.added);
        Some((*pages.clone().min()?, *pages.max()?))
    }
}
