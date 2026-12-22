//! The versions of the servers alive, from the signs of life in their feeds (STO-7.5): what a
//! cleaning turn needs to keep the browser application of each (STO-9.10 item 5).

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, WallTime};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_storage::bundle::{Version, parse_version};
use ceyx_storage::feed::{FeedRecord, read_feed_step};
use ceyx_storage::sequence::{SequenceName, StepNumber, StepRead, read_step};
use ceyx_storage::store::ObjectStore;

/// The prefix of the names of the feeds (STO-2.3).
const FEEDS: &str = "feeds/";

/// How long a sign of life keeps a server alive (STO-7.5).
const ALIVE_FOR: Duration = Duration::from_secs(90);

/// The version of each server whose last sign of life is of the 90 seconds before now on
/// `clock` and whose feed did not end after it (STO-7.5, STO-7.8).
///
/// # Errors
///
/// The failure of the store, other than a damaged step; [`Failure::internal`] when the clock is
/// outside the years 0000 to 9999.
pub(super) async fn versions_alive(
    store: &dyn ObjectStore,
    clock: &dyn Clock,
) -> Result<Vec<Version>, Failure> {
    let alive_for = i128::try_from(ALIVE_FOR.as_nanos()).map_err(|_| Failure::internal())?;
    let since = WallTime::from_unix_nanoseconds(clock.wall_time().unix_nanoseconds() - alive_for)
        .rfc3339()
        .ok_or_else(Failure::internal)?;
    let mut feeds: BTreeMap<SequenceName, BTreeSet<StepNumber>> = BTreeMap::new();
    for name in store.list(FEEDS).await? {
        let Some(sequence) = name
            .as_str()
            .rsplitn(3, '/')
            .nth(2)
            .and_then(|sequence| SequenceName::new(sequence).ok())
        else {
            continue;
        };
        if let Some(number) = sequence.step_number_of(&name) {
            feeds.entry(sequence).or_default().insert(number);
        }
    }
    let mut versions = BTreeSet::new();
    for (feed, numbers) in &feeds {
        versions.extend(version_alive(store, feed, numbers, &since).await?);
    }
    Ok(versions.into_iter().collect())
}

/// The version of the server of `feed`, whose steps are `numbers`, when its last sign of life
/// is not before `since` and nothing ended the feed; a step that is damaged is passed over.
///
/// # Errors
///
/// The failure of the store, other than a damaged step.
async fn version_alive(
    store: &dyn ObjectStore,
    feed: &SequenceName,
    numbers: &BTreeSet<StepNumber>,
    since: &str,
) -> Result<Option<Version>, Failure> {
    for number in numbers.iter().rev() {
        let step = match read_step(store, feed, *number).await {
            Ok(StepRead::Found(step)) => step,
            Ok(StepRead::Absent) => continue,
            Err(failure) if failure == Failure::new(ErrorCode::STO_CORRUPT) => continue,
            Err(failure) => return Err(failure),
        };
        let Ok(records) = read_feed_step(&step) else {
            continue;
        };
        for record in records.iter().rev() {
            if record.ends_the_feed() {
                return Ok(None);
            }
            if let FeedRecord::Alive { version, .. } = record {
                return Ok((step.document().at.as_str() >= since)
                    .then(|| parse_version(version.as_str()))
                    .flatten());
            }
        }
    }
    Ok(None)
}
