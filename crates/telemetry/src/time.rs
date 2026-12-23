//! The times of telemetry: the member `timestamp` of a log line, RFC 3339 in UTC with
//! milliseconds (REL-4.6), and the time of an OTLP record or span.

use std::time::SystemTime;

use ceyx_clock_and_randomness::WallTime;

/// The last nanosecond of the year 9999.
const LAST_NANOSECOND: i128 = 253_402_300_799_999_999_999;
/// The nanoseconds of the step of the coarsest `SystemTime` of the four platforms, that of
/// Windows.
const SYSTEM_TIME_STEP: i128 = 100;
/// The latest time OTLP can hold: 64 bits of nanoseconds since 1970.
const LATEST_OTLP_NANOSECOND: i128 = u64::MAX as i128;
/// Milliseconds in a second.
const MILLISECONDS_PER_SECOND: u64 = 1_000;
/// Seconds in a minute.
const SECONDS_PER_MINUTE: u64 = 60;
/// Minutes in an hour.
const MINUTES_PER_HOUR: u64 = 60;
/// Seconds in a day.
const SECONDS_PER_DAY: u64 = 86_400;
/// The days from 0000-03-01 to 1970-01-01.
const DAYS_FROM_MARCH_ZERO_TO_1970: u64 = 719_468;
/// The days of a 400-year era of the Gregorian calendar.
const DAYS_PER_ERA: u64 = 146_097;

/// `wall_time`, or the nearest end of the years 1970 to 9999 when it is outside them.
fn within_years(wall_time: WallTime) -> WallTime {
    WallTime::from_unix_nanoseconds(wall_time.unix_nanoseconds().clamp(0, LAST_NANOSECOND))
}

/// `wall_time` as OTLP holds it: within the years of a line and 64 bits, down to the step that the
/// `SystemTime` of every platform keeps, so that the same bytes leave on the four (ENG-4.1).
pub(crate) fn otlp_time(wall_time: WallTime) -> Option<SystemTime> {
    let nanoseconds = within_years(wall_time)
        .unix_nanoseconds()
        .min(LATEST_OTLP_NANOSECOND);
    WallTime::from_unix_nanoseconds(nanoseconds - nanoseconds % SYSTEM_TIME_STEP).system_time()
}

/// `wall_time` as `YYYY-MM-DDTHH:MM:SS.mmmZ`, the nearest end of the years 1970 to 9999 when it
/// is outside them.
pub(crate) fn format_time(wall_time: WallTime) -> String {
    let milliseconds = within_years(wall_time).unix_milliseconds();
    // Inside those years, so it always fits.
    let milliseconds = u64::try_from(milliseconds).unwrap_or_default();
    let millisecond = milliseconds % MILLISECONDS_PER_SECOND;
    let seconds = milliseconds / MILLISECONDS_PER_SECOND;
    let (year, month, day) = civil_from_days(seconds / SECONDS_PER_DAY);
    let second_of_day = seconds % SECONDS_PER_DAY;
    let second = second_of_day % SECONDS_PER_MINUTE;
    let minute = second_of_day / SECONDS_PER_MINUTE % MINUTES_PER_HOUR;
    let hour = second_of_day / SECONDS_PER_MINUTE / MINUTES_PER_HOUR;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millisecond:03}Z")
}

/// The year, month and day of the proleptic Gregorian calendar `days` after 1970-01-01: the
/// inverse of "days from civil", for days on or after 1970-01-01.
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let shifted = days + DAYS_FROM_MARCH_ZERO_TO_1970;
    let era = shifted / DAYS_PER_ERA;
    let day_of_era = shifted % DAYS_PER_ERA;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 {
        month_from_march + 3
    } else {
        month_from_march - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    (year, month, day)
}
