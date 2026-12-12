//! Whether a server is alive, from the signs of life in the feeds (STO-7.5, STO-11.14).

use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, WallTime};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Instant;

use super::names::Listing;
use crate::feed::{FeedRecord, read_feed_step};
use crate::sequence::{StepRead, read_step};
use crate::store::{ObjectStore, corrupt};

/// The prefix of the names of the feeds (STO-2.3).
const FEEDS_PREFIX: &str = "feeds/";

/// How long a sign of life keeps a server alive (STO-7.5).
const ALIVE_FOR: Duration = Duration::from_secs(90);

/// The characters of an instant before its fraction: `YYYY-MM-DDTHH:MM:SS` (CON-1.12).
const WHOLE_SECONDS: usize = 19;

/// The digits of a fraction of a second, at most (CON-1.12).
const FRACTION_DIGITS: usize = 9;

/// Whether a server is alive (STO-7.5): whether the last sign of life of any feed of `store`
/// is a step whose instant is within the 90 seconds before the wall time of `clock`, or after
/// it. The steps of each feed are read from its highest listed number down to the first that
/// holds a sign of life; a step that is absent or damaged is never used (CON-37.3) and the
/// reading goes on below it.
///
/// # Errors
///
/// [`Failure::internal`] when the clock is outside the years 0000 to 9999; otherwise the
/// failure of the store, other than a damaged step.
pub(super) async fn server_alive(
    store: &dyn ObjectStore,
    clock: &dyn Clock,
) -> Result<bool, Failure> {
    let since = earliest_alive(clock)?;
    let listing = Listing::of(store.list(FEEDS_PREFIX).await?);
    for (feed, numbers) in &listing.sequences {
        for number in numbers.iter().rev() {
            let step = match read_step(store, feed, *number).await {
                Ok(StepRead::Found(step)) => step,
                Ok(StepRead::Absent) => continue,
                Err(failure) if failure == corrupt() => continue,
                Err(failure) => return Err(failure),
            };
            let Ok(records) = read_feed_step(&step) else {
                continue;
            };
            if records
                .iter()
                .any(|record| matches!(record, FeedRecord::Alive { .. }))
            {
                if comparable(&step.document().at) >= since {
                    return Ok(true);
                }
                break;
            }
        }
    }
    Ok(false)
}

/// The earliest instant of a sign of life that keeps a server alive, 90 seconds before the wall
/// time of `clock`, in the form of [`comparable`]. It is written to the millisecond, rounded
/// toward the past (CON-1.12), so a sign of life less than a millisecond older still counts.
fn earliest_alive(clock: &dyn Clock) -> Result<String, Failure> {
    let alive_for = i128::try_from(ALIVE_FOR.as_nanos()).map_err(|_| Failure::internal())?;
    let earliest = clock.wall_time().unix_nanoseconds() - alive_for;
    let text = WallTime::from_unix_nanoseconds(earliest)
        .rfc3339()
        .and_then(|text| Instant::parse(&text))
        .ok_or_else(Failure::internal)?;
    Ok(comparable(&text))
}

/// `instant` written so that two compare as text in the order of time: its whole seconds and
/// its fraction with 9 digits, padded with zeros. An instant of CON-1.12 is in UTC, with 0 to 9
/// digits of fraction.
fn comparable(instant: &Instant) -> String {
    let text = instant.as_str().trim_end_matches('Z');
    let whole = text.get(..WHOLE_SECONDS).unwrap_or(text);
    let fraction = text
        .get(WHOLE_SECONDS..)
        .unwrap_or_default()
        .trim_start_matches('.');
    format!("{whole}{fraction:0<FRACTION_DIGITS$}")
}
