//! The content models, compiled: a sequence or choice model becomes an automaton of
//! positions, one for each element or wildcard of the model with its counts written out
//! (Glushkov's construction); an all group becomes the set of its elements. Written-out counts
//! make the automaton nondeterministic, as when a choice of optional elements may occur up to
//! six times, so a run keeps every position that the children so far can reach. A run of a model reads
//! the child elements of one element in order and says for each whether it fits, and when it
//! does not, why: required elements before it are missing, it belongs before an earlier child,
//! it occurs too often, or the model has no place for it.

use std::collections::VecDeque;

use crate::model::{Decl, Max, Namespaces, Ns, Particle, Term, Wildcard};

/// What a position of a model matches.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Leaf {
    /// The element of the declaration.
    Element(&'static Decl),
    /// An element of the wildcard's namespaces.
    Any(&'static Wildcard),
}

/// The name of a child element: the place of its namespace in the table, if the table has
/// it, its namespace URI, empty for none, and its local name.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ChildName<'a> {
    /// The place of the namespace in the table.
    pub(crate) ns: Option<Ns>,
    /// The namespace URI, empty for no namespace.
    pub(crate) uri: &'a str,
    /// The local name.
    pub(crate) local: &'a str,
}

impl Leaf {
    /// Whether the leaf matches the child `name` exactly, by a declaration.
    fn declares(self, name: ChildName<'_>) -> bool {
        matches!(self, Self::Element(decl) if decl.local == name.local && decl.ns == name.ns && (name.ns.is_some() || name.uri.is_empty()))
    }

    /// Whether the leaf matches the child `name` by a wildcard.
    fn admits(self, name: ChildName<'_>) -> bool {
        match self {
            Self::Element(_) => false,
            Self::Any(wildcard) => match wildcard.namespaces {
                Namespaces::Any => true,
                Namespaces::Listed(uris) => uris.contains(&name.uri),
            },
        }
    }

    /// Whether the leaf matches the child `name`.
    fn matches(self, name: ChildName<'_>) -> bool {
        self.declares(name) || self.admits(name)
    }
}

/// The most times that an element can occur in a model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Most {
    /// At most this many times.
    Times(u32),
    /// Any number of times.
    Unbounded,
}

/// A compiled content model.
#[derive(Debug)]
pub(crate) enum Model {
    /// An automaton of positions, for sequences and choices.
    Positions(Positions),
    /// The elements of an all group, each with whether it is required, and whether the group
    /// may be left out as a whole.
    All(Vec<(Leaf, bool)>, bool),
}

/// The automaton of a sequence or choice model.
#[derive(Debug)]
pub(crate) struct Positions {
    /// The model, for the most times of an element.
    term: &'static Term,
    /// What each position matches.
    leaves: Vec<Leaf>,
    /// The positions that can come first.
    first: Vec<usize>,
    /// The positions that can follow each position.
    follow: Vec<Vec<usize>>,
    /// Whether the content can end after each position.
    last: Vec<bool>,
    /// Whether the content can be empty.
    nullable: bool,
}

/// What one child does to a run.
#[derive(Debug)]
pub(crate) enum Outcome {
    /// It fits, by the leaf.
    Fits(Leaf),
    /// It fits by the leaf after the missing elements, which must come before it.
    FitsAfter(Vec<Leaf>, Leaf),
    /// It belongs before an earlier child.
    Order,
    /// It occurs more often than the model allows, at most so often.
    Repeated(Most),
    /// The model has no place for it.
    Unexpected,
}

/// The state of a run: before the first child, or after a child at one of the positions.
#[derive(Clone, Debug, PartialEq, Eq)]
enum At {
    /// Before the first child.
    Start,
    /// After a child at one of the positions, in order and each once.
    Positions(Vec<usize>),
}

/// A run of a model over the child elements of one element.
pub(crate) struct Run<'m> {
    /// The model.
    model: &'m Model,
    /// Where the run is, for a model of positions.
    at: At,
    /// Whether each element of an all group occurred.
    seen: Vec<bool>,
    /// How often each element occurred, by declaration.
    counts: Vec<(&'static Decl, u32)>,
}

impl Model {
    /// The model of the content model `term`.
    pub(crate) fn compile(term: &'static Term) -> Self {
        if let Particle::All(terms) = &term.particle {
            let leaves = (terms.iter())
                .filter_map(|inner| leaf(&inner.particle).map(|leaf| (leaf, inner.min > 0)))
                .collect();
            return Self::All(leaves, term.min == 0);
        }
        let mut builder = Builder::default();
        let fragment = builder.term(term);
        let mut last = vec![false; builder.leaves.len()];
        for &position in &fragment.last {
            if let Some(slot) = last.get_mut(position) {
                *slot = true;
            }
        }
        for follow in &mut builder.follow {
            follow.sort_unstable();
            follow.dedup();
        }
        Self::Positions(Positions {
            term,
            leaves: builder.leaves,
            first: fragment.first,
            follow: builder.follow,
            last,
            nullable: fragment.nullable,
        })
    }

    /// A run of the model from before the first child.
    pub(crate) fn run(&self) -> Run<'_> {
        let seen = match self {
            Self::All(leaves, _) => vec![false; leaves.len()],
            Self::Positions(_) => Vec::new(),
        };
        Run {
            model: self,
            at: At::Start,
            seen,
            counts: Vec::new(),
        }
    }
}

/// The leaf of an element or wildcard particle.
const fn leaf(particle: &'static Particle) -> Option<Leaf> {
    match particle {
        Particle::Element(decl) => Some(Leaf::Element(decl)),
        Particle::Any(wildcard) => Some(Leaf::Any(wildcard)),
        Particle::Sequence(_) | Particle::Choice(_) | Particle::All(_) => None,
    }
}

impl Run<'_> {
    /// Reads the child `name`.
    pub(crate) fn step(&mut self, name: ChildName<'_>) -> Outcome {
        let outcome = match self.model {
            Model::All(leaves, _) => self.all_step(leaves, name),
            Model::Positions(positions) => self.positions_step(positions, name),
        };
        if let Outcome::Fits(Leaf::Element(decl)) | Outcome::FitsAfter(_, Leaf::Element(decl)) =
            &outcome
        {
            self.count(decl);
        }
        outcome
    }

    /// Counts one more occurrence of the element of `decl`.
    fn count(&mut self, decl: &'static Decl) {
        match self
            .counts
            .iter_mut()
            .find(|(known, _)| std::ptr::eq(*known, decl))
        {
            Some((_, count)) => *count += 1,
            None => self.counts.push((decl, 1)),
        }
    }

    /// How often an element of the name `name` occurred.
    fn occurrences(&self, name: ChildName<'_>) -> u32 {
        (self.counts.iter())
            .filter(|(decl, _)| Leaf::Element(decl).declares(name))
            .map(|(_, count)| count)
            .sum()
    }

    /// Reads the child `name` in an all group of `leaves`.
    fn all_step(&mut self, leaves: &[(Leaf, bool)], name: ChildName<'_>) -> Outcome {
        let found = (leaves.iter())
            .position(|(leaf, _)| leaf.declares(name))
            .or_else(|| leaves.iter().position(|(leaf, _)| leaf.admits(name)));
        let Some(index) = found else {
            return Outcome::Unexpected;
        };
        match self.seen.get_mut(index) {
            Some(seen) if *seen => Outcome::Repeated(Most::Times(1)),
            Some(seen) => {
                *seen = true;
                leaves
                    .get(index)
                    .map_or(Outcome::Unexpected, |(leaf, _)| Outcome::Fits(*leaf))
            }
            None => Outcome::Unexpected,
        }
    }

    /// Reads the child `name` in the automaton `positions`.
    fn positions_step(&mut self, positions: &Positions, name: ChildName<'_>) -> Outcome {
        let found = positions.next(&self.at, name);
        if let Some(leaf) = found.first().and_then(|&p| positions.leaf(p)) {
            self.at = At::Positions(found);
            return Outcome::Fits(leaf);
        }
        if let Some((missing, found)) = positions.after_missing(&self.at, name)
            && let Some(leaf) = found.first().and_then(|&p| positions.leaf(p))
        {
            self.at = At::Positions(found);
            let leaves = missing.iter().filter_map(|&p| positions.leaf(p)).collect();
            return Outcome::FitsAfter(leaves, leaf);
        }
        if let Most::Times(times) = most(positions.term, name)
            && times > 0
            && self.occurrences(name) >= times
        {
            return Outcome::Repeated(Most::Times(times));
        }
        if positions.precedes(name, &self.at) {
            Outcome::Order
        } else {
            Outcome::Unexpected
        }
    }

    /// The elements that the content still needs at its end, in order; empty when it can
    /// end here.
    pub(crate) fn finish(&self) -> Vec<Leaf> {
        match self.model {
            Model::All(leaves, optional) => {
                if *optional && !self.seen.contains(&true) {
                    return Vec::new();
                }
                (leaves.iter().zip(&self.seen))
                    .filter(|((_, required), seen)| *required && !**seen)
                    .map(|((leaf, _), _)| *leaf)
                    .collect()
            }
            Model::Positions(positions) => positions.missing_at_end(&self.at),
        }
    }

    /// Reads the child `name` of a namespace that the check passes over: it takes the place of
    /// a wildcard that admits it where the model has one there, and changes nothing otherwise.
    pub(crate) fn fill(&mut self, name: ChildName<'_>) {
        match self.model {
            Model::All(leaves, _) => {
                let open = (leaves.iter().zip(&mut self.seen))
                    .find(|((leaf, _), seen)| !**seen && leaf.admits(name));
                if let Some((_, seen)) = open {
                    *seen = true;
                }
            }
            Model::Positions(positions) => {
                let found = positions.matching(&self.at, name, Leaf::admits);
                if !found.is_empty() {
                    self.at = At::Positions(found);
                }
            }
        }
    }
}

impl Positions {
    /// The leaf of `position`.
    fn leaf(&self, position: usize) -> Option<Leaf> {
        self.leaves.get(position).copied()
    }

    /// The positions that can follow `position`.
    fn follow_of(&self, position: usize) -> &[usize] {
        self.follow.get(position).map_or(&[], Vec::as_slice)
    }

    /// The positions that can come after `at`, in order and each once.
    fn candidates(&self, at: &At) -> Vec<usize> {
        match at {
            At::Start => self.first.clone(),
            At::Positions(positions) => {
                let mut candidates: Vec<usize> = positions
                    .iter()
                    .flat_map(|&p| self.follow_of(p).iter().copied())
                    .collect();
                candidates.sort_unstable();
                candidates.dedup();
                candidates
            }
        }
    }

    /// Whether the content can end at `at`.
    fn ends(&self, at: &At) -> bool {
        match at {
            At::Start => self.nullable,
            At::Positions(positions) => positions.iter().any(|&p| self.ends_at(p)),
        }
    }

    /// Whether the content can end after `position`.
    fn ends_at(&self, position: usize) -> bool {
        self.last.get(position).copied().unwrap_or(false)
    }

    /// The positions after `at` whose leaves meet `test` for the child `name`.
    fn matching(
        &self,
        at: &At,
        name: ChildName<'_>,
        test: fn(Leaf, ChildName<'_>) -> bool,
    ) -> Vec<usize> {
        (self.candidates(at).into_iter())
            .filter(|&p| self.leaf(p).is_some_and(|leaf| test(leaf, name)))
            .collect()
    }

    /// The positions after `at` that the child `name` fits: by a declaration, or by a wildcard
    /// when no declaration fits; empty when none fits.
    fn next(&self, at: &At, name: ChildName<'_>) -> Vec<usize> {
        let declared = self.matching(at, name, Leaf::declares);
        if declared.is_empty() {
            self.matching(at, name, Leaf::admits)
        } else {
            declared
        }
    }

    /// The fewest positions that, put after `at`, let the child `name` fit, with the positions
    /// that it then fits.
    fn after_missing(&self, at: &At, name: ChildName<'_>) -> Option<(Vec<usize>, Vec<usize>)> {
        self.search(self.candidates(at), |position| {
            let found = self.next(&At::Positions(vec![position]), name);
            (!found.is_empty()).then_some(found)
        })
    }

    /// Whether a position that the child `name` fits can come before a position of `at`, so
    /// that the child belongs before an earlier child.
    fn precedes(&self, name: ChildName<'_>, at: &At) -> bool {
        let At::Positions(targets) = at else {
            return false;
        };
        let starts =
            (0..self.leaves.len()).filter(|&p| self.leaf(p).is_some_and(|leaf| leaf.matches(name)));
        let leads = |position| {
            self.follow_of(position)
                .iter()
                .any(|f| targets.contains(f))
                .then_some(())
        };
        self.search(starts, leads).is_some()
    }

    /// The fewest elements that the content needs after `at` to end.
    fn missing_at_end(&self, at: &At) -> Vec<Leaf> {
        if self.ends(at) {
            return Vec::new();
        }
        (self.search(self.candidates(at), |position| {
            self.ends_at(position).then_some(())
        }))
        .map_or_else(Vec::new, |(path, ())| {
            path.into_iter().filter_map(|p| self.leaf(p)).collect()
        })
    }

    /// The fewest positions from one of `starts`, each able to follow the one before, of which
    /// the last meets `goal`, with what `goal` gives for it: by a search in breadth.
    fn search<T>(
        &self,
        starts: impl IntoIterator<Item = usize>,
        goal: impl Fn(usize) -> Option<T>,
    ) -> Option<(Vec<usize>, T)> {
        let mut parent: Vec<Option<usize>> = vec![None; self.leaves.len()];
        let mut seen = vec![false; self.leaves.len()];
        let mut queue = VecDeque::new();
        for position in starts {
            if let Some(slot @ false) = seen.get_mut(position) {
                *slot = true;
                queue.push_back(position);
            }
        }
        while let Some(position) = queue.pop_front() {
            if let Some(found) = goal(position) {
                return Some((path_to(&parent, position), found));
            }
            for &following in self.follow_of(position) {
                if let Some(slot @ false) = seen.get_mut(following) {
                    *slot = true;
                    if let Some(link) = parent.get_mut(following) {
                        *link = Some(position);
                    }
                    queue.push_back(following);
                }
            }
        }
        None
    }
}

/// The positions of the search from its start to `end`, `end` among them, by their parents.
fn path_to(parent: &[Option<usize>], end: usize) -> Vec<usize> {
    let mut path = vec![end];
    let mut at = end;
    while let Some(Some(before)) = parent.get(at) {
        path.push(*before);
        at = *before;
    }
    path.reverse();
    path
}

/// The most times that an element of the name `name` occurs in the content of `term`.
fn most(term: &'static Term, name: ChildName<'_>) -> Most {
    let inner = match &term.particle {
        Particle::Element(decl) => Most::Times(u32::from(Leaf::Element(decl).declares(name))),
        Particle::Any(wildcard) => Most::Times(u32::from(Leaf::Any(wildcard).admits(name))),
        Particle::Sequence(terms) | Particle::All(terms) => {
            (terms.iter()).fold(Most::Times(0), |sum, inner| add(sum, most(inner, name)))
        }
        Particle::Choice(terms) => (terms.iter()).fold(Most::Times(0), |high, inner| {
            higher(high, most(inner, name))
        }),
    };
    match (inner, term.max) {
        (Most::Times(0), _) => Most::Times(0),
        (Most::Unbounded, _) | (_, Max::Unbounded) => Most::Unbounded,
        (Most::Times(times), Max::Bounded(max)) => {
            Most::Times(times.saturating_mul(u32::from(max)))
        }
    }
}

/// The sum of two most times.
fn add(a: Most, b: Most) -> Most {
    match (a, b) {
        (Most::Times(a), Most::Times(b)) => Most::Times(a.saturating_add(b)),
        _ => Most::Unbounded,
    }
}

/// The higher of two most times.
fn higher(a: Most, b: Most) -> Most {
    match (a, b) {
        (Most::Times(a), Most::Times(b)) => Most::Times(a.max(b)),
        _ => Most::Unbounded,
    }
}

/// The positions of a model being compiled.
#[derive(Default)]
struct Builder {
    /// What each position matches.
    leaves: Vec<Leaf>,
    /// The positions that can follow each position.
    follow: Vec<Vec<usize>>,
}

/// A part of a model being compiled: the positions that can start it and end it, and whether
/// it can be empty.
struct Fragment {
    /// The positions that can come first.
    first: Vec<usize>,
    /// The positions that can come last.
    last: Vec<usize>,
    /// Whether it can be empty.
    nullable: bool,
}

impl Fragment {
    /// The fragment that matches only the empty content.
    const fn empty() -> Self {
        Self {
            first: Vec::new(),
            last: Vec::new(),
            nullable: true,
        }
    }
}

impl Builder {
    /// The fragment of `term`, its counts written out: the required copies, then for a bound
    /// the optional copies, each inside the one before, or for no bound a copy that repeats.
    fn term(&mut self, term: &'static Term) -> Fragment {
        let mut fragment = Fragment::empty();
        let required = match term.max {
            Max::Unbounded => term.min.saturating_sub(1),
            Max::Bounded(_) => term.min,
        };
        for _ in 0..required {
            let copy = self.particle(&term.particle);
            fragment = self.concat(fragment, copy);
        }
        let tail = match term.max {
            Max::Unbounded => {
                let copy = self.particle(&term.particle);
                self.repeat(copy, term.min == 0)
            }
            Max::Bounded(max) => self.optional_copies(&term.particle, max.saturating_sub(term.min)),
        };
        self.concat(fragment, tail)
    }

    /// The fragment of `count` optional copies of `particle`, each inside the one before.
    fn optional_copies(&mut self, particle: &'static Particle, count: u16) -> Fragment {
        let mut tail = Fragment::empty();
        for _ in 0..count {
            let copy = self.particle(particle);
            let joined = self.concat(copy, tail);
            tail = Fragment {
                nullable: true,
                ..joined
            };
        }
        tail
    }

    /// The fragment of one copy of `particle`.
    fn particle(&mut self, particle: &'static Particle) -> Fragment {
        if let Some(leaf) = leaf(particle) {
            let position = self.leaves.len();
            self.leaves.push(leaf);
            self.follow.push(Vec::new());
            return Fragment {
                first: vec![position],
                last: vec![position],
                nullable: false,
            };
        }
        match particle {
            Particle::Choice(terms) => {
                let mut fragment = Fragment {
                    nullable: false,
                    ..Fragment::empty()
                };
                for term in *terms {
                    let option = self.term(term);
                    fragment.first.extend(option.first);
                    fragment.last.extend(option.last);
                    fragment.nullable |= option.nullable;
                }
                fragment
            }
            Particle::Sequence(terms) | Particle::All(terms) => {
                let mut fragment = Fragment::empty();
                for term in *terms {
                    let next = self.term(term);
                    fragment = self.concat(fragment, next);
                }
                fragment
            }
            Particle::Element(_) | Particle::Any(_) => Fragment::empty(),
        }
    }

    /// The fragment of `a` followed by `b`.
    fn concat(&mut self, a: Fragment, b: Fragment) -> Fragment {
        for &end in &a.last {
            if let Some(follow) = self.follow.get_mut(end) {
                follow.extend(b.first.iter().copied());
            }
        }
        let mut first = a.first;
        if a.nullable {
            first.extend(b.first.iter().copied());
        }
        let mut last = b.last;
        if b.nullable {
            last.extend(a.last.iter().copied());
        }
        Fragment {
            first,
            last,
            nullable: a.nullable && b.nullable,
        }
    }

    /// The fragment of `fragment` repeated any number of times, at least once unless
    /// `optional`.
    fn repeat(&mut self, fragment: Fragment, optional: bool) -> Fragment {
        for &end in &fragment.last {
            if let Some(follow) = self.follow.get_mut(end) {
                follow.extend(fragment.first.iter().copied());
            }
        }
        Fragment {
            nullable: fragment.nullable || optional,
            ..fragment
        }
    }
}

#[cfg(test)]
mod tests;
