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

/// Whether `text` has the form of an RFC 3339 instant with an offset.
pub(crate) fn is_instant(text: &str) -> bool {
    let bytes = text.as_bytes();
    let form = b"dddd-dd-ddTdd:dd:dd";
    let starts = bytes.len() > form.len()
        && form
            .iter()
            .zip(bytes)
            .all(|(expected, byte)| match expected {
                b'd' => byte.is_ascii_digit(),
                other => other == byte,
            });
    let rest = text.get(form.len()..).unwrap_or_default();
    let offset = rest.strip_prefix('.').map_or(rest, |digits| {
        digits.trim_start_matches(|c: char| c.is_ascii_digit())
    });
    let is_offset = |text: &str| {
        matches!(text.as_bytes(), [b'+' | b'-', a, b, b':', c, d]
            if [a, b, c, d].into_iter().all(u8::is_ascii_digit))
    };
    starts && (offset == "Z" || is_offset(offset))
}
