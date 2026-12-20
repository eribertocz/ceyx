//! When the next step of each work is due, on the taker's clock (CON-53.4, STO-7.4). The
//! periods are of the configuration and the counts of the feeds and the activity log: the
//! caller gives them.

use std::time::Duration;

use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Date;

use super::body::{CleaningPhase, VerificationPhase, WorkStep};
use super::instant::{day_start, has_passed, step_time};
use super::take::{HeldWork, back_until};
use crate::sequence::{ContentName, Step};
use crate::store::{ObjectStore, corrupt};

/// The wait after the end of a day before it is closed, and before a stopped turn of that day
/// is taken again (CON-53.4).
const DAY_CLOSE_WAIT: Duration = Duration::from_mins(10);

/// One day.
const ONE_DAY: Duration = Duration::from_hours(24);

/// The step of a cleaning turn that is due (CON-53.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CleaningDue {
    /// No step is due yet.
    NotYet,
    /// A `condemn`.
    Condemn,
    /// A `delete` of the list `condemned`, the one of the last `condemn`.
    Delete(ContentName),
}

/// Whether `period` has passed since the instant of `step`.
fn passed_since(clock: &dyn Clock, step: &Step, period: Duration) -> Result<bool, Failure> {
    let since = step_time(step).ok_or_else(corrupt)?;
    Ok(has_passed(clock, since, period))
}

/// Whether the next step of `snapshots` is due: when `every` has passed since the last step,
/// or when `records_after`, the records of the feeds after the positions of its snapshot,
/// reach `records_at_most` (`storage.snapshot_every`, `storage.snapshot_records`, CFG-5.8);
/// with no step, at once (CON-53.4).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the instant of the last step is not of the form of CON-1.12.
pub fn snapshots_due(
    clock: &dyn Clock,
    held: &HeldWork,
    every: Duration,
    records_after: u64,
    records_at_most: u64,
) -> Result<bool, Failure> {
    match held.state() {
        None => Ok(true),
        Some((step, _)) => {
            Ok(records_after >= records_at_most || passed_since(clock, step, every)?)
        }
    }
}

/// Whether a step of `day_close` of `day`, the day D after the last `day_closed` that the
/// caller found (STO-8.4), is due: once D has ended 10 minutes ago, when the last step's `day`
/// is not D, or is D and its instant is more than 10 minutes old (CON-53.4).
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when the instant of the last step is not of the form of CON-1.12;
/// [`Failure::internal`] when `day` is outside the years Ceyx writes.
pub fn day_close_due(clock: &dyn Clock, held: &HeldWork, day: &Date) -> Result<bool, Failure> {
    let ended = day_start(day)
        .and_then(|start| start + ONE_DAY)
        .ok_or_else(Failure::internal)?;
    if !has_passed(clock, ended, DAY_CLOSE_WAIT) {
        return Ok(false);
    }
    match held.state() {
        Some((step, WorkStep::DayClose { day: last })) if last == day => {
            passed_since(clock, step, DAY_CLOSE_WAIT)
        }
        _ => Ok(true),
    }
}

/// The step of `cleaning` that is due (CON-53.4): after a `condemn`, a `delete` with the same
/// list once `removal_wait` has passed since it; after a `delete`, a `condemn` once
/// `cleaning_every` has passed since the last `condemn`; with no step, a `condemn` at once.
///
/// # Errors
///
/// As [`super::read_work`] for the steps read back.
pub async fn cleaning_due(
    store: &dyn ObjectStore,
    clock: &dyn Clock,
    held: &HeldWork,
    removal_wait: Duration,
    cleaning_every: Duration,
) -> Result<CleaningDue, Failure> {
    let is_condemn = |said: &WorkStep| {
        matches!(
            said,
            WorkStep::Cleaning {
                phase: CleaningPhase::Condemn,
                ..
            }
        )
    };
    let Some((last, said)) = held.state() else {
        return Ok(CleaningDue::Condemn);
    };
    if let WorkStep::Cleaning {
        phase: CleaningPhase::Condemn,
        condemned,
    } = said
    {
        return Ok(if passed_since(clock, last, removal_wait)? {
            CleaningDue::Delete(*condemned)
        } else {
            CleaningDue::NotYet
        });
    }
    Ok(match back_until(store, held, is_condemn).await? {
        Some((condemn, _)) if !passed_since(clock, &condemn, cleaning_every)? => {
            CleaningDue::NotYet
        }
        _ => CleaningDue::Condemn,
    })
}

/// Whether a `start` of `verification` is due: when `every` has passed since the instant of the
/// last `start` (`storage.verify_every`, CFG-5.12); with no step, at once (CON-53.4).
///
/// # Errors
///
/// As [`super::read_work`] for the steps read back.
pub async fn verification_due(
    store: &dyn ObjectStore,
    clock: &dyn Clock,
    held: &HeldWork,
    every: Duration,
) -> Result<bool, Failure> {
    let is_start =
        |said: &WorkStep| matches!(said, WorkStep::Verification(VerificationPhase::Start));
    match back_until(store, held, is_start).await? {
        Some((start, _)) => passed_since(clock, &start, every),
        None => Ok(true),
    }
}
