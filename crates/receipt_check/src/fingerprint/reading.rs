//! The values of a result read from the texts Accipiter writes. A text is taken only when it is the
//! one Accipiter writes for the value it gives: each value has one text, so that no change of a text
//! goes unseen.

use ceyx_arrow::written;
use ceyx_contracts::document::AccipiterValue;

use crate::civil::{day_number, number, second_of_day};

/// The largest integer written as a number: 2^53 − 1.
const LARGEST_NUMBER: f64 = 9_007_199_254_740_991.0;

/// The integer `value` writes, of up to 64 bits or a small one of 128.
pub(super) fn integer(value: &AccipiterValue) -> Option<i128> {
    match value {
        AccipiterValue::Number(number) => {
            let number = number.get();
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a whole number up to 2^53 - 1 is an integer exactly"
            )]
            (number.fract() == 0.0 && number.abs() <= LARGEST_NUMBER).then_some(number as i128)
        }
        AccipiterValue::Text(text) => {
            let integer = text.parse().ok()?;
            (written::integer(integer) == *value).then_some(integer)
        }
        _ => None,
    }
}

/// The 32 bytes, in network order, of the integer of 128 bits `value` writes, with sign or without.
pub(super) fn wide_integer(value: &AccipiterValue) -> Option<[u8; 32]> {
    let (sign, low) = if let Some(integer) = integer(value) {
        let sign = if integer < 0 { 0xFF } else { 0x00 };
        (sign, integer.to_be_bytes())
    } else {
        let AccipiterValue::Text(text) = value else {
            return None;
        };
        // Above the largest one with sign.
        let integer: u128 = text.parse().ok()?;
        if integer.to_string() != *text || i128::try_from(integer).is_ok() {
            return None;
        }
        (0x00, integer.to_be_bytes())
    };
    let mut bytes = [sign; 32];
    bytes[16..].copy_from_slice(&low);
    Some(bytes)
}

/// The decimal `text`, of `scale` digits after the point, without its point.
pub(super) fn decimal(text: &str, scale: u8) -> Option<i128> {
    let digits: String = text.chars().filter(|character| *character != '.').collect();
    let unscaled = digits.parse().ok()?;
    (written::decimal(unscaled, scale) == text).then_some(unscaled)
}

/// The float `value` writes.
pub(super) fn float(value: &AccipiterValue) -> Option<f64> {
    match value {
        AccipiterValue::Number(number) => Some(number.get()),
        AccipiterValue::Text(text) => match text.as_str() {
            "NaN" => Some(f64::NAN),
            "Infinity" => Some(f64::INFINITY),
            "-Infinity" => Some(f64::NEG_INFINITY),
            _ => None,
        },
        _ => None,
    }
}

/// The bytes `text` writes in base64 with padding.
pub(super) fn binary(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    let (mut group, mut bits) = (0_u32, 0_u32);
    for digit in text.trim_end_matches('=').bytes() {
        group = group << 6 | u32::from(base64_digit(digit)?);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push(u8::try_from(group >> bits & 0xFF).ok()?);
        }
    }
    (written::binary(&bytes) == text).then_some(bytes)
}

/// The value of one digit of base64.
const fn base64_digit(digit: u8) -> Option<u8> {
    match digit {
        b'A'..=b'Z' => Some(digit - b'A'),
        b'a'..=b'z' => Some(digit - b'a' + 26),
        b'0'..=b'9' => Some(digit - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

/// The 16 bytes of the UUID `text`.
pub(super) fn uuid(text: &str) -> Option<[u8; 16]> {
    let digits: String = text.chars().filter(|character| *character != '-').collect();
    let bytes = u128::from_str_radix(&digits, 16).ok()?.to_be_bytes();
    (written::uuid(bytes) == text).then_some(bytes)
}

/// The days from 1970-01-01 to the day `text`.
pub(super) fn date(text: &str) -> Option<i32> {
    let days = i32::try_from(day_number(text)?).ok()?;
    (written::date(days) == text).then_some(days)
}

/// The microseconds from midnight to the time `text`.
pub(super) fn time(text: &str) -> Option<i64> {
    let (clock, fraction) = text.split_once('.')?;
    let microseconds = second_of_day(clock)? * 1_000_000 + number(fraction)?;
    (written::time(microseconds).as_deref() == Some(text)).then_some(microseconds)
}

/// The units from 1970-01-01T00:00:00 to the timestamp `text`, where a second has `fraction` digits
/// of them, and which is an instant in UTC when it is `zoned`.
pub(super) fn timestamp(text: &str, fraction: u32, zoned: bool) -> Option<i64> {
    let local = text.strip_suffix('Z').unwrap_or(text);
    let (day, clock) = local.split_once('T')?;
    let (clock, after) = clock.split_once('.').unwrap_or((clock, "0"));
    let seconds = day_number(day)?
        .checked_mul(86_400)?
        .checked_add(second_of_day(clock)?)?;
    // With 128 bits: the first timestamps of nanoseconds have a first second that does not fit.
    let value = i128::from(seconds) * 10_i128.pow(fraction) + i128::from(number(after)?);
    let value = i64::try_from(value).ok()?;
    (written::timestamp(value, fraction, zoned) == text).then_some(value)
}

/// The months, the days and the nanoseconds of the interval `value`.
pub(super) fn interval(value: &AccipiterValue) -> Option<(i32, i32, i64)> {
    let AccipiterValue::Object(members) = value else {
        return None;
    };
    let member = |name: &str| {
        let mut named = members.iter().filter(|(member, _)| member == name);
        named.next().map(|(_, value)| value)
    };
    let months = i32::try_from(integer(member("months")?)?).ok()?;
    let days = i32::try_from(integer(member("days")?)?).ok()?;
    let AccipiterValue::Text(text) = member("nanoseconds")? else {
        return None;
    };
    let nanoseconds: i64 = text.parse().ok()?;
    (members.len() == 3 && nanoseconds.to_string() == *text).then_some((months, days, nanoseconds))
}
