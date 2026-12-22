//! Where a follower begins (STO-5.5, STO-5.16, CON-54.2): after the positions of the snapshot
//! its index was loaded from, or, without one, at the ends of the feeds noted before the index
//! is built from storage; and the positions it reached, for the next snapshot.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, Randomness, WallTime};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Uuid;
use ceyx_storage::feed::{read_feed_step, read_registry_step};
use ceyx_storage::sequence::{SequenceName, Step, StepNumber, StepRead, read_step};
use ceyx_storage::store::ObjectStore;

use super::feed::{FEED_PREFIX, Followed};
use super::ports::Damage;
use super::{Follower, REGISTRY};
use crate::snapshot::{FeedPosition, Positions};

/// How far before its end a feed is read again by a server that starts without a snapshot: an
/// announcement younger than that may not be settled yet (STO-5.8), and the server must see it.
/// Older ones were settled by the servers alive, or are built from storage.
const READ_AGAIN: Duration = Duration::from_mins(1);

impl<'a> Follower<'a> {
    /// The follower of a server whose index was loaded from a snapshot at `positions`
    /// (CON-54.4): it reads the registry and each feed after them, and holds each announcement
    /// not settled then as just read. The rest is as [`Follower::new`].
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] for a position that is no step number, which CON-54.2 excludes.
    pub fn after(
        store: &'a dyn ObjectStore,
        clock: &'a dyn Clock,
        randomness: &'a dyn Randomness,
        own: Uuid,
        positions: &Positions,
    ) -> Result<Self, Failure> {
        let mut follower = Self::new(store, clock, randomness, own);
        let now = clock.monotonic();
        follower.registry = position_of(positions.registry)?;
        for reached in &positions.feeds {
            let mut feed = Followed::new(reached.server.clone(), now)?;
            feed.position = position_of(reached.number)?;
            follower.feeds.push(feed);
        }
        for place in &positions.unsettled {
            follower.unsettled.announce(place.clone(), now);
        }
        Ok(follower)
    }

    /// The follower of a server that starts without a snapshot (STO-5.16): the end of the
    /// registry and of every feed is noted now, before the index is built from storage, and the
    /// follower reads after them. A feed that ended is not followed; the last minute of each
    /// other is read again, so that no announcement still unsettled is missed.
    ///
    /// # Errors
    ///
    /// The failure of the store, other than a damaged step.
    pub async fn from_ends(
        store: &'a dyn ObjectStore,
        clock: &'a dyn Clock,
        randomness: &'a dyn Randomness,
        own: Uuid,
    ) -> Result<Self, Failure> {
        let mut follower = Self::new(store, clock, randomness, own);
        let since = recent(clock)?;
        let registry = SequenceName::new(REGISTRY)?;
        let mut feeds = listed_feeds(store).await?;
        for name in store.list(&registry.list_prefix()).await? {
            let Some(number) = registry.step_number_of(&name) else {
                continue;
            };
            follower.registry = follower.registry.max(Some(number));
            let Some(step) = read_whole(store, &registry, number).await? else {
                continue;
            };
            let Ok(identity) = read_registry_step(&step) else {
                continue;
            };
            let mut feed = Followed::new(identity, clock.monotonic())?;
            let numbers = feeds.remove(&feed.sequence).unwrap_or_default();
            let (begin, ended) = beginning(store, &feed.sequence, &numbers, &since).await?;
            let known = follower
                .feeds
                .iter()
                .any(|other| other.identity == feed.identity);
            if !ended && !known {
                feed.position = begin;
                follower.feeds.push(feed);
            }
        }
        Ok(follower)
    }

    /// The positions reached (CON-54.2): the last step read of the registry and of every feed
    /// followed, and the announcements not settled. An index read up to them is what a snapshot
    /// at them holds.
    #[must_use]
    pub fn positions(&self) -> Positions {
        Positions {
            registry: self.registry.map_or(0, StepNumber::get),
            feeds: self
                .feeds
                .iter()
                .map(|feed| FeedPosition {
                    server: feed.identity.clone(),
                    number: feed.position.map_or(0, StepNumber::get),
                })
                .collect(),
            unsettled: self.unsettled.places(),
        }
    }
}

/// The step number of the position `number`, `None` for 0: before the first step.
///
/// # Errors
///
/// [`Failure::internal`] for a number that is no step number.
fn position_of(number: u64) -> Result<Option<StepNumber>, Failure> {
    if number == 0 {
        return Ok(None);
    }
    StepNumber::new(number)
        .map(Some)
        .ok_or_else(Failure::internal)
}

/// The instant [`READ_AGAIN`] before now on `clock`, as a step writes it.
///
/// # Errors
///
/// [`Failure::internal`] outside the years 0000 to 9999.
fn recent(clock: &dyn Clock) -> Result<String, Failure> {
    let again = i128::try_from(READ_AGAIN.as_nanos()).map_err(|_| Failure::internal())?;
    WallTime::from_unix_nanoseconds(clock.wall_time().unix_nanoseconds() - again)
        .rfc3339()
        .ok_or_else(Failure::internal)
}

/// The feeds listed, each with the numbers of its steps.
///
/// # Errors
///
/// The failure of the store.
async fn listed_feeds(
    store: &dyn ObjectStore,
) -> Result<BTreeMap<SequenceName, BTreeSet<StepNumber>>, Failure> {
    let mut feeds: BTreeMap<SequenceName, BTreeSet<StepNumber>> = BTreeMap::new();
    for name in store.list(FEED_PREFIX).await? {
        let feed = name
            .as_str()
            .rsplitn(3, '/')
            .nth(2)
            .and_then(|feed| SequenceName::new(feed).ok());
        if let Some(feed) = feed
            && let Some(number) = feed.step_number_of(&name)
        {
            feeds.entry(feed).or_default().insert(number);
        }
    }
    Ok(feeds)
}

/// The position from which `feed`, whose steps are `numbers`, is read: the last step older than
/// `since`; and whether the feed ended (STO-5.9, STO-7.8).
///
/// # Errors
///
/// The failure of the store, other than a damaged step.
async fn beginning(
    store: &dyn ObjectStore,
    feed: &SequenceName,
    numbers: &BTreeSet<StepNumber>,
    since: &str,
) -> Result<(Option<StepNumber>, bool), Failure> {
    let mut is_last = true;
    for number in numbers.iter().rev() {
        let Some(step) = read_whole(store, feed, *number).await? else {
            return Ok((number.previous(), false));
        };
        let ended = is_last
            && read_feed_step(&step).is_ok_and(|records| {
                records
                    .last()
                    .is_some_and(ceyx_storage::feed::FeedRecord::ends_the_feed)
            });
        if ended {
            return Ok((Some(*number), true));
        }
        if step.document().at.as_str() < since {
            return Ok((Some(*number), false));
        }
        is_last = false;
    }
    Ok((numbers.first().and_then(|first| first.previous()), false))
}

/// Step `number` of `sequence`, or `None` when it is absent or damaged.
///
/// # Errors
///
/// The failure of the store, other than a damaged step.
async fn read_whole(
    store: &dyn ObjectStore,
    sequence: &SequenceName,
    number: StepNumber,
) -> Result<Option<Step>, Failure> {
    match read_step(store, sequence, number).await {
        Ok(StepRead::Found(step)) => Ok(Some(step)),
        Ok(StepRead::Absent) => Ok(None),
        Err(failure) => Damage::default().absorb(failure).map(|()| None),
    }
}
