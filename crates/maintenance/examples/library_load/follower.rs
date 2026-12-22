//! A server of the measurement that follows the feeds: its index of the library and the condemned
//! names it holds, a round every 2 seconds (STO-5.3), and what it saw announced (STO-5.8).

use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Uuid;
use ceyx_index::condemned::CondemnedNames;
use ceyx_index::follow::{FeedSink, Follower};
use ceyx_index::library::LibraryIndex;
use ceyx_index::snapshot::{IndexStart, Readiness, Started};
use ceyx_storage::feed::FeedRecord;
use ceyx_storage::sequence::{
    ContentName, SequenceName, StepNumber, StepPlace, StepRead, read_step,
};
use ceyx_storage::store::ObjectStore;

use crate::library::{LibraryServer, kept};

/// How often the feeds are followed (STO-5.3).
pub(crate) const ROUND_EVERY: Duration = Duration::from_secs(2);

/// The index, the condemned names and the announcements, as one sink of the follower.
struct Sinks<'a> {
    /// The index of the library.
    index: &'a LibraryIndex,
    /// The condemned names.
    condemned: &'a CondemnedNames,
    /// The sequences announced.
    announced: &'a Mutex<BTreeSet<SequenceName>>,
}

impl FeedSink for Sinks<'_> {
    fn record(&self, feed: &Uuid, place: &StepPlace, records: &[FeedRecord]) {
        self.index.record(feed, place, records);
        self.condemned.record(feed, place, records);
        let mut announced = self
            .announced
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        announced.extend(records.iter().filter_map(|record| match record {
            FeedRecord::Announcement { sequence, .. } => Some(sequence.clone()),
            _ => None,
        }));
    }

    fn settled(&self, place: &StepPlace) {
        self.index.settled(place);
        self.condemned.settled(place);
    }
}

/// A server that follows the feeds.
pub(crate) struct FollowingServer {
    /// What its acts use.
    pub(crate) library: LibraryServer,
    /// Its index.
    pub(crate) index: LibraryIndex,
    /// Its start.
    pub(crate) start: IndexStart,
    /// The condemned names it holds.
    condemned: &'static CondemnedNames,
    /// Its follower.
    pub(crate) follower: Follower<'static>,
    /// The sequences announced.
    announced: Mutex<BTreeSet<SequenceName>>,
    /// Whether its index was ready before it was loaded, which it never is (STO-5.16).
    pub(crate) ready_early: bool,
}

impl FollowingServer {
    /// Starts a server on `store`: its feed registered, then its index loaded from `snapshot`, or
    /// built from storage without one (STO-5.16), then a first round. Answers it and how its
    /// index started.
    ///
    /// # Errors
    ///
    /// The failure of storage.
    pub(crate) async fn start(
        store: &'static dyn ObjectStore,
        clock: &'static dyn Clock,
        randomness: &'static dyn Randomness,
        snapshot: Option<&ContentName>,
    ) -> Result<(Self, Started), Failure> {
        let condemned: &'static CondemnedNames = kept(CondemnedNames::new());
        let library = LibraryServer::start(store, clock, randomness, condemned).await?;
        let follower = Follower::new(store, clock, randomness, library.writer.server.clone());
        let (index, start) = (LibraryIndex::new(), IndexStart::new());
        condemned.read(store).await?;
        let started = start.start(store, library.forms, &index, snapshot).await?;
        let mut server = Self {
            library,
            index,
            start,
            condemned,
            follower,
            announced: Mutex::default(),
            ready_early: false,
        };
        server.round().await?;
        server.ready_early = server.start.readiness()? == Readiness::Ready;
        server.start.loaded()?;
        Ok((server, started))
    }

    /// One round (STO-5.3): the feeds read, then what they named.
    ///
    /// # Errors
    ///
    /// The failure of storage.
    pub(crate) async fn round(&mut self) -> Result<(), Failure> {
        let sinks = Sinks {
            index: &self.index,
            condemned: self.condemned,
            announced: &self.announced,
        };
        self.follower.round(&sinks).await?;
        let store = self.library.store;
        self.index.read_named(store, self.library.forms).await?;
        self.condemned.read_if_noticed(store).await
    }

    /// Whether every announcement it read is settled (STO-5.8).
    pub(crate) fn is_settled(&self) -> bool {
        self.announced
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .all(|sequence| !self.follower.is_unsettled(sequence))
    }

    /// Whether its index equals one built again from `store`: the last step it holds of a
    /// sequence may be lower when only void steps follow it (STO-12.10, STO-3.11).
    ///
    /// # Errors
    ///
    /// The failure of storage.
    pub(crate) async fn equals_storage(&self, store: &dyn ObjectStore) -> Result<bool, Failure> {
        let rebuilt = LibraryIndex::new();
        rebuilt.rebuild(store, self.library.forms).await?;
        let (held, built) = (self.index.states()?, rebuilt.states()?);
        if held.len() != built.len() {
            return Ok(false);
        }
        for ((name, held), (built_name, built)) in held.iter().zip(&built) {
            let same = name == built_name && held.body == built.body;
            if !same || !only_void_between(store, name, held.number, built.number).await? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

/// Whether every step of `sequence` after `held`, up to `last`, is void; `false` when `held` is
/// after `last`.
async fn only_void_between(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    held: StepNumber,
    last: StepNumber,
) -> Result<bool, Failure> {
    let mut number = held;
    while number < last {
        number = number.next().ok_or_else(Failure::internal)?;
        match read_step(store, sequence, number).await? {
            StepRead::Found(step) if step.is_void() => {}
            _ => return Ok(false),
        }
    }
    Ok(number == last)
}
