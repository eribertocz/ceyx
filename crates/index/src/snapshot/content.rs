//! What a snapshot holds (STO-5.5, CON-54.2, CON-54.3): the positions it reflects and the
//! sequences of the index.

use ceyx_contracts::generated::Uuid;
use ceyx_storage::sequence::{SequenceName, StepNumber, StepPlace};

use crate::library::StoredBody;

/// The prefixes of the sealed sequences (STO-7.6), whose body a snapshot never holds
/// (CON-55.3).
const SEALED_PREFIXES: [&str; 3] = ["sessions/", "sign_in_attempts/", "renewal_claims/"];

/// The prefix of the sequences of sessions (STO-2.3).
pub(super) const SESSIONS_PREFIX: &str = "sessions/";

/// The largest position in a feed or in the registry (CON-54.2).
pub const LARGEST_POSITION: u64 = 999_999_999_999;

/// The last step of a feed a snapshot reflects (CON-54.2), 0 before its first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedPosition {
    /// The feed identity of its server.
    pub server: Uuid,
    /// The last step of the feed reflected, 0 to 999 999 999 999.
    pub number: u64,
}

/// What a snapshot reflects of the feeds (STO-5.5, CON-54.2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Positions {
    /// The last step of `registry` reflected, 0 to 999 999 999 999.
    pub registry: u64,
    /// Every feed followed then, in any order: a snapshot writes them in byte order of
    /// `server`.
    pub feeds: Vec<FeedPosition>,
    /// The announcements not settled then (STO-5.8), in any order: a snapshot writes them in
    /// byte order of `sequence`, then of `number`.
    pub unsettled: Vec<StepPlace>,
}

/// A sequence a snapshot holds (CON-55.3): its last step the index knows and, unless it is
/// sealed, the body of its state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotSequence {
    /// The name of the sequence.
    pub sequence: SequenceName,
    /// The last step of it the index knows.
    pub number: StepNumber,
    /// The body of its state, present exactly when the sequence is not sealed.
    pub body: Option<StoredBody>,
}

/// The index as a snapshot holds it (CON-54.1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexContent {
    /// The positions it reflects.
    pub positions: Positions,
    /// The sequences of the index, in any order: a snapshot writes them in byte order of name.
    pub sequences: Vec<SnapshotSequence>,
}

/// Whether `sequence` is sealed (STO-7.6), so that a snapshot holds no body of it (CON-55.3).
pub(super) fn is_sealed(sequence: &SequenceName) -> bool {
    SEALED_PREFIXES
        .iter()
        .any(|prefix| sequence.as_str().starts_with(prefix))
}
