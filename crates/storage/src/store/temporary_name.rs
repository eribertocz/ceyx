//! The temporary name of a create on a local folder (STO-4.9, STO-4.11).

use ceyx_clock_and_randomness::{Randomness, random_bytes};
use ceyx_contracts::error::Failure;

/// The lowercase hexadecimal digits.
const HEXADECIMAL_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// The number of hexadecimal characters of a temporary name.
const RANDOM_CHARACTERS: usize = 32;

/// The end of a temporary name.
const TEMPORARY_SUFFIX: &str = ".tmp";

/// 32 lowercase hexadecimal characters of 16 bytes of `randomness`.
///
/// # Errors
///
/// The failure of the randomness, `CYX_INTERNAL`.
pub(super) fn random_hexadecimal(randomness: &dyn Randomness) -> Result<String, Failure> {
    let bytes = random_bytes::<16>(randomness)?;
    Ok(bytes
        .iter()
        .flat_map(|byte| [byte >> 4, byte & 0x0f])
        .map(|digit| char::from(HEXADECIMAL_DIGITS[usize::from(digit)]))
        .collect())
}

/// The temporary name of the file `file_name`: `.`, the file name, `.`, `random` and `.tmp`.
pub(super) fn temporary_name(file_name: &str, random: &str) -> String {
    format!(".{file_name}.{random}{TEMPORARY_SUFFIX}")
}

/// Whether `file_name` has the form of a temporary name: `.`, one or more of `a`–`z`, `0`–`9`,
/// `_`, `.` and `-`, then `.`, 32 of `0`–`9` and `a`–`f`, and `.tmp`.
pub(super) fn is_temporary_name(file_name: &str) -> bool {
    let Some(inner) = file_name
        .strip_prefix('.')
        .and_then(|rest| rest.strip_suffix(TEMPORARY_SUFFIX))
    else {
        return false;
    };
    let bytes = inner.as_bytes();
    let Some(middle_length) = bytes.len().checked_sub(RANDOM_CHARACTERS + 1) else {
        return false;
    };
    let (middle, tail) = bytes.split_at(middle_length);
    let Some((separator, random)) = tail.split_first() else {
        return false;
    };
    middle_length > 0
        && middle.iter().copied().all(is_middle_byte)
        && *separator == b'.'
        && random.iter().all(|byte| HEXADECIMAL_DIGITS.contains(byte))
}

/// Whether `byte` may be in the part of a temporary name before its random characters.
fn is_middle_byte(byte: u8) -> bool {
    byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'.' | b'-')
}
