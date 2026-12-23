//! The follower of the feeds (STO-5.3, STO-5.8, STO-5.9, STO-5.10, STO-7.5, STO-7.8).
//!
//! A [`Follower`] goes round the registry and every feed it names ([`Follower::round`],
//! STO-5.3): it reads by name the step after the last one read of each, while one is found, and
//! hands the records of every feed step, in order, to a [`FeedSink`], the index. The feeds are
//! read at the same time, each ahead by batches, and taken feed after feed. It settles
//! announcements by reading their step, by "done" `abandoned`, or after 30 seconds by a void
//! step (STO-5.8); it closes the feed of a server silent for more than 90 seconds and stops
//! reading a feed that ended (STO-5.9); it says which servers are alive, with their version and
//! hash of roles and keys ([`Follower::alive`], STO-7.5, STO-7.8) and whether the index is behind ([`Follower::behind`], STO-5.10),
//! and which feeds it cannot follow past a step ([`Follower::stopped_feeds`], STO-5.17). Every
//! duration is measured on the monotonic time of this server's clock, never with an instant
//! read from a step. When to go round is the caller's.
//!
//! A follower begins at the first step of the registry ([`Follower::new`]), after the positions
//! of a snapshot ([`Follower::after`], STO-5.5) or at the ends of the feeds
//! ([`Follower::from_ends`], STO-5.16), and gives the positions it reached
//! ([`Follower::positions`], CON-54.2).
//!
//! Nothing here logs a record, a body or a step.

mod ahead;
mod begin;
mod close;
mod feed;
mod ports;
mod settle;
mod standing;

use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, MonotonicInstant, Randomness, WallTime};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{Identity, Uuid};
use ceyx_storage::feed::{FeedRecord, Version, read_registry_step};
use ceyx_storage::sequence::{SequenceName, StepNumber, StepPlace, StepRead, read_step};
use ceyx_storage::store::ObjectStore;

use ahead::read_feeds;
use close::{STALE_AFTER, close_stale};
use feed::{Followed, Reading};
use ports::{Damage, Ports, index_behind};
use settle::Unsettled;
use standing::Standing;

pub use standing::StoppedFeed;

/// The name of the registry (STO-2.3).
const REGISTRY: &str = "registry";

/// How long after the start of the last complete round the index still answers (STO-5.10).
const BEHIND_AFTER: Duration = Duration::from_secs(10);

/// How the follower hands what it reads to the index. The sink decides what a record changes.
pub trait FeedSink: Send + Sync {
    /// The `records` of step `place` of the feed of `feed`, in order: once per step read, never
    /// twice by one follower.
    fn record(&self, feed: &Uuid, place: &StepPlace, records: &[FeedRecord]);

    /// An announcement of step `place` is settled: its step exists, it was abandoned, or a void
    /// step took its number (STO-5.8).
    fn settled(&self, place: &StepPlace);
}

/// A server alive for this one (STO-7.5), as its last sign of life read gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AliveServer {
    /// Its feed identity.
    pub identity: Uuid,
    /// Its Ceyx version.
    pub version: Version,
    /// The hash of its configuration of roles and keys.
    pub configuration: Identity,
    /// When this server last read a sign of life from it, on its wall clock (CON-67.5).
    pub last_sign_of_life: WallTime,
}

/// The follower of the registry and of every feed of one server (STO-5.3).
pub struct Follower<'a> {
    /// The store, the ports and the feed identity of this server.
    ports: Ports<'a>,
    /// The number of the last step of the registry read, or of the one the follower began after;
    /// `None` before its first.
    registry: Option<StepNumber>,
    /// How far the registry was read.
    registry_standing: Standing,
    /// The feeds followed, in the order the registry gave them.
    feeds: Vec<Followed>,
    /// The announcements not yet settled.
    unsettled: Unsettled,
    /// The start of the last complete round, `None` before the first.
    complete: Option<MonotonicInstant>,
}

impl<'a> Follower<'a> {
    /// The follower of the server whose feed identity is `own` (`FeedWriter::identity`): no
    /// feed followed, position 0 of the registry.
    #[must_use]
    pub fn new(
        store: &'a dyn ObjectStore,
        clock: &'a dyn Clock,
        randomness: &'a dyn Randomness,
        own: Uuid,
    ) -> Self {
        Self {
            ports: Ports {
                store,
                clock,
                randomness,
                own,
            },
            registry: None,
            registry_standing: Standing::new(clock.monotonic()),
            feeds: Vec::new(),
            unsettled: Unsettled::default(),
            complete: None,
        }
    }

    /// One round (STO-5.3): the new steps of the registry, each new feed followed from its step
    /// 1; the new steps of each feed, read at the same time and handed to `sink` feed after
    /// feed, in the order of the registry; the unsettled announcements checked
    /// (STO-5.8); the stale feeds closed (STO-5.9). What was read stays read. A round in which
    /// every step answered is complete, even when a step was damaged.
    ///
    /// # Errors
    ///
    /// The failure of the store, which ends the round before it completes; `CYX_STO_CORRUPT`,
    /// once the round completed, when a step read was damaged: its sequence is read from it
    /// again at the next round (STO-3.7).
    pub async fn round(&mut self, sink: &dyn FeedSink) -> Result<(), Failure> {
        let started = self.ports.clock.monotonic();
        self.feeds.retain(|feed| !feed.finished);
        let mut damage = Damage::default();
        self.read_registry(&mut damage, started).await?;
        let mut reading = Reading {
            ports: &self.ports,
            unsettled: &mut self.unsettled,
            sink,
            damage: &mut damage,
            started,
        };
        let read = read_feeds(self.ports.store, &self.feeds).await;
        for (feed, read) in self.feeds.iter_mut().zip(read) {
            reading.take(feed, read)?;
        }
        reading
            .unsettled
            .check(reading.ports, sink, reading.damage)
            .await?;
        close_stale(&mut self.feeds, &mut reading).await?;
        self.feeds.retain(|feed| !feed.finished);
        self.complete = Some(started);
        damage.answer()
    }

    /// Whether the index may answer (STO-5.10).
    ///
    /// # Errors
    ///
    /// `CYX_STO_INDEX_BEHIND`, with a wait of 2 seconds (STO-4.16), before the first round
    /// completes and when the last complete round started more than 10 seconds ago.
    pub fn behind(&self) -> Result<(), Failure> {
        match self.complete {
            Some(started) if self.ports.since(started) <= BEHIND_AFTER => Ok(()),
            _ => Err(index_behind()),
        }
    }

    /// The servers alive (STO-7.5): those whose last sign of life this server read in the last
    /// 90 seconds, with the version and the hash of roles and keys it gave, sorted by feed
    /// identity. A feed read to "leaving" or "closed" is not alive from the round that read it
    /// (STO-7.8).
    #[must_use]
    pub fn alive(&self) -> Vec<AliveServer> {
        let mut alive: Vec<AliveServer> = self
            .feeds
            .iter()
            .filter(|feed| !feed.ended)
            .filter_map(|feed| {
                let sign = feed.sign.as_ref()?;
                (self.ports.since(sign.at) <= STALE_AFTER).then(|| AliveServer {
                    identity: feed.identity.clone(),
                    version: sign.version.clone(),
                    configuration: sign.configuration.clone(),
                    last_sign_of_life: sign.read_at,
                })
            })
            .collect();
        alive.sort_by(|left, right| left.identity.as_str().cmp(right.identity.as_str()));
        alive
    }

    /// Whether an announcement of `sequence` is unsettled: every check about that item then
    /// reads storage (STO-5.8).
    #[must_use]
    pub fn is_unsettled(&self, sequence: &SequenceName) -> bool {
        self.unsettled.holds(sequence)
    }

    /// Reads the steps of the registry after the last one read, while one is found; each new
    /// feed identity is followed from its step 1 (STO-5.9). A damaged step stops the reading
    /// there (STO-3.7), where the registry stands (STO-5.17). The round started at `started`.
    async fn read_registry(
        &mut self,
        damage: &mut Damage,
        started: MonotonicInstant,
    ) -> Result<(), Failure> {
        let registry = SequenceName::new(REGISTRY)?;
        loop {
            let after = self.registry;
            let Some(next) = after.map_or(Some(StepNumber::FIRST), StepNumber::next) else {
                return Ok(());
            };
            let step = match read_step(self.ports.store, &registry, next).await {
                Ok(StepRead::Found(step)) => step,
                Ok(StepRead::Absent) => {
                    self.registry_standing.read_whole(started);
                    return Ok(());
                }
                Err(failure) => {
                    self.registry_standing.stopped(Some(next));
                    return damage.absorb(failure);
                }
            };
            let Ok(identity) = read_registry_step(&step) else {
                self.registry_standing.stopped(Some(next));
                damage.mark();
                return Ok(());
            };
            if !self.feeds.iter().any(|feed| feed.identity == identity) {
                let since = self.ports.clock.monotonic();
                self.feeds.push(Followed::new(identity, since)?);
            }
            self.registry = Some(next);
        }
    }
}

#[cfg(test)]
mod tests;
