//! The cursor of an event, its `id` (CON-14.2): opaque to the receiver, and read by any server.

use ceyx_storage::sequence::StepNumber;

/// The first character of every cursor.
const CURSOR_MARK: u8 = b's';

/// The hexadecimal digits of the step number in a cursor.
const CURSOR_DIGITS: usize = 16;

/// The cursor of an event (CON-14.2): the step of the session's sequence the stream had reached
/// when it sent the event. The sequence is in storage, shared by every server, so the cursor is
/// a position any server reads, never a counter of one server. Every replayable event of 0.2.0
/// comes from the steps of the session (CON-14.11, CON-14.12), so this one position is the whole
/// cursor; the positions of the other feeds enter with the events they carry.
///
/// Written as `s` and 16 lowercase hexadecimal digits: 17 characters, within the 512 of
/// CON-14.5.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EventCursor(StepNumber);

impl EventCursor {
    /// The cursor at step `step` of the session's sequence.
    #[must_use]
    pub const fn at(step: StepNumber) -> Self {
        Self(step)
    }

    /// The step of the session's sequence the cursor names.
    #[must_use]
    pub const fn step(self) -> StepNumber {
        self.0
    }

    /// The cursor as the `id` of an event carries it.
    #[must_use]
    pub fn text(self) -> String {
        format!("s{:016x}", self.0.get())
    }

    /// The cursor `text` holds, or `None` when it is not one: anything but `s` and 16 lowercase
    /// hexadecimal digits naming a step (CON-14.2, "it cannot be read").
    #[must_use]
    pub fn read(text: &[u8]) -> Option<Self> {
        let (mark, digits) = text.split_first()?;
        let is_cursor = *mark == CURSOR_MARK
            && digits.len() == CURSOR_DIGITS
            && digits
                .iter()
                .all(|digit| digit.is_ascii_digit() || (b'a'..=b'f').contains(digit));
        if !is_cursor {
            return None;
        }
        let number = u64::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok()?;
        StepNumber::new(number).map(Self)
    }
}
