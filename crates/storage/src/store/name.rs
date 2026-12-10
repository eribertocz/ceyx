//! The name of an object (STO-4.11).

use ceyx_contracts::error::Failure;

/// The longest name, in characters.
const LONGEST_NAME: usize = 512;

/// A name of an object: 1 to 512 characters of `a`–`z`, `0`–`9`, `-`, `_`, `.` and `/`, in
/// segments separated by `/`, none empty and none starting with `.` (STO-4.11).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectName(String);

impl ObjectName {
    /// The name `text`.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when `text` is outside the form of STO-4.11: a defect of the
    /// caller.
    pub fn new(text: &str) -> Result<Self, Failure> {
        if is_name(text) {
            Ok(Self(text.to_owned()))
        } else {
            Err(Failure::internal())
        }
    }

    /// The text of the name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Whether `text` has the form of a name. Every allowed character is one byte, so its length
/// in bytes is its length in characters.
fn is_name(text: &str) -> bool {
    (1..=LONGEST_NAME).contains(&text.len()) && text.split('/').all(is_segment)
}

/// Whether `segment` is a segment of a name: not empty, not starting with `.`.
fn is_segment(segment: &str) -> bool {
    !segment.is_empty() && !segment.starts_with('.') && segment.bytes().all(is_name_byte)
}

/// Whether `byte` may be in a segment.
fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_' | b'.')
}
