//! The path of a patch operation: where one node lies in an XML part, by the steps from the
//! part's root element down to it, as the selectors of the XML Patch Framework (RFC 5261).

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::num::NonZeroUsize;
use std::str::FromStr;

use f_office_xml::{Document, NodeId};

use super::PatchFault;

/// Where one node of an XML part lies: steps from the part's root element down, each the name
/// of an element with an optional test, and at the end, optionally, an attribute or the text of
/// the last element, such as `w:document/w:body/w:p[3]`,
/// `w:styles/w:style[@w:styleId='Heading1']`, `w:document/w:body/w:p[3]/w:pPr/w:jc/@w:val` or
/// `w:document/w:body/w:p[3]/w:r/w:t/text()`. As a selector of the XML Patch Framework
/// (RFC 5261), a path starts from the document, so its first step names the root element.
///
/// - The first step names the part's root element, and each later step a child element of the
///   element before it, or after `//` in place of `/` an element at any depth below it (a
///   **descendant step**, as in the XML Path Language), by its qualified name. The prefix resolves with the namespace
///   declarations of the part's root element, and an element matches by its namespace URI and
///   local name, so a part that uses another prefix for the same URI still matches. A name
///   without a prefix takes the root element's default namespace, if it has one.
/// - `[N]` picks the child at the place `N` among the child elements that match the step's
///   name, counted from 1, as in the XML Path Language and as in the addresses of
///   `foffice read`; other children do not count.
/// - `[@name='value']` picks the one matching child whose attribute `name` has the value
///   `value`, with `'` or `"` as the quote. An attribute name without a prefix has no
///   namespace, as in XML.
/// - In a patch operation, each step must match exactly one element; a search of `read` keeps
///   every element that the path matches.
/// - `[N]` of a descendant step counts among the siblings of each parent, as in the XML Path
///   Language, so `w:document//w:p[1]` names the first paragraph of the body and of each cell.
/// - A last step `@name` names that attribute of the element before it, and a last step
///   `text()` the text of the element before it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Path {
    /// The element steps, from the root element down, never none.
    steps: Vec<Step>,
    /// The node of the last element that the path names, if it names one of its nodes.
    last: Option<Last>,
}

/// One element step of a [`Path`].
#[derive(Clone, Debug, PartialEq, Eq)]
struct Step {
    /// Where the step looks below the element before it.
    axis: Axis,
    /// The name of the element.
    name: QualifiedName,
    /// Which of the matching elements the step picks.
    test: Option<Test>,
}

/// Where a step of a [`Path`] looks below the element before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    /// Among its child elements, after `/`.
    Child,
    /// Among all the elements below it, after `//`.
    Descendant,
}

/// An element that a step picks, with its parent element, none for the root element.
type Picked = (NodeId, Option<NodeId>);

/// The node of an element that the last step of a [`Path`] names.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Last {
    /// An attribute.
    Attribute(QualifiedName),
    /// The element's text.
    Text,
}

/// A name as a path writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct QualifiedName {
    /// The prefix, if any.
    pub(super) prefix: Option<String>,
    /// The local name.
    pub(super) local: String,
}

/// Which of the children that match a step's name the step picks.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Test {
    /// The child at this place among them, from 1.
    Position(NonZeroUsize),
    /// The one child whose attribute has this value.
    Attribute {
        /// The attribute's name.
        name: QualifiedName,
        /// Its value.
        value: String,
    },
}

/// Why a text is not a [`Path`]. A step counts from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PathError {
    /// The text is empty.
    Empty,
    /// The text starts with `/`.
    LeadingSlash,
    /// The text names an attribute or a text and no element before it.
    NoElement,
    /// A step has no name, or a name with a character that a name does not hold.
    Name {
        /// The step.
        step: usize,
    },
    /// A step's test is neither `[N]` nor `[@name='value']`.
    Test {
        /// The step.
        step: usize,
    },
    /// A step's position is 0, and positions count from 1.
    Zero {
        /// The step.
        step: usize,
    },
    /// An attribute step or a `text()` step is not the last step.
    NotLast {
        /// The step.
        step: usize,
    },
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str(
                "the path is empty: name the steps from the root element of the part, such as w:document/w:body/w:p[3]",
            ),
            Self::LeadingSlash => f.write_str(
                "the path starts with '/': start it with the root element of the part, such as w:document/w:body/w:p[3]",
            ),
            Self::NoElement => f.write_str(
                "the path names no element: start it with the root element of the part, such as w:document/@mc:Ignorable",
            ),
            Self::Name { step } => write!(
                f,
                "step {step} of the path has no valid name: write prefix:local or local"
            ),
            Self::Test { step } => write!(
                f,
                "step {step} of the path has a test that does not read: write [N] or [@prefix:name='value']"
            ),
            Self::Zero { step } => write!(
                f,
                "step {step} of the path has the position 0: positions count from 1"
            ),
            Self::NotLast { step } => write!(
                f,
                "step {step} of the path names an attribute or a text, which only the last step may"
            ),
        }
    }
}

impl std::error::Error for PathError {}

impl FromStr for Path {
    type Err = PathError;

    fn from_str(text: &str) -> Result<Self, PathError> {
        if text.is_empty() {
            return Err(PathError::Empty);
        }
        if text.starts_with('/') {
            return Err(PathError::LeadingSlash);
        }
        let pieces = split_steps(text);
        let count = pieces.iter().filter(|piece| !piece.is_empty()).count();
        let mut steps = Vec::with_capacity(count);
        let (mut last, mut step, mut axis) = (None, 0, Axis::Child);
        for piece in pieces {
            if piece.is_empty() {
                // The empty piece between the slashes of `//`: the next step is a descendant
                // step. A third slash, or `//` at the end, leaves a step without a name.
                if axis == Axis::Descendant {
                    return Err(PathError::Name { step: step + 1 });
                }
                axis = Axis::Descendant;
                continue;
            }
            step += 1;
            let node = if piece == "text()" {
                Some(Last::Text)
            } else if let Some(name) = piece.strip_prefix('@') {
                Some(Last::Attribute(
                    parse_name(name).ok_or(PathError::Name { step })?,
                ))
            } else {
                None
            };
            match node {
                Some(_) if step != count => return Err(PathError::NotLast { step }),
                Some(_) if axis == Axis::Descendant => return Err(PathError::Name { step }),
                Some(node) => last = Some(node),
                None => steps.push(parse_step(piece, step, axis)?),
            }
            axis = Axis::Child;
        }
        if axis == Axis::Descendant {
            return Err(PathError::Name { step: step + 1 });
        }
        if steps.is_empty() {
            return Err(PathError::NoElement);
        }
        Ok(Self { steps, last })
    }
}

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, step) in self.steps.iter().enumerate() {
            match (index, step.axis) {
                (0, _) => {}
                (_, Axis::Child) => f.write_str("/")?,
                (_, Axis::Descendant) => f.write_str("//")?,
            }
            write!(f, "{}", step.name)?;
            match &step.test {
                Some(Test::Position(position)) => write!(f, "[{position}]")?,
                Some(Test::Attribute { name, value }) => {
                    let quote = if value.contains('\'') { '"' } else { '\'' };
                    write!(f, "[@{name}={quote}{value}{quote}]")?;
                }
                None => {}
            }
        }
        match &self.last {
            Some(Last::Attribute(name)) => write!(f, "/@{name}"),
            Some(Last::Text) => f.write_str("/text()"),
            None => Ok(()),
        }
    }
}

impl fmt::Display for QualifiedName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.prefix {
            Some(prefix) => write!(f, "{prefix}:{}", self.local),
            None => f.write_str(&self.local),
        }
    }
}

/// The steps of `text`, split at each `/` outside a test.
fn split_steps(text: &str) -> Vec<&str> {
    let mut steps = Vec::new();
    let (mut start, mut quote, mut in_test) = (0, None, false);
    for (at, character) in text.char_indices() {
        match (character, quote) {
            ('\'' | '"', None) if in_test => quote = Some(character),
            (_, Some(open)) if character == open => quote = None,
            ('[', None) => in_test = true,
            (']', None) => in_test = false,
            ('/', None) if !in_test => {
                steps.push(text.get(start..at).unwrap_or_default());
                start = at + 1;
            }
            _ => {}
        }
    }
    steps.push(text.get(start..).unwrap_or_default());
    steps
}

/// The step `text`, which is step `step` of its path and looks on `axis`.
fn parse_step(text: &str, step: usize, axis: Axis) -> Result<Step, PathError> {
    let (name, choice) = match text.split_once('[') {
        Some((name, bracketed)) => {
            let inner = bracketed
                .strip_suffix(']')
                .ok_or(PathError::Test { step })?;
            (name, Some(parse_test(inner, step)?))
        }
        None => (text, None),
    };
    let name = parse_name(name).ok_or(PathError::Name { step })?;
    Ok(Step {
        axis,
        name,
        test: choice,
    })
}

/// The test `inner`, between the brackets of step `step`.
fn parse_test(inner: &str, step: usize) -> Result<Test, PathError> {
    if let Some(attribute) = inner.strip_prefix('@') {
        let (name, quoted) = attribute.split_once('=').ok_or(PathError::Test { step })?;
        let name = parse_name(name).ok_or(PathError::Test { step })?;
        let mut characters = quoted.chars();
        let quote = characters
            .next()
            .filter(|quote| matches!(quote, '\'' | '"'))
            .ok_or(PathError::Test { step })?;
        let value = characters
            .as_str()
            .strip_suffix(quote)
            .filter(|value| !value.contains(quote))
            .ok_or(PathError::Test { step })?;
        return Ok(Test::Attribute {
            name,
            value: value.to_owned(),
        });
    }
    if inner.is_empty() || !inner.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(PathError::Test { step });
    }
    let position: usize = inner.parse().map_err(|_| PathError::Test { step })?;
    NonZeroUsize::new(position)
        .map(Test::Position)
        .ok_or(PathError::Zero { step })
}

/// The name `text`: `prefix:local` or `local`, each part without a character that a path uses
/// or a name does not hold.
fn parse_name(text: &str) -> Option<QualifiedName> {
    let part = |part: &str| {
        let valid = !part.is_empty()
            && part
                .chars()
                .all(|c| !c.is_whitespace() && !"/[]:@='\"<>&()".contains(c));
        valid.then(|| part.to_owned())
    };
    match text.split_once(':') {
        Some((prefix, local)) => Some(QualifiedName {
            prefix: Some(part(prefix)?),
            local: part(local)?,
        }),
        None => Some(QualifiedName {
            prefix: None,
            local: part(text)?,
        }),
    }
}

/// The node that a path names in a part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Selected {
    /// An element, with its parent.
    Element {
        /// The element.
        node: NodeId,
        /// Its parent element, none for the root element.
        parent: Option<NodeId>,
    },
    /// An attribute of an element, by its name as the path writes it and its namespace URI.
    Attribute {
        /// The element.
        node: NodeId,
        /// The attribute's name as the path writes it.
        name: QualifiedName,
        /// The namespace URI of its prefix, none for a name without a prefix.
        namespace: Option<String>,
    },
    /// The text of an element.
    Text {
        /// The element.
        node: NodeId,
    },
}

impl Path {
    /// Whether the path names an element, not an attribute or a text.
    #[must_use]
    pub const fn names_element(&self) -> bool {
        self.last.is_none()
    }

    /// The node of `document` that the path names, where each step matches exactly one
    /// element, as a patch operation needs.
    pub(super) fn select(&self, document: &Document) -> Result<Selected, PatchFault> {
        let root = document.root().map_err(PatchFault::PartNotXml)?;
        let mut at = None;
        for (index, step) in self.steps.iter().enumerate() {
            let number = index + 1;
            let below = at.map(|(element, _)| element);
            let picked = step.pick(document, root, step.candidates(document, root, below))?;
            at = Some(match picked.as_slice() {
                [one] => *one,
                [] => return Err(no_match(document, root, number)),
                many => {
                    return Err(PatchFault::Ambiguous {
                        step: number,
                        count: many.len(),
                    });
                }
            });
        }
        let (node, parent) = at.ok_or_else(|| no_match(document, root, 1))?;
        self.last_node(document, root, (node, parent))
    }

    /// Each node of `document` that the path matches, in the order of the part, as a search
    /// of `read` keeps them: every element that each step matches below every element of the
    /// step before, and of those, with a last step `@name` the elements that have the
    /// attribute, and with `text()` those that hold no element.
    ///
    /// # Errors
    ///
    /// When a step matches no element, or no element has the attribute or holds text only.
    pub(super) fn select_all(&self, document: &Document) -> Result<Vec<Selected>, PatchFault> {
        let root = document.root().map_err(PatchFault::PartNotXml)?;
        let mut all: Vec<Picked> = Vec::new();
        for (index, step) in self.steps.iter().enumerate() {
            let mut seen = HashSet::new();
            let mut next = Vec::new();
            let belows: Vec<Option<NodeId>> = if index == 0 {
                vec![None]
            } else {
                all.iter().map(|&(element, _)| Some(element)).collect()
            };
            for below in belows {
                let picked = step.pick(document, root, step.candidates(document, root, below))?;
                next.extend(picked.into_iter().filter(|&(node, _)| seen.insert(node)));
            }
            if next.is_empty() {
                return Err(no_match(document, root, index + 1));
            }
            // A descendant step below two elements, one inside the other, finds elements in
            // two orders; the order of the part is the order of their spans.
            next.sort_by_key(|&(node, _)| document.span(node).map_or(0, |span| span.start));
            all = next;
        }
        let selected: Vec<Selected> = (all.into_iter())
            .map(|picked| self.last_node(document, root, picked))
            .collect::<Result<_, _>>()?;
        let kept: Vec<Selected> = (selected.into_iter())
            .filter(|selected| has_node(document, selected))
            .collect();
        match (kept.is_empty(), &self.last) {
            (true, Some(Last::Attribute(_))) => Err(PatchFault::NoAttribute),
            (true, _) => Err(PatchFault::NotTextOnly),
            (false, _) => Ok(kept),
        }
    }

    /// The node that the path's last step names of the element `node`, whose parent is
    /// `parent`: the element itself, its attribute or its text.
    fn last_node(
        &self,
        document: &Document,
        root: NodeId,
        (node, parent): Picked,
    ) -> Result<Selected, PatchFault> {
        Ok(match &self.last {
            None => Selected::Element { node, parent },
            Some(Last::Text) => Selected::Text { node },
            Some(Last::Attribute(name)) => Selected::Attribute {
                node,
                namespace: resolve_prefix(document, root, name.prefix.as_deref(), false)?
                    .map(str::to_owned),
                name: name.clone(),
            },
        })
    }

    /// The text of the path's last step after the path of an element: `/@name`, `/text()` or
    /// nothing.
    pub(super) fn last_text(&self) -> String {
        match &self.last {
            Some(Last::Attribute(name)) => format!("/@{name}"),
            Some(Last::Text) => "/text()".to_owned(),
            None => String::new(),
        }
    }
}

/// The fault of step `number` of a path that matches no element: [`PatchFault::NoRoot`] for the
/// first step, which must match the root element `root`.
fn no_match(document: &Document, root: NodeId, number: usize) -> PatchFault {
    if number == 1 {
        PatchFault::NoRoot(written_name(document, root))
    } else {
        PatchFault::NoMatch { step: number }
    }
}

/// Whether the node `selected` is there: an element always, an attribute when the element has
/// it, and a text when the element holds no element.
fn has_node(document: &Document, selected: &Selected) -> bool {
    match selected {
        Selected::Element { .. } => true,
        Selected::Attribute {
            node,
            name,
            namespace,
        } => (document.attribute(*node, namespace.as_deref(), &name.local)).is_some(),
        Selected::Text { node } => document.child_elements(*node).next().is_none(),
    }
}

impl Step {
    /// The elements that the step looks at below the element `below`, each with its parent: the
    /// root element of `document`, `root`, for the first step (`below` none), else the child
    /// elements of `below` or all the elements below it, in the order of the part.
    fn candidates(&self, document: &Document, root: NodeId, below: Option<NodeId>) -> Vec<Picked> {
        match (below, self.axis) {
            (None, _) => vec![(root, None)],
            (Some(element), Axis::Child) => (document.child_elements(element))
                .map(|child| (child, Some(element)))
                .collect(),
            (Some(element), Axis::Descendant) => descendants(document, element),
        }
    }

    /// The elements of `candidates` that the step picks, in `document`, whose root element is
    /// `root`. `[N]` counts among the candidates of each parent.
    fn pick(
        &self,
        document: &Document,
        root: NodeId,
        candidates: Vec<Picked>,
    ) -> Result<Vec<Picked>, PatchFault> {
        let uri = resolve_prefix(document, root, self.name.prefix.as_deref(), true)?;
        let matching = (candidates.into_iter())
            .filter(|&(candidate, _)| has_name(document, candidate, uri, &self.name.local));
        Ok(match &self.test {
            Some(Test::Position(position)) => {
                let mut counts: HashMap<Option<NodeId>, usize> = HashMap::new();
                matching
                    .filter(|(_, parent)| {
                        let count = counts.entry(*parent).or_default();
                        *count += 1;
                        *count == position.get()
                    })
                    .collect()
            }
            Some(Test::Attribute { name, value }) => {
                let namespace = resolve_prefix(document, root, name.prefix.as_deref(), false)?;
                matching
                    .filter(|&(candidate, _)| {
                        document.attribute(candidate, namespace, &name.local)
                            == Some(value.as_str())
                    })
                    .collect()
            }
            None => matching.collect(),
        })
    }
}

impl Selected {
    /// The element of the node: the element itself, or the element of the attribute or text.
    pub(super) const fn node(&self) -> NodeId {
        match self {
            Self::Element { node, .. } | Self::Attribute { node, .. } | Self::Text { node } => {
                *node
            }
        }
    }
}

/// Every element below `top` in `document`, each with its parent, in the order of the part.
fn descendants(document: &Document, top: NodeId) -> Vec<Picked> {
    let mut found = Vec::new();
    let mut stack: Vec<(NodeId, NodeId)> = (document.child_elements(top))
        .map(|child| (child, top))
        .collect();
    stack.reverse();
    while let Some((node, parent)) = stack.pop() {
        found.push((node, Some(parent)));
        let children: Vec<NodeId> = document.child_elements(node).collect();
        stack.extend(children.into_iter().rev().map(|child| (child, node)));
    }
    found
}

/// The name of the element `node` as the part writes it, with its prefix.
fn written_name(document: &Document, node: NodeId) -> String {
    document
        .element(node)
        .map_or_else(String::new, |element| match element.name.prefix {
            Some(prefix) => format!("{prefix}:{}", element.name.local),
            None => element.name.local.to_owned(),
        })
}

/// The namespace URI of `prefix` at the root element `root`: the root's default namespace for
/// an element name without a prefix (`element`), and none for an attribute name without one.
fn resolve_prefix<'d>(
    document: &'d Document,
    root: NodeId,
    prefix: Option<&str>,
    element: bool,
) -> Result<Option<&'d str>, PatchFault> {
    match prefix {
        Some(prefix) => document
            .prefix_namespace(root, prefix)
            .map(Some)
            .ok_or_else(|| PatchFault::UndeclaredPathPrefix(prefix.to_owned())),
        None if element => Ok(document.prefix_namespace(root, "")),
        None => Ok(None),
    }
}

/// Whether the element `id` has the namespace URI `uri` and the local name `local`.
fn has_name(document: &Document, id: NodeId, uri: Option<&str>, local: &str) -> bool {
    match uri {
        Some(uri) => document.is(id, uri, local),
        None => document
            .element(id)
            .is_some_and(|element| element.name.namespace.is_none() && element.name.local == local),
    }
}
