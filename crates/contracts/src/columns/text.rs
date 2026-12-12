//! The forms of the strings of the values of Accipiter (CON-1.27): large integers, decimals,
//! base64, UUIDs, dates, times and timestamps.

/// The digits of 2^53 − 1, the largest integer written as a number.
const LARGEST_SAFE_INTEGER: &str = "9007199254740991";

/// The length of a canonical UUID.
const UUID_LENGTH: usize = 36;

/// The positions of the hyphens of a canonical UUID.
const UUID_HYPHENS: [usize; 4] = [8, 13, 18, 23];

/// The length of `YYYY-MM-DD`.
const DATE_LENGTH: usize = 10;

/// The length of `HH:MM:SS`.
const CLOCK_LENGTH: usize = 8;

/// The digits of the fraction of a `time`.
const TIME_FRACTION_DIGITS: usize = 6;

/// The most `=` at the end of base64 with padding.
const MOST_PADDING: usize = 2;

/// Whether `text` is one or more of `0` to `9`.
pub(super) fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether `text` is decimal digits, with a leading `-` when negative and no leading zero,
/// whose absolute value is more than 2^53 − 1.
pub(super) fn is_large_integer(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let larger = digits.len() > LARGEST_SAFE_INTEGER.len()
        || (digits.len() == LARGEST_SAFE_INTEGER.len() && digits > LARGEST_SAFE_INTEGER);
    is_digits(digits) && !digits.starts_with('0') && larger
}

/// Whether `text` is a decimal string with exactly `scale` digits after the point and none when
/// `scale` is 0, at most `precision` digits in all (a lone `0` before the point is not one), no
/// leading zero before a non-zero integer part and a leading `-` only when negative.
pub(super) fn is_decimal(text: &str, precision: usize, scale: usize) -> bool {
    let (negative, unsigned) = match text.strip_prefix('-') {
        Some(unsigned) => (true, unsigned),
        None => (false, text),
    };
    let (whole, fraction) = match unsigned.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (unsigned, None),
    };
    let fraction_valid = match fraction {
        None => scale == 0,
        Some(fraction) => scale > 0 && fraction.len() == scale && is_digits(fraction),
    };
    let whole_digits = if whole == "0" { 0 } else { whole.len() };
    let is_zero = unsigned.bytes().all(|byte| byte == b'0' || byte == b'.');
    is_digits(whole)
        && (whole == "0" || !whole.starts_with('0'))
        && fraction_valid
        && whole_digits.saturating_add(scale) <= precision
        && !(negative && is_zero)
}

/// Whether `text` is base64 with padding (RFC 4648, section 4): characters of its alphabet, a
/// length that is a multiple of 4, and at most two `=`, only at the end.
pub(super) fn is_base64(text: &str) -> bool {
    let body = text.trim_end_matches('=');
    let padding = text.len() - body.len();
    let is_alphabet = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'+' || byte == b'/';
    text.len().is_multiple_of(4) && padding <= MOST_PADDING && body.bytes().all(is_alphabet)
}

/// Whether `text` is a UUID of 36 lowercase canonical characters.
pub(super) fn is_uuid(text: &str) -> bool {
    text.len() == UUID_LENGTH
        && text.bytes().enumerate().all(|(index, byte)| {
            if UUID_HYPHENS.contains(&index) {
                byte == b'-'
            } else {
                byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)
            }
        })
}

/// Whether `bytes` are `YYYY-MM-DD`, a real day of the Gregorian calendar.
pub(super) fn is_date(bytes: &[u8]) -> bool {
    let [y1, y2, y3, y4, b'-', m1, m2, b'-', d1, d2] = bytes else {
        return false;
    };
    let year = [*y1, *y2, *y3, *y4].iter().try_fold(0_u32, |year, byte| {
        Some(year * 10 + u32::from(digit(*byte)?))
    });
    match (year, two_digits(*m1, *m2), two_digits(*d1, *d2)) {
        (Some(year), Some(month), Some(day)) => {
            (1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month)
        }
        _ => false,
    }
}

/// Whether `text` is `HH:MM:SS.ffffff`, with exactly six digits of fraction.
pub(super) fn is_time(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == CLOCK_LENGTH + 1 + TIME_FRACTION_DIGITS
        && is_clock(&bytes[..CLOCK_LENGTH])
        && is_fraction(&bytes[CLOCK_LENGTH..], TIME_FRACTION_DIGITS)
}

/// Whether `text` is `YYYY-MM-DDTHH:MM:SS`, a real day, then a fraction of exactly
/// `fraction_digits` digits (none, and no point, when 0), then `Z` exactly when
/// `with_time_zone`.
pub(super) fn is_timestamp(text: &str, fraction_digits: usize, with_time_zone: bool) -> bool {
    let bytes = text.as_bytes();
    let local = match (bytes.split_last(), with_time_zone) {
        (Some((b'Z', local)), true) => local,
        (Some((last, _)), false) if *last != b'Z' => bytes,
        _ => return false,
    };
    let Some((date, rest)) = local.split_at_checked(DATE_LENGTH) else {
        return false;
    };
    let Some((clock, fraction)) = rest.split_first().and_then(|(separator, rest)| {
        (*separator == b'T').then_some(rest.split_at_checked(CLOCK_LENGTH)?)
    }) else {
        return false;
    };
    let fraction_valid = if fraction_digits == 0 {
        fraction.is_empty()
    } else {
        is_fraction(fraction, fraction_digits)
    };
    is_date(date) && is_clock(clock) && fraction_valid
}

/// Whether `bytes` are `HH:MM:SS`, hours 00 to 23, minutes and seconds 00 to 59.
fn is_clock(bytes: &[u8]) -> bool {
    let [h1, h2, b':', m1, m2, b':', s1, s2] = bytes else {
        return false;
    };
    two_digits(*h1, *h2).is_some_and(|hours| hours <= 23)
        && two_digits(*m1, *m2).is_some_and(|minutes| minutes <= 59)
        && two_digits(*s1, *s2).is_some_and(|seconds| seconds <= 59)
}

/// Whether `bytes` are a point and exactly `digits` digits.
fn is_fraction(bytes: &[u8], digits: usize) -> bool {
    match bytes.split_first() {
        Some((b'.', fraction)) => {
            fraction.len() == digits && fraction.iter().all(u8::is_ascii_digit)
        }
        _ => false,
    }
}

/// The digit `byte`, or `None` when it is not one of `0` to `9`.
fn digit(byte: u8) -> Option<u8> {
    byte.is_ascii_digit().then(|| byte - b'0')
}

/// The number of the two digits `tens` and `units`.
fn two_digits(tens: u8, units: u8) -> Option<u32> {
    Some(u32::from(digit(tens)?) * 10 + u32::from(digit(units)?))
}

/// The days of the month `month` (1 to 12) of the Gregorian year `year`.
const fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
