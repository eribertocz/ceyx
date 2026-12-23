//! Instants and days as steps and bodies write them (CON-1.12), read on the taker's clock
//! (STO-7.4, CON-53.4).

use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, WallTime};
use ceyx_contracts::generated::{Date, Instant};

use crate::sequence::Step;

/// Nanoseconds in one second.
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;

/// Seconds in one day.
const SECONDS_PER_DAY: i128 = 86_400;

/// The number `digits` writes in decimal, or `None` when one is not a digit.
fn number(digits: &[u8]) -> Option<i128> {
    digits.iter().try_fold(0_i128, |value, digit| {
        digit
            .is_ascii_digit()
            .then(|| value * 10 + i128::from(digit - b'0'))
    })
}

/// The days from 1970-01-01 to the civil day `year`-`month`-`day` of the proleptic Gregorian
/// calendar.
const fn days_from_civil(year: i128, month: i128, day: i128) -> i128 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month_from_march = (month + 9) % 12;
    let day_of_year = (153 * month_from_march + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The first instant of the UTC day `date`.
pub(crate) fn day_start(date: &Date) -> Option<WallTime> {
    let text = date.as_str().as_bytes();
    let days = days_from_civil(
        number(text.get(0..4)?)?,
        number(text.get(5..7)?)?,
        number(text.get(8..10)?)?,
    );
    Some(WallTime::from_unix_nanoseconds(
        days * SECONDS_PER_DAY * NANOSECONDS_PER_SECOND,
    ))
}

/// The instant `instant` writes, of the form of CON-1.12: a UTC day, a time to the second and
/// 0 to 9 digits of fraction. `None` for another form.
#[must_use]
pub fn wall_time_of(instant: &Instant) -> Option<WallTime> {
    let text = instant.as_str().as_bytes();
    let start = Date::parse(instant.as_str().get(..10)?).and_then(|date| day_start(&date))?;
    let seconds = number(text.get(11..13)?)? * 3_600
        + number(text.get(14..16)?)? * 60
        + number(text.get(17..19)?)?;
    let digits = text.get(20..text.len().checked_sub(1)?).unwrap_or_default();
    let fraction = number(digits)? * 10_i128.pow(9 - u32::try_from(digits.len()).ok()?);
    Some(WallTime::from_unix_nanoseconds(
        start.unix_nanoseconds() + seconds * NANOSECONDS_PER_SECOND + fraction,
    ))
}

/// The instant of `step` (CON-37.2), or `None` when it is not of the form of CON-1.12, which
/// the reading of a step excludes.
pub(crate) fn step_time(step: &Step) -> Option<WallTime> {
    wall_time_of(&step.document().at)
}

/// Whether `period` has passed since `since` on `clock`: its wall time is at or after
/// `since` plus `period`.
pub(crate) fn has_passed(clock: &dyn Clock, since: WallTime, period: Duration) -> bool {
    (since + period).is_some_and(|end| clock.wall_time() >= end)
}
