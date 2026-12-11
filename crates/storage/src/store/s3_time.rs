//! The times of the S3 client: the `x-amz-date` of a request (STO-4.13), the `Date` of an
//! answer in IMF-fixdate (STO-4.14) and the expiry of a temporary set (STO-4.19), all in UTC
//! on the proleptic Gregorian calendar.

use ceyx_clock_and_randomness::WallTime;

/// Nanoseconds in a second.
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;

/// Seconds in a day.
const SECONDS_PER_DAY: i64 = 86_400;

/// Days in a cycle of 400 years.
const DAYS_PER_ERA: i64 = 146_097;

/// Days from 0000-03-01 to 1970-01-01.
const EPOCH_SHIFT: i64 = 719_468;

/// The names of the days, from Sunday; 1970-01-01 was a Thursday.
const DAY_NAMES: [&[u8; 3]; 7] = [b"Sun", b"Mon", b"Tue", b"Wed", b"Thu", b"Fri", b"Sat"];

/// The weekday of 1970-01-01, counted from Sunday.
const EPOCH_WEEKDAY: i64 = 4;

/// The names of the months, from January.
const MONTH_NAMES: [&[u8; 3]; 12] = [
    b"Jan", b"Feb", b"Mar", b"Apr", b"May", b"Jun", b"Jul", b"Aug", b"Sep", b"Oct", b"Nov", b"Dec",
];

/// The length of an IMF-fixdate: `Sun, 06 Nov 1994 08:49:37 GMT`.
const IMF_FIXDATE_LENGTH: usize = 29;

/// A day of the calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CalendarDay {
    /// The year.
    year: i64,
    /// The month, 1 to 12.
    month: i64,
    /// The day of the month, from 1.
    of_month: i64,
}

/// The `x-amz-date` of `time`, `YYYYMMDD'T'HHMMSS'Z'`, its fraction of a second dropped;
/// `None` outside the years 0 to 9999.
pub(super) fn amz_date(time: WallTime) -> Option<String> {
    let seconds = i64::try_from(time.unix_nanoseconds().div_euclid(NANOSECONDS_PER_SECOND)).ok()?;
    let of_day = seconds.rem_euclid(SECONDS_PER_DAY);
    let day = day_of(seconds.div_euclid(SECONDS_PER_DAY));
    if !(0..=9999).contains(&day.year) {
        return None;
    }
    Some(format!(
        "{:04}{:02}{:02}T{:02}{:02}{:02}Z",
        day.year,
        day.month,
        day.of_month,
        of_day / 3600,
        of_day % 3600 / 60,
        of_day % 60
    ))
}

/// The instant of `text` when it is an IMF-fixdate of RFC 9110 with its right day name, and
/// only then.
pub(super) fn parse_imf_fixdate(text: &[u8]) -> Option<WallTime> {
    if text.len() != IMF_FIXDATE_LENGTH
        || &text[3..5] != b", "
        || text[7] != b' '
        || text[11] != b' '
        || text[16] != b' '
        || text[19] != b':'
        || text[22] != b':'
        || &text[25..] != b" GMT"
    {
        return None;
    }
    let month = MONTH_NAMES
        .iter()
        .position(|name| name[..] == text[8..11])?;
    let day = CalendarDay {
        year: digits(&text[12..16])?,
        month: i64::try_from(month).ok()? + 1,
        of_month: digits(&text[5..7])?,
    };
    let (hour, minute, second) = (
        digits(&text[17..19])?,
        digits(&text[20..22])?,
        digits(&text[23..25])?,
    );
    if !(1..=days_in_month(day)).contains(&day.of_month) || hour > 23 || minute > 59 || second > 60
    {
        return None;
    }
    let days = days_of(day);
    let weekday = usize::try_from((days + EPOCH_WEEKDAY).rem_euclid(7)).ok()?;
    if DAY_NAMES[weekday][..] != text[..3] {
        return None;
    }
    let seconds = days * SECONDS_PER_DAY + hour * 3600 + minute * 60 + second;
    Some(WallTime::from_unix_nanoseconds(
        i128::from(seconds) * NANOSECONDS_PER_SECOND,
    ))
}

/// The length of an expiry without its fraction: `2026-12-11T10:00:00`.
const EXPIRY_SECONDS_LENGTH: usize = 19;

/// The most digits of the fraction of a second of an expiry.
const LONGEST_FRACTION: usize = 9;

/// The instant of `text` when it is exactly `YYYY-MM-DDTHH:MM:SS`, then an optional fraction of
/// 1 to 9 digits after `.`, then `Z`, and names a day that exists (STO-4.19); `None` otherwise,
/// an offset other than `Z` included.
pub(super) fn parse_expiry(text: &[u8]) -> Option<WallTime> {
    let (whole, rest) = text.split_at_checked(EXPIRY_SECONDS_LENGTH)?;
    if [whole[4], whole[7], whole[10], whole[13], whole[16]] != *b"--T::" {
        return None;
    }
    let fraction = match rest {
        b"Z" => &[][..],
        [b'.', fraction_digits @ .., b'Z']
            if (1..=LONGEST_FRACTION).contains(&fraction_digits.len()) =>
        {
            fraction_digits
        }
        _ => return None,
    };
    let day = CalendarDay {
        year: digits(&whole[..4])?,
        month: digits(&whole[5..7])?,
        of_month: digits(&whole[8..10])?,
    };
    let (hour, minute, second) = (
        digits(&whole[11..13])?,
        digits(&whole[14..16])?,
        digits(&whole[17..19])?,
    );
    if !(1..=12).contains(&day.month)
        || !(1..=days_in_month(day)).contains(&day.of_month)
        || hour > 23
        || minute > 59
        || second > 60
    {
        return None;
    }
    let padding = u32::try_from(LONGEST_FRACTION - fraction.len()).ok()?;
    let nanoseconds = digits(fraction)? * 10_i64.pow(padding);
    let seconds = days_of(day) * SECONDS_PER_DAY + hour * 3600 + minute * 60 + second;
    Some(WallTime::from_unix_nanoseconds(
        i128::from(seconds) * NANOSECONDS_PER_SECOND + i128::from(nanoseconds),
    ))
}

/// The number written by the ASCII digits `text`, all of them digits.
fn digits(text: &[u8]) -> Option<i64> {
    text.iter().try_fold(0_i64, |number, byte| {
        byte.is_ascii_digit()
            .then(|| number * 10 + i64::from(byte - b'0'))
    })
}

/// The number of days in the month of `day`.
fn days_in_month(day: CalendarDay) -> i64 {
    match day.month {
        2 if is_leap(day.year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Whether `year` is a leap year.
fn is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// The day `days` after 1970-01-01.
fn day_of(days: i64) -> CalendarDay {
    let shifted = days + EPOCH_SHIFT;
    let era = shifted.div_euclid(DAYS_PER_ERA);
    let of_era = shifted - era * DAYS_PER_ERA;
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_from_march = (5 * of_year + 2) / 153;
    let day = of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 {
        month_from_march + 3
    } else {
        month_from_march - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    CalendarDay {
        year,
        month,
        of_month: day,
    }
}

/// The days from 1970-01-01 to `day`.
fn days_of(day: CalendarDay) -> i64 {
    let year = day.year - i64::from(day.month <= 2);
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month_from_march = (day.month + 9) % 12;
    let of_year = (153 * month_from_march + 2) / 5 + day.of_month - 1;
    let of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + of_year;
    era * DAYS_PER_ERA + of_era - EPOCH_SHIFT
}
