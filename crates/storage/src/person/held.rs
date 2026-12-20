//! A person's record as a server holds it: the state read, the `on` of a change (CON-19.9).

use ceyx_contracts::generated::PersonDocument;

use crate::sequence::Step;

/// What the sequence of a person holds.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Holding {
    /// The record its state holds, `None` before the first record.
    Record(Option<Box<PersonDocument>>),
    /// Nothing: the sequence ended with `forgotten` (CON-61.3).
    Gone,
}

/// A person's record as read or written: the last step of its sequence and the record its
/// state holds, `None` for both before the first record (CON-19.9). A person whose sequence
/// ended with `forgotten` is gone: no record is delivered, and a change answers as for a
/// person that does not exist (CON-61.3, ERR-1.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldPerson {
    /// The last step of the sequence, `None` when it has no step.
    last: Option<Step>,
    /// What the sequence holds.
    holding: Holding,
}

impl HeldPerson {
    /// The record `record` held after the last step `last`.
    pub(super) fn new(last: Option<Step>, record: Option<PersonDocument>) -> Self {
        Self {
            last,
            holding: Holding::Record(record.map(Box::new)),
        }
    }

    /// The person whose sequence ended with the step `last`, `forgotten` (CON-61.1).
    pub(super) const fn gone(last: Step) -> Self {
        Self {
            last: Some(last),
            holding: Holding::Gone,
        }
    }

    /// The last step of the sequence, `None` when it has no step: the state a change is made
    /// on (CON-19.9).
    #[must_use]
    pub const fn last(&self) -> Option<&Step> {
        self.last.as_ref()
    }

    /// The record, `None` before the first and once the person is gone.
    #[must_use]
    pub fn record(&self) -> Option<&PersonDocument> {
        match &self.holding {
            Holding::Record(record) => record.as_deref(),
            Holding::Gone => None,
        }
    }

    /// Whether the person is gone: their sequence ended with `forgotten` (CON-61.3).
    #[must_use]
    pub const fn is_gone(&self) -> bool {
        matches!(self.holding, Holding::Gone)
    }
}
