//! The findings of one document, sorted, without repeats and capped (CON-1.19).

use std::collections::BTreeSet;

use super::finding::Finding;

/// The most findings one answer carries (CON-1.19).
const MAXIMUM_FINDINGS: usize = 100;

/// The findings of one document: sorted by position, then by the text of the code, then by
/// the text of the place; a finding equal in code and place to one before it is dropped; at
/// most 100 are kept and the rest counted (CON-1.19).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Findings {
    /// The findings kept, in order.
    kept: Vec<Finding>,
    /// How many were left out after dropping repeats.
    omitted: usize,
}

impl Findings {
    /// The findings of `findings`, sorted, without repeats and capped.
    #[must_use]
    pub fn new(findings: impl IntoIterator<Item = Finding>) -> Self {
        let mut sorted: Vec<Finding> = findings.into_iter().collect();
        sorted.sort_by(|left, right| {
            (left.position(), left.code().as_str(), left.place().as_str()).cmp(&(
                right.position(),
                right.code().as_str(),
                right.place().as_str(),
            ))
        });
        let mut seen = BTreeSet::new();
        sorted.retain(|finding| seen.insert((finding.code().as_str(), finding.place().clone())));
        let omitted = sorted.len().saturating_sub(MAXIMUM_FINDINGS);
        sorted.truncate(MAXIMUM_FINDINGS);
        Self {
            kept: sorted,
            omitted,
        }
    }

    /// The findings kept, in order: at most 100.
    #[must_use]
    pub fn as_slice(&self) -> &[Finding] {
        &self.kept
    }

    /// How many findings were left out after dropping repeats: 0 when 100 or fewer.
    #[must_use]
    pub const fn omitted(&self) -> usize {
        self.omitted
    }

    /// Whether there is no finding.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.kept.is_empty()
    }
}

/// A document refused by strict reading, with at least one finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rejection(Findings);

impl Rejection {
    /// The rejection of `findings`, or `None` when there is none.
    #[must_use]
    pub fn new(findings: Findings) -> Option<Self> {
        (!findings.is_empty()).then_some(Self(findings))
    }

    /// The rejection of `first` and `more`, which holds at least `first`.
    pub(super) fn of(first: Finding, more: Vec<Finding>) -> Self {
        Self(Findings::new(std::iter::once(first).chain(more)))
    }

    /// The findings, never empty.
    #[must_use]
    pub const fn findings(&self) -> &Findings {
        &self.0
    }
}
