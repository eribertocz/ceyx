//! The report of the check of a store (STO-11.13).

use crate::store::ObjectName;

/// What the check of a store found (STO-11.13): the damaged content objects and the steps a
/// restore would drop, each sorted by object name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreReport {
    /// The content objects that do not match their name, sorted.
    damaged_contents: Vec<ObjectName>,
    /// The first unusable step of each sequence and every listed step after it, sorted.
    dropped_steps: Vec<ObjectName>,
}

impl StoreReport {
    /// The report of `damaged_contents` and `dropped_steps`, each sorted here.
    pub(super) fn new(
        mut damaged_contents: Vec<ObjectName>,
        mut dropped_steps: Vec<ObjectName>,
    ) -> Self {
        damaged_contents.sort();
        dropped_steps.sort();
        Self {
            damaged_contents,
            dropped_steps,
        }
    }

    /// The content objects that do not match their name (STO-3.1), sorted by name.
    #[must_use]
    pub fn damaged_contents(&self) -> &[ObjectName] {
        &self.damaged_contents
    }

    /// The steps a restore would drop (STO-11.9): in each sequence its first unusable step and
    /// every listed step after it, sorted by name. An absent step is not an object, so it is
    /// not listed itself.
    #[must_use]
    pub fn dropped_steps(&self) -> &[ObjectName] {
        &self.dropped_steps
    }

    /// Whether the report lists nothing.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.damaged_contents.is_empty() && self.dropped_steps.is_empty()
    }
}
