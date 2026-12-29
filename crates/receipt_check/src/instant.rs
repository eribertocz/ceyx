//! The instants of a receipt and of a key (RFC 3339), which Accipiter writes in UTC or with an
//! offset.

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::generated::Instant;

use crate::civil::{day_number, number, second_of_day};

/// The nanoseconds of a second.
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;

/// The instant `text` writes; `None` when it is not one of RFC 3339.
pub(crate) fn wall_time(text: &str) -> Option<WallTime> {
    let (local, offset) = if let Some(local) = text.strip_suffix('Z') {
        (local, 0)
    } else {
        let (local, offset) = text.split_at_checked(text.len().checked_sub(6)?)?;
        (local, offset_seconds(offset)?)
    };
    let (day, time) = local.split_once('T')?;
    let (time, fraction) = time.split_once('.').unwrap_or((time, "0"));
    if day.len() != 10 || time.len() != 8 {
        return None;
    }
    let seconds = day_number(day)? * 86_400 + second_of_day(time)? - offset;
    let scale = 9_u32.checked_sub(u32::try_from(fraction.len()).ok()?)?;
    let nanoseconds = i128::from(number(fraction)?) * 10_i128.pow(scale);
    Some(WallTime::from_unix_nanoseconds(
        i128::from(seconds) * NANOSECONDS_PER_SECOND + nanoseconds,
    ))
}

/// The seconds of `text`, `+HH:MM` or `-HH:MM`.
fn offset_seconds(text: &str) -> Option<i64> {
    let (sign, time) = match text.split_at_checked(1)? {
        ("+", time) => (1, time),
        ("-", time) => (-1, time),
        _ => return None,
    };
    second_of_day(&format!("{time}:00")).map(|seconds| sign * seconds)
}

/// The instant `text` as the contracts of Ceyx write one: unchanged when it already has that form,
/// and in UTC when it has an offset (CON-1.12).
pub(crate) fn contract_instant(text: &str) -> Option<Instant> {
    let time = wall_time(text)?;
    Instant::parse(text).or_else(|| Instant::parse(&time.rfc3339()?))
}
