//! The instants of Accipiter, written in UTC (CON-9.12).

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::generated::Instant;

/// The characters of a date.
const DATE_LENGTH: usize = 10;

/// The characters of a date and a time to the second, without its offset.
const SECONDS_LENGTH: usize = 19;

/// The nanoseconds of a second.
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;

/// The seconds of a day.
const SECONDS_PER_DAY: i128 = 86_400;

/// The instant of `text`, RFC 3339 with `Z` or an offset, in UTC and with its fraction as it was
/// written; `None` when it is not one.
pub(crate) fn in_utc(text: &str) -> Option<Instant> {
    let (local, offset) = if let Some(local) = text.strip_suffix('Z') {
        (local, 0)
    } else {
        let (local, offset) = text.split_at_checked(text.len().checked_sub(6)?)?;
        (local, offset_seconds(offset)?)
    };
    // Its form, but for the days a month does not have.
    Instant::parse(&format!("{local}Z"))?;
    let (seconds, fraction) = local.split_at(SECONDS_LENGTH);
    let days = days_since_epoch(
        number(seconds, 0, 4)?,
        number(seconds, 5, 7)?,
        number(seconds, 8, 10)?,
    );
    let time =
        number(seconds, 11, 13)? * 3_600 + number(seconds, 14, 16)? * 60 + number(seconds, 17, 19)?;
    let as_if_utc = written(days * SECONDS_PER_DAY + time)?;
    if as_if_utc[..DATE_LENGTH] != seconds[..DATE_LENGTH] {
        return None;
    }
    let utc = written(days * SECONDS_PER_DAY + time - offset)?;
    Instant::parse(&format!("{}{fraction}Z", &utc[..SECONDS_LENGTH]))
}

/// The seconds of `offset`, `+HH:MM` or `-HH:MM`.
fn offset_seconds(offset: &str) -> Option<i128> {
    let sign = match offset.as_bytes() {
        [b'+', _, _, b':', _, _] => 1,
        [b'-', _, _, b':', _, _] => -1,
        _ => return None,
    };
    let (hours, minutes) = (number(offset, 1, 3)?, number(offset, 4, 6)?);
    (hours < 24 && minutes < 60).then_some(sign * (hours * 3_600 + minutes * 60))
}

/// The number of the digits of `text` from `start` to `end`.
fn number(text: &str, start: usize, end: usize) -> Option<i128> {
    let digits = text.get(start..end)?;
    let is_number = digits.bytes().all(|byte| byte.is_ascii_digit());
    is_number.then(|| digits.parse().ok())?
}

/// The instant `seconds` after 1970-01-01T00:00:00Z as Ceyx writes one.
fn written(seconds: i128) -> Option<String> {
    WallTime::from_unix_nanoseconds(seconds * NANOSECONDS_PER_SECOND).rfc3339()
}

/// The days from 1970-01-01 to a day of the proleptic Gregorian calendar, counted in years that
/// start on March 1.
const fn days_since_epoch(year: i128, month: i128, day: i128) -> i128 {
    let (year, month) = if month > 2 {
        (year, month - 3)
    } else {
        (year - 1, month + 9)
    };
    let leap_days = year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400);
    year * 365 + leap_days + (153 * month + 2) / 5 + day - 1 - 719_468
}
