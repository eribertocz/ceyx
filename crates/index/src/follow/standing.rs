//! A feed that cannot be followed (STO-5.17): the step this server stands at, damaged or of a form
//! it does not know, and since when it has not read the sequence to its end. The registry stands
//! too: no feed registered after a step it cannot read is followed.

use ceyx_clock_and_randomness::MonotonicInstant;
use ceyx_contracts::error::Failure;
use ceyx_storage::sequence::{SequenceName, StepNumber, StepPlace};

use super::{Follower, REGISTRY};

/// A step this server cannot follow a feed past (STO-5.17).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoppedFeed {
    /// The step it stands at.
    pub place: StepPlace,
    /// The start of the last round that read the feed to its end, or the instant this server
    /// first followed it.
    pub since: MonotonicInstant,
}

/// How far a sequence was followed in the last round.
#[derive(Clone, Copy, Debug)]
pub(super) struct Standing {
    /// The step that could not be read, `None` when the last round read the sequence to its end.
    at: Option<StepNumber>,
    /// The start of the last round that did.
    whole: MonotonicInstant,
}

impl Standing {
    /// A sequence first followed at `since`.
    pub(super) const fn new(since: MonotonicInstant) -> Self {
        Self {
            at: None,
            whole: since,
        }
    }

    /// The round started at `started` read the sequence to its end.
    pub(super) const fn read_whole(&mut self, started: MonotonicInstant) {
        *self = Self::new(started);
    }

    /// A round stopped before step `number`, `None` when no number is left.
    pub(super) const fn stopped(&mut self, number: Option<StepNumber>) {
        self.at = number;
    }

    /// The step of `sequence` it stands at, if any.
    fn of(&self, sequence: &SequenceName) -> Option<StoppedFeed> {
        self.at.map(|number| StoppedFeed {
            place: StepPlace {
                sequence: sequence.clone(),
                number,
            },
            since: self.whole,
        })
    }
}

impl Follower<'_> {
    /// The feeds the last round stopped in, at a step it could not read, the registry first
    /// (STO-5.17): the round is complete for the others and not for them.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the registry has no name, which it has.
    pub fn stopped_feeds(&self) -> Result<Vec<StoppedFeed>, Failure> {
        let registry = self.registry_standing.of(&SequenceName::new(REGISTRY)?);
        let feeds = self
            .feeds
            .iter()
            .filter_map(|feed| feed.standing.of(&feed.sequence));
        Ok(registry.into_iter().chain(feeds).collect())
    }
}
