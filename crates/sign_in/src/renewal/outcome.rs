//! What a renewal gives: the session renewed, ended, waited for, or to be tried again.

use std::time::Duration;

use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_roles::{Groups, Role};
use ceyx_storage::sequence::Step;
use ceyx_storage::session::TokenGeneration;

use crate::session::{SessionRecord, SessionTokens};

/// The answer of a renewal of a session (SGN-5.3 to SGN-5.5).
#[derive(Debug, PartialEq, Eq)]
pub enum Renewal {
    /// The access token is not due for renewal (SGN-5.3).
    NotDue,
    /// The session holds the tokens of the next generation, with the role and groups read
    /// again (SGN-6.2): written by this server, or by another.
    Renewed(SessionRecord),
    /// Another server claimed the renewal: this one waits for its result
    /// ([`Renewals::watch`](super::Renewals::watch), SGN-5.4).
    Watching(WatchedClaim),
    /// The provider could not be reached: the session goes on while its access token is valid,
    /// and the renewal is tried again after the pause of the claim
    /// ([`Renewals::retry`](super::Renewals::retry), SGN-5.5).
    Unreachable(HeldClaim),
    /// The provider answered, and the server became read-only before the session's step was
    /// written (ADM-6.6): the session goes on, and the step is written after the mode
    /// ([`Renewals::write_kept`](super::Renewals::write_kept)), without asking the provider
    /// again, whose refresh token is used (SGN-5.4).
    Unwritten(KeptRenewal),
    /// The session ended (SGN-4.3, SGN-1.2), or had ended.
    Ended,
}

/// A claim of renewal another server holds, which this server watches (SGN-5.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WatchedClaim {
    /// The generation whose renewal is claimed.
    pub(super) generation: TokenGeneration,
    /// The last step of the claim this server read.
    pub(super) claim: Step,
    /// Since when this server watches it, on its monotonic clock (STO-1.8).
    pub(super) since: MonotonicInstant,
}

/// A claim of renewal this server holds, whose provider could not be reached (SGN-5.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldClaim {
    /// The generation whose renewal is claimed.
    pub(super) generation: TokenGeneration,
    /// The last step of the claim, this server's.
    pub(super) claim: Step,
    /// The tries in a row that could not reach the provider.
    pub(super) failures: u32,
    /// The pause before the next try.
    pub(super) pause: Duration,
}

/// What a renewal gives a session, kept in memory while its step cannot be written (ADM-6.6).
/// Its `Debug` shows no token (SGN-1.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeptRenewal {
    /// The role read again (SGN-6.2).
    pub(super) role: Role,
    /// The groups read again (SGN-6.1).
    pub(super) groups: Groups,
    /// The tokens of the next generation.
    pub(super) tokens: SessionTokens,
}

impl HeldClaim {
    /// The pause before the next try (SGN-5.5).
    #[must_use]
    pub const fn pause(&self) -> Duration {
        self.pause
    }
}
