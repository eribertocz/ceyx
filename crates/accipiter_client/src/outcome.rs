//! What came of a call, with what its caller counts.

use std::time::Duration;

use crate::failure::CallFailure;

/// The retries of a call (PRF-5.1, PRF-5.4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Retries {
    /// How many were made.
    pub made: u32,
    /// How many PRF-5.4 refused.
    pub refused: u32,
}

/// What a call cost, for the metrics of ADM-6.11 and for `timing` (CON-10.7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CallReport {
    /// The time from the start of the call to its answer, its retries included.
    pub waited: Duration,
    /// Its retries: an error says `retried` when one was made (CON-13.9).
    pub retries: Retries,
}

/// What came of a call: its answer or its failure, and what it cost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Called<T> {
    /// The answer, or why there is none.
    pub outcome: Result<T, CallFailure>,
    /// What it cost.
    pub report: CallReport,
}
