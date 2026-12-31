//! The values of a result as Accipiter writes them in `json` (Accipiter `contracts/result.md`, the
//! table of the types), one form for each value, so that who reads one can compare it with what it
//! read.

use std::fmt::Write as _;

use ceyx_contracts::document::{AccipiterNumber, AccipiterValue};

/// The largest integer written as a number: 2^53 − 1.
const LARGEST_NUMBER: i64 = 9_007_199_254_740_991;

/// The microseconds of a day.
const MICROSECONDS_PER_DAY: i64 = 86_400_000_000;

/// The seconds of a day.
const SECONDS_PER_DAY: i64 = 86_400;

/// The digits of base64 (RFC 4648, section 4).
const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// An integer: a number up to 2^53 − 1 without its sign, and the text of its digits above.
///
/// ```
/// use ceyx_arrow::written::integer;
/// use ceyx_contracts::document::AccipiterValue;
///
/// let large = AccipiterValue::Text("-9007199254740992".to_owned());
/// assert_eq!(integer(-9_007_199_254_740_992), large);
/// ```
#[must_use]
pub fn integer(value: i128) -> AccipiterValue {
    let small = i64::try_from(value)
        .ok()
        .filter(|small| small.unsigned_abs() <= LARGEST_NUMBER.unsigned_abs());
    #[expect(
        clippy::cast_precision_loss,
        reason = "an integer up to 2^53 - 1 is a binary64 value exactly"
    )]
    small
        .and_then(|small| AccipiterNumber::new(small as f64))
        .map_or_else(
            || AccipiterValue::Text(value.to_string()),
            AccipiterValue::Number,
        )
}

/// A decimal of `scale` digits after the point.
///
/// ```
/// use ceyx_arrow::written::decimal;
///
/// assert_eq!(decimal(-5, 2), "-0.05");
/// assert_eq!(decimal(98_765_400, 2), "987654.00");
/// assert_eq!(decimal(7, 0), "7");
/// ```
#[must_use]
pub fn decimal(unscaled: i128, scale: u8) -> String {
    let scale = usize::from(scale);
    let digits = format!("{:0>width$}", unscaled.unsigned_abs(), width = scale + 1);
    let (whole, fraction) = digits.split_at(digits.len() - scale);
    let sign = if unscaled < 0 { "-" } else { "" };
    let point = if scale == 0 { "" } else { "." };
    format!("{sign}{whole}{point}{fraction}")
}

/// A float: a number, or the text of a value JSON has no number for.
///
/// ```
/// use ceyx_arrow::written::float;
/// use ceyx_contracts::document::AccipiterValue;
///
/// assert_eq!(float(f64::NEG_INFINITY), AccipiterValue::Text("-Infinity".to_owned()));
/// ```
#[must_use]
pub fn float(value: f64) -> AccipiterValue {
    AccipiterNumber::new(value).map_or_else(
        || {
            let text = if value.is_nan() {
                "NaN"
            } else if value.is_sign_negative() {
                "-Infinity"
            } else {
                "Infinity"
            };
            AccipiterValue::Text(text.to_owned())
        },
        AccipiterValue::Number,
    )
}

/// Bytes, in base64 with padding.
///
/// ```
/// use ceyx_arrow::written::binary;
///
/// assert_eq!(binary(&[0x00, 0xff, 0x10, 0x01]), "AP8QAQ==");
/// ```
#[must_use]
pub fn binary(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let byte = |place: usize| u32::from(group.get(place).copied().unwrap_or(0));
        let bits = byte(0) << 16 | byte(1) << 8 | byte(2);
        for (place, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if place > group.len() {
                text.push('=');
            } else {
                text.push(char::from(BASE64[(bits >> shift & 0x3F) as usize]));
            }
        }
    }
    text
}

/// A UUID, in its canonical text.
///
/// ```
/// use ceyx_arrow::written::uuid;
///
/// assert_eq!(uuid([0xAB; 16]), "abababab-abab-abab-abab-abababababab");
/// ```
#[must_use]
pub fn uuid(bytes: [u8; 16]) -> String {
    let mut text = String::with_capacity(36);
    for (place, byte) in bytes.into_iter().enumerate() {
        if matches!(place, 4 | 6 | 8 | 10) {
            text.push('-');
        }
        // Writing to a `String` never fails.
        let _ = write!(text, "{byte:02x}");
    }
    text
}

/// The day `days` after 1970-01-01, in the proleptic Gregorian calendar.
///
/// ```
/// use ceyx_arrow::written::date;
///
/// assert_eq!(date(-1), "1969-12-31");
/// ```
#[must_use]
pub fn date(days: i32) -> String {
    day_text(i64::from(days))
}

/// The time `microseconds` after midnight; `None` outside a day.
///
/// ```
/// use ceyx_arrow::written::time;
///
/// assert_eq!(time(30_600_000_007).as_deref(), Some("08:30:00.000007"));
/// assert_eq!(time(-1), None);
/// ```
#[must_use]
pub fn time(microseconds: i64) -> Option<String> {
    (0..MICROSECONDS_PER_DAY)
        .contains(&microseconds)
        .then(|| time_text(microseconds / 1_000_000, microseconds % 1_000_000, 6))
}

/// The timestamp `value` units after 1970-01-01T00:00:00, where a second has `fraction` digits of
/// them, with `Z` when it is `zoned`.
///
/// ```
/// use ceyx_arrow::written::timestamp;
///
/// assert_eq!(timestamp(-1, 0, true), "1969-12-31T23:59:59Z");
/// assert_eq!(timestamp(5, 9, false), "1970-01-01T00:00:00.000000005");
/// ```
#[must_use]
pub fn timestamp(value: i64, fraction: u32, zoned: bool) -> String {
    let units = 10_i64.saturating_pow(fraction);
    let seconds = value.div_euclid(units);
    let day = day_text(seconds.div_euclid(SECONDS_PER_DAY));
    let time = time_text(
        seconds.rem_euclid(SECONDS_PER_DAY),
        value.rem_euclid(units),
        fraction,
    );
    let zone = if zoned { "Z" } else { "" };
    format!("{day}T{time}{zone}")
}

/// An interval.
///
/// ```
/// use ceyx_arrow::written::interval;
/// use ceyx_contracts::document::AccipiterValue;
///
/// let AccipiterValue::Object(members) = interval(1, -2, 3) else {
///     unreachable!("an interval is an object");
/// };
/// assert_eq!(members[2].1, AccipiterValue::Text("3".to_owned()));
/// ```
#[must_use]
pub fn interval(months: i32, days: i32, nanoseconds: i64) -> AccipiterValue {
    AccipiterValue::Object(vec![
        ("months".to_owned(), integer(i128::from(months))),
        ("days".to_owned(), integer(i128::from(days))),
        (
            "nanoseconds".to_owned(),
            AccipiterValue::Text(nanoseconds.to_string()),
        ),
    ])
}

/// The time `seconds` after midnight and `fraction` of the next one, in `digits` digits.
fn time_text(seconds: i64, fraction: i64, digits: u32) -> String {
    let mut text = format!(
        "{:02}:{:02}:{:02}",
        seconds / 3_600,
        seconds % 3_600 / 60,
        seconds % 60
    );
    if digits > 0 {
        let _ = write!(text, ".{fraction:0width$}", width = digits as usize);
    }
    text
}

/// The day `days` after 1970-01-01, counted in eras of 400 years that start on March 1.
fn day_text(days: i64) -> String {
    let from_year_zero = days + 719_468;
    let era = from_year_zero.div_euclid(146_097);
    let day_of_era = from_year_zero.rem_euclid(146_097);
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
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}
