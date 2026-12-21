//! The days past their keeping time (CON-15.5, STO-8.5): removed whole, every chain of a day
//! with its joined day, once the digests close it. The digests are never removed.

use std::collections::BTreeSet;

use ceyx_clock_and_randomness::{Clock, WallTime};
use ceyx_contracts::document::{
    ContractName, ContractVersion, DocumentLimits, MaxDepth, MaxDocumentBytes, canonical_bytes,
    read_document,
};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::read_activity_joined;
use ceyx_storage::sequence::{StepNumber, StepRead, read_step};
use ceyx_storage::store::{ObjectName, ObjectStore};
use ceyx_text::normalization::is_nfc;

use super::digest::{day_of_digest, read_digests};
use super::join::{is_whole_joined, joined_sequence};
use crate::chain::failures::corrupt;
use crate::chain::records::Day;

/// The shortest keeping time, in days (CON-15.5).
const SHORTEST_KEEPING: u32 = 30;

/// The nanoseconds of a day.
const DAY: i128 = 86_400_000_000_000;

/// The most canonical bytes of a joined day: 1 MB (CON-57.3).
const MOST_JOINED_BYTES: u64 = 1_000_000;

/// The greatest depth of a joined day (CON-57.3).
const DEEPEST_JOINED: u32 = 3;

/// How long records are kept, in days: 30 or more (CON-15.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeepingTime(u32);

impl KeepingTime {
    /// The keeping time of `days`, or `None` under 30.
    #[must_use]
    pub const fn new(days: u32) -> Option<Self> {
        if days < SHORTEST_KEEPING {
            None
        } else {
            Some(Self(days))
        }
    }
}

/// A day past its keeping time, to be removed whole (STO-8.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpiredDay {
    /// The day, `YYYY-MM-DD`.
    pub day: String,
    /// Every object under `activity/<day>/`: its chains and its joined day.
    pub names: Vec<ObjectName>,
    /// The records of the day, the `count` of its joined day: the `count` of `records_removed`.
    pub records: i64,
}

/// The days past `keeping` on the clock `clock`, in order (CON-15.5, STO-8.5): a day is past
/// when it ended more than `keeping` days before the UTC day of the clock, and it is removed
/// only once the digests close it and its joined day exists, so never a part of a chain. The
/// cleaning work removes their objects (STO-9) and records `records_removed`.
///
/// # Errors
///
/// `CYX_STO_CORRUPT` when a digest or a joined day is damaged; [`Failure::internal`] when the
/// clock is outside the years 0000 to 9999; the failure of the store.
pub async fn expired_days(
    store: &dyn ObjectStore,
    clock: &dyn Clock,
    keeping: KeepingTime,
) -> Result<Vec<ExpiredDay>, Failure> {
    let cutoff = cutoff(clock.wall_time(), keeping)?;
    let closed: BTreeSet<Day> = read_digests(store)
        .await?
        .iter()
        .filter_map(|(_, record)| day_of_digest(record))
        .collect();
    let mut expired = Vec::new();
    for day in closed.into_iter().filter(|day| *day < cutoff) {
        let Some(records) = joined_count(store, &day).await? else {
            continue;
        };
        let names = store.list(&format!("activity/{}/", day.as_str())).await?;
        if names.is_empty() {
            continue;
        }
        expired.push(ExpiredDay {
            day: day.as_str().to_owned(),
            names,
            records,
        });
    }
    Ok(expired)
}

/// The first day kept: the UTC day of `now` less `keeping` days.
fn cutoff(now: WallTime, keeping: KeepingTime) -> Result<Day, Failure> {
    let then =
        WallTime::from_unix_nanoseconds(now.unix_nanoseconds() - i128::from(keeping.0) * DAY);
    let text = then.rfc3339().ok_or_else(Failure::internal)?;
    Day::parse(text.get(..10).ok_or_else(Failure::internal)?).ok_or_else(Failure::internal)
}

/// The `count` of the joined day of `day`, or `None` when it has none.
async fn joined_count(store: &dyn ObjectStore, day: &Day) -> Result<Option<i64>, Failure> {
    let StepRead::Found(step) = read_step(store, &joined_sequence(day)?, StepNumber::FIRST).await?
    else {
        return Ok(None);
    };
    let body = step.document().body.as_ref().ok_or_else(corrupt)?;
    let limits = DocumentLimits {
        bytes: MaxDocumentBytes::new(MOST_JOINED_BYTES).ok_or_else(Failure::internal)?,
        depth: MaxDepth::new(DEEPEST_JOINED).ok_or_else(Failure::internal)?,
    };
    let versions = [ContractVersion::parse("1.0.0").ok_or_else(Failure::internal)?];
    let read = read_document(
        &canonical_bytes(&body.as_read),
        ContractName::ActivityJoined,
        &versions,
        limits,
        &is_nfc,
    )
    .map_err(|_| corrupt())?;
    let joined = read_activity_joined(&read).map_err(|_| corrupt())?;
    if !is_whole_joined(&joined, day) {
        return Err(corrupt());
    }
    Ok(Some(joined.count.get()))
}
