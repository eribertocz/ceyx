//! What every part of a round uses: the ports of this server, the time since an instant, and
//! the failures of a round (STO-3.7, STO-4.16, STO-5.10).

use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, Randomness};
use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::Uuid;
use ceyx_storage::sequence::StepWriter;
use ceyx_storage::store::ObjectStore;

/// The wait of `CYX_STO_INDEX_BEHIND`, in seconds (STO-4.16).
const BEHIND_WAIT: u32 = 2;

/// The store, the ports and the feed identity of this server.
pub(super) struct Ports<'a> {
    /// The store.
    pub(super) store: &'a dyn ObjectStore,
    /// The clock port: every duration is measured on its monotonic time.
    pub(super) clock: &'a dyn Clock,
    /// The randomness port.
    pub(super) randomness: &'a dyn Randomness,
    /// The feed identity of this server (STO-5.1).
    pub(super) own: Uuid,
}

impl Ports<'_> {
    /// The writer of the steps this server writes: void steps and closes (STO-3.11, STO-5.9).
    pub(super) fn writer(&self) -> StepWriter<'_> {
        StepWriter {
            store: self.store,
            clock: self.clock,
            randomness: self.randomness,
            server: self.own.clone(),
        }
    }

    /// The monotonic time since `earlier` on this server's clock; zero when `earlier` is not
    /// before now.
    pub(super) fn since(&self, earlier: MonotonicInstant) -> Duration {
        self.clock
            .monotonic()
            .duration_since(earlier)
            .unwrap_or(Duration::ZERO)
    }
}

/// Whether a damaged object was found in a round: a damaged step stops the reading of its
/// sequence, never the round (STO-3.7).
#[derive(Default)]
pub(super) struct Damage(bool);

impl Damage {
    /// Notes a damaged step.
    pub(super) fn mark(&mut self) {
        self.0 = true;
    }

    /// Notes `failure` when it is `CYX_STO_CORRUPT`.
    ///
    /// # Errors
    ///
    /// `failure` itself when it is any other failure: it ends the round.
    pub(super) fn absorb(&mut self, failure: Failure) -> Result<(), Failure> {
        if failure.code_text() == ErrorCode::STO_CORRUPT.as_str() {
            self.mark();
            Ok(())
        } else {
            Err(failure)
        }
    }

    /// The answer of a round that ended.
    ///
    /// # Errors
    ///
    /// `CYX_STO_CORRUPT` when a damaged step was found.
    pub(super) fn answer(self) -> Result<(), Failure> {
        if self.0 {
            Err(Failure::new(ErrorCode::STO_CORRUPT))
        } else {
            Ok(())
        }
    }
}

/// `CYX_STO_INDEX_BEHIND`, with its wait of 2 seconds (STO-5.10, STO-4.16).
pub(super) fn index_behind() -> Failure {
    RetryAfterSeconds::new(BEHIND_WAIT).map_or_else(Failure::internal, |wait| {
        Failure::retry_after(RetryAfterErrorCode::STO_INDEX_BEHIND, wait)
    })
}
