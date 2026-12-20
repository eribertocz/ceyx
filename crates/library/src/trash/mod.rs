//! The trash bin: how long it keeps an item, and where an entry is in it (CON-16.8, CON-66,
//! ROL-5.4).

use std::time::Duration;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::Instant;
use ceyx_storage::tree::TrashTime;

/// The instant `now` as Ceyx writes it (CON-1.12).
///
/// # Errors
///
/// [`Failure::internal`] outside the years Ceyx writes.
pub fn instant_of(now: WallTime) -> Result<Instant, Failure> {
    now.rfc3339()
        .and_then(|text| Instant::parse(&text))
        .ok_or_else(Failure::internal)
}

/// When an item sent to the trash bin at `now` goes there and is removed: `now`, and `now` plus
/// `keep`, `keep.trash` (CFG-6.2, CON-16.8).
///
/// # Errors
///
/// [`Failure::internal`] when an instant is outside the years Ceyx writes.
pub fn trash_time(now: WallTime, keep: Duration) -> Result<TrashTime, Failure> {
    let kept = i128::try_from(keep.as_nanos()).map_err(|_| Failure::internal())?;
    let until = now
        .unix_nanoseconds()
        .checked_add(kept)
        .ok_or_else(Failure::internal)?;
    Ok(TrashTime {
        since: instant_of(now)?,
        until: instant_of(WallTime::from_unix_nanoseconds(until))?,
    })
}
