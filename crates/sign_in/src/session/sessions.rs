//! The sessions of one server, and a session found valid.

use std::fmt;

use ceyx_contracts::error::Failure;
use ceyx_index::session::SessionIndex;
use ceyx_storage::sequence::{SequenceName, Step};
use ceyx_storage::session::{SealedSteps, SessionIdentifier};

use super::issuers::ConfiguredIssuers;
use super::limits::SessionLimits;
use super::record::SessionRecord;

/// The sessions of one server: its sealed steps, with its clock and randomness ports (SGN-1.6),
/// its index of sessions (SGN-4.10) and the times a session lives (SGN-2.10).
pub struct Sessions<'a> {
    /// The sealed steps of the server (STO-7.6).
    pub steps: SealedSteps<'a>,
    /// The index of sessions of the server.
    pub index: &'a SessionIndex,
    /// The times a session lives, from the configuration (SGN-2.10, SGN-4.3).
    pub limits: SessionLimits,
    /// The issuers configured: a session of any other ends at its next use (REL-5.6).
    pub issuers: &'a ConfiguredIssuers,
}

/// A session found valid for a request, or just created: its identifier, what is kept of it
/// and its last step. Its `Debug` shows neither the identifier nor the tokens (SGN-1.3).
#[derive(Clone)]
pub struct ValidSession {
    /// The identifier.
    identifier: SessionIdentifier,
    /// What is kept of it.
    record: SessionRecord,
    /// Its last step.
    step: Step,
}

impl ValidSession {
    /// The session `identifier`, whose last step `step` holds `record`.
    pub(super) const fn new(
        identifier: SessionIdentifier,
        record: SessionRecord,
        step: Step,
    ) -> Self {
        Self {
            identifier,
            record,
            step,
        }
    }

    /// What is kept of the session (SGN-4.2).
    #[must_use]
    pub const fn record(&self) -> &SessionRecord {
        &self.record
    }

    /// The name of the session's sequence, the digest of its identifier (SGN-4.2).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the name is not a sequence name, which its form excludes.
    pub fn sequence(&self) -> Result<SequenceName, Failure> {
        self.identifier.sequence()
    }

    /// The identifier.
    pub(super) const fn identifier(&self) -> &SessionIdentifier {
        &self.identifier
    }

    /// The last step of the session.
    pub(super) const fn step(&self) -> &Step {
        &self.step
    }
}

impl fmt::Debug for ValidSession {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ValidSession")
            .field("record", &self.record)
            .finish_non_exhaustive()
    }
}
