//! A person's record as a server holds it: the state read, the `on` of a change (CON-19.9).

use ceyx_contracts::generated::PersonDocument;

use crate::sequence::Step;

/// A person's record as read or written: the last step of its sequence and the record its
/// state holds, `None` for both before the first record (CON-19.9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldPerson {
    /// The last step of the sequence, `None` when it has no step.
    last: Option<Step>,
    /// The record the state of the sequence holds, `None` when it has no state.
    record: Option<PersonDocument>,
}

impl HeldPerson {
    /// The record `record` held after the last step `last`.
    pub(super) const fn new(last: Option<Step>, record: Option<PersonDocument>) -> Self {
        Self { last, record }
    }

    /// The last step of the sequence, `None` when it has no step: the state a change is made
    /// on (CON-19.9).
    #[must_use]
    pub const fn last(&self) -> Option<&Step> {
        self.last.as_ref()
    }

    /// The record, `None` before the first.
    #[must_use]
    pub const fn record(&self) -> Option<&PersonDocument> {
        self.record.as_ref()
    }
}
