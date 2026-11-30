//! The highlight boxes of a text range, and the caret at a place, on the pages whose text map
//! the viewer has.

use f_office::TextStory;

use super::hit::cluster_graphemes;
use super::{Cluster, Line, PageBox, StoryOffset, TextRange, Texts};

/// How close two selected stretches of a line may lie, in points, to make one box.
const JOIN: f64 = 0.01;

/// The width of the box of a selected line without a cluster, such as an empty paragraph's, as
/// a share of its height: about the width of a space.
const EMPTY_LINE_WIDTH: f64 = 0.25;

impl Texts {
    /// The boxes of `range` on the pages that `pages` keeps and whose text map the viewer has,
    /// in the order of the pages and of their lines: for each line that it meets, the edges of
    /// its selected clusters, joined into as few boxes as possible, as tall as the line box; on
    /// a turned line, the boxes as its frame turns onto the page.
    pub(crate) fn boxes(&self, range: TextRange, pages: impl Fn(usize) -> bool) -> Vec<PageBox> {
        if range.is_empty() {
            return Vec::new();
        }
        let mut boxes = Vec::new();
        for (page, lines) in self.given_pages().filter(|&(page, _)| pages(page)) {
            for line in lines.iter().filter(|line| line.story == range.story) {
                boxes.extend(
                    self.line_boxes(line, range)
                        .into_iter()
                        .map(|stretch| line.page_box(page, stretch)),
                );
            }
        }
        boxes
    }

    /// The caret at `offset` of `story` on the pages that `pages` keeps and whose text map the
    /// viewer has: a box of no width at the offset's edge, as tall as its line box. At a wrap,
    /// where one line ends and the next starts at the offset, it lies at the end of the line
    /// before when `at_end` is set and else at the start of the next. On a line without a
    /// cluster it lies at the line's left edge. On a turned line it turns with the line's frame,
    /// so that a line that runs up or down the page gives a box of no height across the line.
    /// None when no such line holds the offset.
    pub(crate) fn caret(
        &self,
        story: TextStory,
        offset: StoryOffset,
        at_end: bool,
        pages: impl Fn(usize) -> bool,
    ) -> Option<PageBox> {
        let holds = |line: &&Line| {
            line.story == story
                && line.paragraph == offset.paragraph
                && line.start <= offset.offset
                && offset.offset <= line.text_end()
        };
        let mut found = self
            .given_pages()
            .filter(|&(page, _)| pages(page))
            .flat_map(|(page, lines)| lines.iter().filter(holds).map(move |line| (page, line)));
        let first = found.next()?;
        let (page, line) = match found.next() {
            Some(second) if at_end == (first.1.text_end() != offset.offset) => second,
            _ => first,
        };
        let x = self.edge(line, offset.offset, at_end);
        Some(line.page_box(page, (x, x)))
    }

    /// The edge of `line` at `offset`: in the cluster that ends there when `at_end` is set and
    /// one does, else in the cluster that holds it; before its first cluster, that cluster's
    /// start, and after its last, that cluster's end.
    fn edge(&self, line: &Line, offset: u32, at_end: bool) -> f64 {
        let text = self.paragraph_text(line.story, line.paragraph);
        let holds = |cluster: &&Cluster| cluster.start <= offset && offset <= cluster.end;
        let ending = line
            .clusters
            .iter()
            .filter(holds)
            .find(|cluster| at_end && cluster.end == offset);
        let cluster = ending
            .or_else(|| {
                line.clusters
                    .iter()
                    .find(|cluster| cluster.start <= offset && offset < cluster.end)
            })
            .or_else(|| line.clusters.iter().find(holds));
        if let Some(cluster) = cluster {
            return selected_edges(cluster, &cluster_graphemes(text, cluster), offset, offset).0;
        }
        let (left, right) = line.span();
        let first = line.clusters.first().map_or(0, |cluster| cluster.start);
        if offset <= first { left } else { right }
    }

    /// The left and right edges of the selected stretches of `line` in `range`, or one narrow
    /// box at the left edge of a line without a cluster that it covers.
    fn line_boxes(&self, line: &Line, range: TextRange) -> Vec<(f64, f64)> {
        let at = |offset| StoryOffset {
            paragraph: line.paragraph,
            offset,
        };
        if range.end <= at(line.start) || range.start >= at(line.end) {
            return Vec::new();
        }
        let from = if range.start.paragraph == line.paragraph {
            range.start.offset
        } else {
            0
        };
        let to = if range.end.paragraph == line.paragraph {
            range.end.offset
        } else {
            u32::MAX
        };
        if line.clusters.is_empty() {
            return vec![(
                line.left,
                line.left + EMPTY_LINE_WIDTH * (line.bottom - line.top),
            )];
        }
        let text = self.paragraph_text(line.story, line.paragraph);
        let stretches = line
            .clusters
            .iter()
            .filter(|cluster| cluster.start < to && cluster.end > from)
            .map(|cluster| selected_edges(cluster, &cluster_graphemes(text, cluster), from, to))
            .collect();
        join(stretches)
    }
}

/// The left and right edge of the part of `cluster` from `from` to `to`, whose grapheme
/// boundaries are `bounds`: a cluster of several grapheme clusters divides its width evenly
/// between them.
fn selected_edges(cluster: &Cluster, bounds: &[u32], from: u32, to: u32) -> (f64, f64) {
    let count = bounds.len().saturating_sub(1).max(1);
    let index = |offset: u32| {
        bounds
            .iter()
            .position(|&bound| bound >= offset)
            .unwrap_or(count)
            .min(count)
    };
    let (first, last) = (index(from.max(cluster.start)), index(to.min(cluster.end)));
    let width = cluster.right - cluster.left;
    let x = |index: usize| {
        let share = fraction(index, count);
        if cluster.right_to_left {
            cluster.right - width * share
        } else {
            cluster.left + width * share
        }
    };
    let (a, b) = (x(first), x(last));
    (a.min(b), a.max(b))
}

/// `index` parts of `count` as a fraction.
fn fraction(index: usize, count: usize) -> f64 {
    let index = u32::try_from(index).unwrap_or(u32::MAX);
    let count = u32::try_from(count).unwrap_or(u32::MAX).max(1);
    f64::from(index) / f64::from(count)
}

/// `stretches` joined where they meet or overlap, from the left.
fn join(mut stretches: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    stretches.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut joined: Vec<(f64, f64)> = Vec::new();
    for (left, right) in stretches {
        match joined.last_mut() {
            Some(last) if left <= last.1 + JOIN => last.1 = last.1.max(right),
            _ => joined.push((left, right)),
        }
    }
    joined
}
