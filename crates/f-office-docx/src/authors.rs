//! The authors of a document's tracked changes and comments, numbered in the order in which a
//! target meets them, and the colors of their markup (`AuthorColors` and `MoveMarks` in
//! `src/quirks.rs`).

use std::collections::{HashMap, HashSet};

use f_office_opc::{Package, Relationship};
use f_office_xml::{Document, NodeId};

use crate::ns::{self, R, W, W15};
use crate::parts::{PartTrees, Reading, part_tree};
use crate::reader::settings::ReaderSettings;

/// The authors of a document, each with its number from 0 in the order in which the target
/// meets them, and the author of each comment by the comment's ID (**Author order**).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct AuthorOrder {
    /// The number of each author.
    numbers: HashMap<String, usize>,
    /// The author of each comment, by the comment's `w:id`.
    comments: HashMap<String, String>,
}

impl AuthorOrder {
    /// Reads the authors of `package`, whose main document is the part `main` with the
    /// relationships `relationships`, in this order: each author that the people part names,
    /// in its order; the authors of the main document's tracked changes, in its order; those of
    /// the headers and footers that it names, in the order of its references to them; those of
    /// the comments part, the comments' authors with the authors of the changes in them; and
    /// those of the footnotes and of the endnotes. A part that does not read adds no author;
    /// its own reader warns of it. The trees of the parts that have a reader stay in `trees`, from
    /// which their readers take them; the people part, which no reader reads, is not kept.
    pub(crate) fn read(
        package: &Package,
        trees: &mut PartTrees,
        main: &str,
        relationships: &[Relationship],
    ) -> Self {
        let mut order = Self::default();
        let related = |suffix: &str| {
            Relationship::by_type(relationships, suffix).map(|rel| rel.target.as_str())
        };
        if let Some(Ok((doc, root))) =
            related(ns::REL_PEOPLE).and_then(|name| part_tree(package, name))
        {
            order.meet_people(&doc, root);
        }
        let stories = trees
            .tree(package, main)
            .map_or_else(Vec::new, |(doc, root)| order.meet_main(doc, *root));
        let mut seen = HashSet::new();
        for rel in stories
            .iter()
            .filter_map(|id| Relationship::by_id(relationships, id))
        {
            if seen.insert(rel.target.as_str())
                && let Some((doc, root)) = trees.tree(package, &rel.target)
            {
                walk(doc, *root, |node| order.meet_change(doc, node));
            }
        }
        if let Some(name) = related(ns::REL_COMMENTS)
            && let Some((doc, root)) = trees.tree(package, name)
        {
            order.meet_comments(doc, *root);
        }
        for name in [ns::REL_FOOTNOTES, ns::REL_ENDNOTES]
            .into_iter()
            .filter_map(related)
        {
            if let Some((doc, root)) = trees.tree(package, name) {
                walk(doc, *root, |node| order.meet_change(doc, node));
            }
        }
        order
    }

    /// Meets each author that the people part `doc`, of the root `root`, names, in its order.
    fn meet_people(&mut self, doc: &Document, root: NodeId) {
        for person in doc.child_elements(root) {
            if doc.is(person, W15, "person")
                && let Some(author) = doc.attribute(person, Some(W15), "author")
            {
                self.meet(author);
            }
        }
    }

    /// Meets the authors of the main document `doc`, of the root `root`, in its order, and
    /// gives the relationship IDs of its references to headers and footers, in its order.
    fn meet_main(&mut self, doc: &Document, root: NodeId) -> Vec<String> {
        let mut stories = Vec::new();
        walk(doc, root, |node| {
            if doc.is(node, W, "headerReference") || doc.is(node, W, "footerReference") {
                stories.extend(doc.attribute(node, Some(R), "id").map(str::to_owned));
            } else {
                self.meet_change(doc, node);
            }
        });
        stories
    }

    /// Meets the authors of the comments part `doc`, of the root `root`, in its order, and
    /// notes the author of each comment by its ID.
    fn meet_comments(&mut self, doc: &Document, root: NodeId) {
        walk(doc, root, |node| {
            if doc.is(node, W, "comment")
                && let (Some(id), Some(author)) = (
                    doc.attribute(node, Some(W), "id"),
                    doc.attribute(node, Some(W), "author"),
                )
            {
                self.comments.insert(id.to_owned(), author.to_owned());
            }
            self.meet_change(doc, node);
        });
    }

    /// Gives `author` the next number, unless it has one.
    fn meet(&mut self, author: &str) {
        if !self.numbers.contains_key(author) {
            let number = self.numbers.len();
            self.numbers.insert(author.to_owned(), number);
        }
    }

    /// Meets the author of the element `node` of `doc`, when it has one (`w:author`): a tracked
    /// change or a comment.
    fn meet_change(&mut self, doc: &Document, node: NodeId) {
        if let Some(author) = doc.attribute(node, Some(W), "author") {
            self.meet(author);
        }
    }

    /// The number of `author`, or for an author that no part names, the number after the last.
    pub(crate) fn number(&self, author: &str) -> usize {
        self.numbers
            .get(author)
            .copied()
            .unwrap_or(self.numbers.len())
    }
}

/// Calls `visit` on each element under `root` of `doc` and on `root`, in the order of the part.
fn walk(doc: &Document, root: NodeId, mut visit: impl FnMut(NodeId)) {
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        visit(node);
        stack.extend(
            doc.child_elements(node)
                .collect::<Vec<_>>()
                .into_iter()
                .rev(),
        );
    }
}

/// The colors of an author's markup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AuthorMarkup {
    /// The color of its tracked changes and of the lines of its deleted cells' balloons.
    pub(crate) text: [u8; 3],
    /// The line of its comments' balloons and the brackets of their highlights.
    pub(crate) line: [u8; 3],
    /// The fill of its comments' balloons and of their highlights.
    pub(crate) fill: [u8; 3],
}

/// What a tracked change of inline content does to the runs that it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InlineChange {
    /// An insertion (`w:ins`).
    Inserted,
    /// A deletion (`w:del`).
    Deleted,
    /// The text that a move took away (`w:moveFrom`).
    MovedAway,
    /// The text that a move put here (`w:moveTo`).
    MovedHere,
}

impl InlineChange {
    /// The change that an element of the local name `local` is, if it is one.
    pub(crate) fn of(local: &str) -> Option<Self> {
        match local {
            "ins" => Some(Self::Inserted),
            "del" => Some(Self::Deleted),
            "moveFrom" => Some(Self::MovedAway),
            "moveTo" => Some(Self::MovedHere),
            _ => None,
        }
    }

    /// Whether the change takes its text away from the document.
    pub(crate) const fn removed(self) -> bool {
        matches!(self, Self::Deleted | Self::MovedAway)
    }
}

/// The line that marks the runs of a tracked change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChangeLine {
    /// One line under the text.
    Under,
    /// One line through the text.
    Through,
    /// Two lines under the text.
    DoubleUnder,
    /// Two lines through the text.
    DoubleThrough,
}

impl ChangeLine {
    /// Whether the line marks removed text: text deleted or moved away, which a line goes
    /// through.
    pub(crate) const fn removes(self) -> bool {
        matches!(self, Self::Through | Self::DoubleThrough)
    }
}

/// The color and the line of the runs of a tracked change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ChangeMark {
    /// The color of the text and of its line.
    pub(crate) color: [u8; 3],
    /// The line.
    pub(crate) line: ChangeLine,
}

/// The markup colors of a document's authors on its target (**Author palette**): the reader's
/// settings, which decide them, and the document's author order, when they need it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AuthorPalette {
    settings: ReaderSettings,
    order: AuthorOrder,
}

impl AuthorPalette {
    /// The palette of the reading's settings for `package`, whose main document is the part
    /// `main` with the relationships `relationships`; the settings decide whether it reads the
    /// document's author order, whose trees stay in the reading's part trees for the part
    /// readers.
    pub(crate) fn read(
        package: &Package,
        (main, relationships): (&str, &[Relationship]),
        reading: &mut Reading<'_>,
    ) -> Self {
        let trees = &mut reading.trees;
        reading
            .settings
            .author_palette(|| AuthorOrder::read(package, trees, main, relationships))
    }

    /// The palette of the reader's settings `settings` for a document of the author order
    /// `order`.
    pub(crate) const fn new(settings: ReaderSettings, order: AuthorOrder) -> Self {
        Self { settings, order }
    }

    /// The colors of the markup of `author`.
    pub(crate) fn markup(&self, author: &str) -> AuthorMarkup {
        self.settings
            .author_markup(author, self.order.number(author))
    }

    /// The colors of the markup of the comment of the ID `id`, by its author.
    pub(crate) fn comment_markup(&self, id: &str) -> AuthorMarkup {
        self.markup(self.order.comments.get(id).map_or("", String::as_str))
    }

    /// The color and the line of the runs of the tracked change `change` by `author`.
    pub(crate) fn change_mark(&self, change: InlineChange, author: &str) -> ChangeMark {
        self.settings.change_mark(change, self.markup(author))
    }
}

#[cfg(test)]
mod tests;
