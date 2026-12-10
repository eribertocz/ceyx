//! The forms of the values of a log line (ADM-6.9). No form admits `"` or `\`, so a value in
//! its form needs no escaping in JSON.

use ceyx_contracts::error::{ErrorCode, RetryAfterErrorCode};

/// The most characters of a name (`event`, `neighbor_code`).
const NAME_MOST_CHARACTERS: usize = 64;
/// The most characters of a place.
const PLACE_MOST_CHARACTERS: usize = 200;
/// The length of a hyphenated UUID.
const UUID_LENGTH: usize = 36;
/// The positions of the hyphens of a hyphenated UUID.
const UUID_HYPHENS: [usize; 4] = [8, 13, 18, 23];
/// The lowest and the highest valid status of a neighbor.
const STATUS_RANGE: std::ops::RangeInclusive<i128> = 100..=599;

/// A character of a name: an ASCII letter or digit, `_`, `.` or `-`.
fn is_name_character(character: u8) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, b'_' | b'.' | b'-')
}

/// Whether `text` is a name: 1 to 64 name characters, the first a letter.
pub(crate) fn is_name(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() <= NAME_MOST_CHARACTERS
        && bytes.first().is_some_and(u8::is_ascii_alphabetic)
        && bytes.iter().copied().all(is_name_character)
}

/// Whether `text` is a UUID in its lowercase hyphenated form.
pub(crate) fn is_request_id(text: &str) -> bool {
    text.len() == UUID_LENGTH
        && text.bytes().enumerate().all(|(position, character)| {
            if UUID_HYPHENS.contains(&position) {
                character == b'-'
            } else {
                matches!(character, b'0'..=b'9' | b'a'..=b'f')
            }
        })
}

/// Whether `text` is a code of the registry.
pub(crate) fn is_code(text: &str) -> bool {
    ErrorCode::from_code(text).is_some() || RetryAfterErrorCode::from_code(text).is_some()
}

/// Whether `text` is a place: 1 to 200 name characters, `/` or `:`.
pub(crate) fn is_place(text: &str) -> bool {
    (1..=PLACE_MOST_CHARACTERS).contains(&text.len())
        && text
            .bytes()
            .all(|character| is_name_character(character) || matches!(character, b'/' | b':'))
}

/// Whether `status` is the status of a neighbor: 100 to 599.
pub(crate) fn is_status(status: i128) -> bool {
    STATUS_RANGE.contains(&status)
}
