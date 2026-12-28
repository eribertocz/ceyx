//! The instants of the laboratory, as Accipiter writes them: RFC 3339 in UTC.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ceyx_perf_fixtures::dates;

/// The seconds of a day.
const DAY: u64 = 86_400;

/// The time since 1970-01-01T00:00:00Z.
pub(crate) fn now() -> Duration {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}

/// The instant `since` after 1970-01-01T00:00:00Z, to the second.
fn to_the_second(since: Duration) -> String {
    let seconds = since.as_secs();
    let day = i32::try_from(seconds / DAY).unwrap_or(i32::MAX);
    let of_day = seconds % DAY;
    format!(
        "{}T{:02}:{:02}:{:02}",
        dates::written(day),
        of_day / 3_600,
        of_day / 60 % 60,
        of_day % 60
    )
}

/// The instant `since` after 1970-01-01T00:00:00Z, with whole seconds.
pub(crate) fn with_seconds(since: Duration) -> String {
    format!("{}Z", to_the_second(since))
}

/// The instant `since` after 1970-01-01T00:00:00Z, with six digits of the second.
pub(crate) fn with_microseconds(since: Duration) -> String {
    format!("{}.{:06}Z", to_the_second(since), since.subsec_micros())
}

/// Whether `text` is an RFC 3339 instant with an offset, of a day and an hour that exist.
pub(crate) fn is_instant(text: &str) -> bool {
    let number = |from: usize, to: usize| -> Option<i32> {
        let digits = text.get(from..to)?;
        let is_number = digits.bytes().all(|byte| byte.is_ascii_digit());
        is_number.then(|| digits.parse().ok())?
    };
    let separators = [(4, "-"), (7, "-"), (10, "T"), (13, ":"), (16, ":")];
    if separators
        .iter()
        .any(|(place, separator)| text.get(*place..place + 1) != Some(*separator))
    {
        return false;
    }
    let (Some(year), Some(month @ 1..=12), Some(day @ 1..=31)) =
        (number(0, 4), number(5, 7), number(8, 10))
    else {
        return false;
    };
    // A day that does not exist is written as another one.
    let is_day =
        text.get(..10) == Some(&*dates::written(dates::days_since_epoch(year, month, day)));
    let is_time = number(11, 13).is_some_and(|hour| hour < 24)
        && number(14, 16).is_some_and(|minute| minute < 60)
        // The second 60 is a leap one.
        && number(17, 19).is_some_and(|second| second <= 60);
    is_day && is_time && is_offset(text.get(19..).unwrap_or_default())
}

/// Whether `text` is the end of an instant: its fraction, if it has one, and its offset.
fn is_offset(text: &str) -> bool {
    let offset = match text.strip_prefix('.') {
        None => text,
        Some(fraction) => {
            let offset = fraction.trim_start_matches(|digit: char| digit.is_ascii_digit());
            if offset.len() == fraction.len() {
                return false;
            }
            offset
        }
    };
    let within = |tens: &u8, units: &u8, most: u8| {
        tens.is_ascii_digit() && units.is_ascii_digit() && (tens - b'0') * 10 + units - b'0' < most
    };
    match offset.as_bytes() {
        b"Z" => true,
        [b'+' | b'-', a, b, b':', c, d] => within(a, b, 24) && within(c, d, 60),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::is_instant;

    #[test]
    fn prf_2_12_an_instant_is_one_that_exists_with_its_offset() {
        for right in [
            "2026-11-28T08:00:00-04:00",
            "2028-02-29T23:59:60.123456Z",
            "2026-11-28T12:00:00Z",
        ] {
            assert!(is_instant(right), "{right}");
        }
        for wrong in [
            "abc",
            "",
            "2026-11-28",
            "2026-11-28T12:00:00",
            "2026-02-29T12:00:00Z",
            "2026-13-01T12:00:00Z",
            "2026-11-28T24:00:00Z",
            "2026-11-28T12:00:00.Z",
            "2026-11-28T12:00:00+25:00",
            "2026-11-28T12:00:00+0400",
            "2026-11-28T12:00:0é",
        ] {
            assert!(!is_instant(wrong), "{wrong}");
        }
    }
}
