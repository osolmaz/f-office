//! Number contexts for REF fields.

use std::num::NonZeroU32;

/// The number switch of a REF field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceKind {
    /// The target level's own pattern (`\n`).
    Pattern,
    /// Add missing parents below the shared ancestor (`\r`).
    Relative,
    /// Add every missing parent (`\w`).
    Full,
}

/// A paragraph's list instance, counters and rendered level patterns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumberContext {
    pub(super) list: NonZeroU32,
    pub(super) values: Vec<i64>,
    /// Each level's first represented ancestor and rendered pattern.
    pub(super) patterns: Vec<(usize, String)>,
}

impl NumberContext {
    /// The REF result, or `None` for a relative reference across different lists.
    #[must_use]
    pub fn reference(&self, kind: ReferenceKind, current: Option<&Self>) -> Option<String> {
        let minimum = match (kind, current) {
            (ReferenceKind::Full, _) => 0,
            (ReferenceKind::Relative, Some(current)) => {
                if self.list != current.list {
                    return None;
                }
                self.values
                    .iter()
                    .zip(&current.values)
                    .take_while(|(a, b)| a == b)
                    .count()
            }
            _ => self.patterns.len(),
        };
        let (mut first, mut text) = self.patterns.last()?.clone();
        if text.is_empty() {
            return None;
        }
        while first > minimum {
            let (parent_first, parent) = self.patterns.get(first - 1)?;
            if parent.is_empty() {
                return None;
            }
            text = parent.clone() + &text;
            first = *parent_first;
        }
        // MS-OI29500 REF: a paragraph-number result omits trailing periods.
        Some(text.trim_end_matches('.').to_owned())
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use super::{NumberContext, ReferenceKind};

    #[test]
    fn relative_reference_keeps_patterns_and_adds_only_missing_parents() {
        let target = NumberContext {
            list: NonZeroU32::MIN,
            values: vec![6, 3, 2],
            patterns: vec![(0, "VI/".into()), (1, "c-".into()), (2, "2".into())],
        };
        let mut current = target.clone();
        current.values[2] += 1;
        assert_eq!(
            target
                .reference(ReferenceKind::Relative, Some(&current))
                .as_deref(),
            Some("2")
        );
        current.values[1] += 1;
        assert_eq!(
            target
                .reference(ReferenceKind::Relative, Some(&current))
                .as_deref(),
            Some("c-2")
        );
        current.values[0] += 1;
        assert_eq!(
            target
                .reference(ReferenceKind::Relative, Some(&current))
                .as_deref(),
            Some("VI/c-2")
        );
        assert_eq!(
            target.reference(ReferenceKind::Relative, None).as_deref(),
            Some("2")
        );
        assert_eq!(
            target.reference(ReferenceKind::Full, None).as_deref(),
            Some("VI/c-2")
        );
        let mut full = target;
        full.patterns[2] = (0, "VI/c-2".into());
        assert_eq!(
            full.reference(ReferenceKind::Pattern, None).as_deref(),
            Some("VI/c-2")
        );
        assert_eq!(
            full.reference(ReferenceKind::Full, None).as_deref(),
            Some("VI/c-2")
        );
    }
}
