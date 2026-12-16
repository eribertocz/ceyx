//! The table of patterns of CON-1.26: one function per pattern, written for it, with no regular
//! expression engine. Each matches the whole text, as the anchors `^` and `$` of the pattern
//! say, and checks the pattern only: a calendar day or a leap second is not part of it.

use super::identifier::Identifier;

/// Whether `text` matches `^[a-z][a-z0-9_]{1,63}$`, the form `id` (CON-1.6).
///
/// ```
/// use ceyx_contracts::document::patterns::is_identifier;
///
/// assert!(is_identifier("sales_by_region"));
/// assert!(!is_identifier("Sales"));
/// assert!(!is_identifier("s"));
/// ```
#[must_use]
pub fn is_identifier(text: &str) -> bool {
    Identifier::parse(text).is_some()
}

/// Whether `text` matches `^(\$[1-9][0-9]{0,3}|[a-z][a-z0-9_]{1,63})$`, the form `draft_id`
/// (CON-1.23): an `id`, or the placeholder `$n` of an edit (CON-5.19), n from 1 to 9 999.
///
/// ```
/// use ceyx_contracts::document::patterns::is_draft_identifier;
///
/// assert!(is_draft_identifier("sales"));
/// assert!(is_draft_identifier("$12"));
/// assert!(!is_draft_identifier("$0"));
/// assert!(!is_draft_identifier("$10000"));
/// ```
#[must_use]
pub fn is_draft_identifier(text: &str) -> bool {
    text.strip_prefix('$').map_or_else(
        || is_identifier(text),
        |number| (1..=4).contains(&number.len()) && is_whole_number(number) && number != "0",
    )
}

/// Whether `text` matches `^sha256:[0-9a-f]{64}$`, the form `identity` (CON-1.5).
///
/// ```
/// use ceyx_contracts::document::patterns::is_identity;
///
/// let digits = "0123456789abcdef".repeat(4);
/// assert!(is_identity(&format!("sha256:{digits}")));
/// assert!(!is_identity(&digits));
/// ```
#[must_use]
pub fn is_identity(text: &str) -> bool {
    text.strip_prefix("sha256:")
        .is_some_and(|digits| digits.len() == 64 && digits.bytes().all(is_lower_hex))
}

/// Whether `text` matches
/// `^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$`, the form `uuid`:
/// version 7, lower case.
///
/// ```
/// use ceyx_contracts::document::patterns::is_uuid_version_7;
///
/// assert!(is_uuid_version_7("01938f2a-0000-7000-8000-000000000001"));
/// assert!(!is_uuid_version_7("01938f2a-0000-4000-8000-000000000001"));
/// assert!(!is_uuid_version_7("01938F2A-0000-7000-8000-000000000001"));
/// ```
#[must_use]
pub fn is_uuid_version_7(text: &str) -> bool {
    /// The places of the four hyphens.
    const HYPHENS: [usize; 4] = [8, 13, 18, 23];
    /// The place of the version digit.
    const VERSION: usize = 14;
    /// The place of the variant digit.
    const VARIANT: usize = 19;
    let bytes = text.as_bytes();
    bytes.len() == 36
        && bytes.iter().enumerate().all(|(place, &byte)| {
            if HYPHENS.contains(&place) {
                byte == b'-'
            } else if place == VERSION {
                byte == b'7'
            } else if place == VARIANT {
                matches!(byte, b'8' | b'9' | b'a' | b'b')
            } else {
                is_lower_hex(byte)
            }
        })
}

/// Whether `text` matches `^-?(0|[1-9][0-9]*)(\.[0-9]+)?$`, the form `decimal` (CON-1.9).
///
/// ```
/// use ceyx_contracts::document::patterns::is_decimal;
///
/// assert!(is_decimal("-12.50"));
/// assert!(is_decimal("0"));
/// assert!(!is_decimal("012"));
/// assert!(!is_decimal("1."));
/// ```
#[must_use]
pub fn is_decimal(text: &str) -> bool {
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    let (whole, fraction) = match unsigned.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (unsigned, None),
    };
    is_whole_number(whole) && fraction.is_none_or(is_digits)
}

/// Whether `text` matches `^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])$`, the form
/// `date`.
///
/// ```
/// use ceyx_contracts::document::patterns::is_date;
///
/// assert!(is_date("2026-12-16"));
/// assert!(!is_date("2026-13-01"));
/// assert!(!is_date("2026-12-16T00:00:00Z"));
/// ```
#[must_use]
pub fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10 && is_date_start(bytes)
}

/// Whether `text` matches
/// `^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9](\.[0-9]{1,9})?Z$`,
/// the form `instant`.
///
/// ```
/// use ceyx_contracts::document::patterns::is_instant;
///
/// assert!(is_instant("2026-12-16T09:30:00Z"));
/// assert!(is_instant("2026-12-16T09:30:00.123456789Z"));
/// assert!(!is_instant("2026-12-16T24:00:00Z"));
/// assert!(!is_instant("2026-12-16T09:30:00+01:00"));
/// ```
#[must_use]
pub fn is_instant(text: &str) -> bool {
    let bytes = text.as_bytes();
    let Some((&b'Z', before_zone)) = bytes.split_last() else {
        return false;
    };
    if before_zone.len() < 19 || !is_date_start(before_zone) {
        return false;
    }
    let (time, fraction) = before_zone[10..].split_at(9);
    let clock = time[0] == b'T'
        && number_within(&time[1..3], 0, 23)
        && time[3] == b':'
        && number_within(&time[4..6], 0, 59)
        && time[6] == b':'
        && number_within(&time[7..9], 0, 59);
    let fraction_valid = match fraction.split_first() {
        None => true,
        Some((&b'.', digits)) => {
            (1..=9).contains(&digits.len()) && digits.iter().all(u8::is_ascii_digit)
        }
        Some(_) => false,
    };
    clock && fraction_valid
}

/// Whether `text` matches `^[a-z]{2,3}(-[A-Z][a-z]{3})?(-([A-Z]{2}|[0-9]{3}))?$`, the form
/// `language`: a language, an optional script and an optional region.
///
/// ```
/// use ceyx_contracts::document::patterns::is_language;
///
/// assert!(is_language("es"));
/// assert!(is_language("zh-Hant-TW"));
/// assert!(is_language("es-419"));
/// assert!(!is_language("EN"));
/// ```
#[must_use]
pub fn is_language(text: &str) -> bool {
    let mut parts = text.split('-');
    let language = parts.next().unwrap_or_default();
    if !(2..=3).contains(&language.len()) || !language.bytes().all(|byte| byte.is_ascii_lowercase())
    {
        return false;
    }
    let mut next = parts.next();
    if next.is_some_and(is_script) {
        next = parts.next();
    }
    if next.is_some_and(is_region) {
        next = parts.next();
    }
    next.is_none()
}

/// Whether `text` matches `^1\.[0-9]+\.[0-9]+$`, a contract version of major 1.
///
/// ```
/// use ceyx_contracts::document::patterns::is_contract_version_of_major_1;
///
/// assert!(is_contract_version_of_major_1("1.4.0"));
/// assert!(!is_contract_version_of_major_1("2.0.0"));
/// ```
#[must_use]
pub fn is_contract_version_of_major_1(text: &str) -> bool {
    text.strip_prefix("1.")
        .and_then(|rest| rest.split_once('.'))
        .is_some_and(|(minor, patch)| is_digits(minor) && is_digits(patch))
}

/// Whether `text` matches `^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$`, a version
/// `MAJOR.MINOR.PATCH`.
///
/// ```
/// use ceyx_contracts::document::patterns::is_version;
///
/// assert!(is_version("0.2.0"));
/// assert!(!is_version("0.02.0"));
/// assert!(!is_version("1.0"));
/// ```
#[must_use]
pub fn is_version(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    parts.len() == 3 && parts.into_iter().all(is_whole_number)
}

/// Whether `text` matches `^CYX_[A-Z0-9_]*[A-Z0-9]$`, an error code of Ceyx.
///
/// ```
/// use ceyx_contracts::document::patterns::is_error_code;
///
/// assert!(is_error_code("CYX_INTERNAL"));
/// assert!(!is_error_code("CYX_INTERNAL_"));
/// assert!(!is_error_code("cyx_internal"));
/// ```
#[must_use]
pub fn is_error_code(text: &str) -> bool {
    let is_code_byte = |byte: u8| byte.is_ascii_uppercase() || byte.is_ascii_digit();
    text.strip_prefix("CYX_").is_some_and(|rest| {
        rest.bytes().all(|byte| is_code_byte(byte) || byte == b'_')
            && rest.bytes().last().is_some_and(is_code_byte)
    })
}

/// Whether `text` matches `^[0-9a-f]{64}$`, a SHA-256 in lowercase hexadecimal (CON-44.2).
///
/// ```
/// use ceyx_contracts::document::patterns::is_sha256_hex;
///
/// assert!(is_sha256_hex(&"ab".repeat(32)));
/// assert!(!is_sha256_hex(&"AB".repeat(32)));
/// ```
#[must_use]
pub fn is_sha256_hex(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(is_lower_hex)
}

/// Whether `text` matches `^#[0-9a-f]{6}$`, a color `#rrggbb` in lowercase (CON-43.2).
///
/// ```
/// use ceyx_contracts::document::patterns::is_color;
///
/// assert!(is_color("#1a2b3c"));
/// assert!(!is_color("#1A2B3C"));
/// assert!(!is_color("1a2b3c"));
/// ```
#[must_use]
pub fn is_color(text: &str) -> bool {
    text.strip_prefix('#')
        .is_some_and(|digits| digits.len() == 6 && digits.bytes().all(is_lower_hex))
}

/// Whether `text` matches `^/brand/[0-9a-f]{64}$`, the path of a brand file (CON-43.3).
///
/// ```
/// use ceyx_contracts::document::patterns::is_brand_path;
///
/// assert!(is_brand_path(&format!("/brand/{}", "ab".repeat(32))));
/// assert!(!is_brand_path("/brand/logo.png"));
/// ```
#[must_use]
pub fn is_brand_path(text: &str) -> bool {
    text.strip_prefix("/brand/").is_some_and(is_sha256_hex)
}

/// Whether `byte` is one of `0` to `9` and `a` to `f`.
fn is_lower_hex(byte: u8) -> bool {
    byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)
}

/// Whether `text` is one or more of `0` to `9`.
fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether `text` matches `0|[1-9][0-9]*`.
fn is_whole_number(text: &str) -> bool {
    is_digits(text) && (text == "0" || !text.starts_with('0'))
}

/// Whether `text` matches `[A-Z][a-z]{3}`, a script.
fn is_script(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 4
        && bytes[0].is_ascii_uppercase()
        && bytes[1..].iter().all(u8::is_ascii_lowercase)
}

/// Whether `text` matches `[A-Z]{2}|[0-9]{3}`, a region.
fn is_region(text: &str) -> bool {
    let bytes = text.as_bytes();
    (bytes.len() == 2 && bytes.iter().all(u8::is_ascii_uppercase))
        || (bytes.len() == 3 && bytes.iter().all(u8::is_ascii_digit))
}

/// Whether the first ten bytes of `bytes` match the pattern of `date`; `bytes` has at least ten.
fn is_date_start(bytes: &[u8]) -> bool {
    bytes.len() >= 10
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && bytes[4] == b'-'
        && number_within(&bytes[5..7], 1, 12)
        && bytes[7] == b'-'
        && number_within(&bytes[8..10], 1, 31)
}

/// Whether `digits` are two of `0` to `9` whose number is from `lowest` to `highest`.
fn number_within(digits: &[u8], lowest: u8, highest: u8) -> bool {
    match digits {
        [tens, units] if tens.is_ascii_digit() && units.is_ascii_digit() => {
            let number = (tens - b'0') * 10 + (units - b'0');
            (lowest..=highest).contains(&number)
        }
        _ => false,
    }
}
