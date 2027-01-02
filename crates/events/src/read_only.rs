//! The read-only mode of the server that holds the streams (ADM-6.6, REL-6.4): each stream open
//! when the mode changes is told, and every one that opens is told first, in either mode.

use ceyx_contracts::error::Failure;
use ceyx_storage::sequence::StepNumber;

use crate::cursor::EventCursor;
use crate::log::HeldSession;
use crate::message::Event;
use crate::stream::StreamNote;
use crate::streams::EventStreams;

impl EventStreams {
    /// Tells the streams of this server, now and when they open, whether it is read-only
    /// (REL-6.4): `read_only_changed` goes to each stream when `is_read_only` is another mode than
    /// the one last told, and nothing when it is the same. It is never replayed.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock of the registry is broken.
    pub fn read_only_changed(&self, is_read_only: bool) -> Result<(), Failure> {
        let mut held = self.lock()?;
        if held.is_read_only == is_read_only {
            return Ok(());
        }
        held.is_read_only = is_read_only;
        for session in held.sessions.values() {
            for stream in session.streams.values() {
                let _closed = stream.sender.send(StreamNote::ReadOnly(is_read_only));
            }
        }
        Ok(())
    }
}

/// The first event of every stream (REL-6.4), which says whether the server is read-only, for the
/// session `current` and a receiver that gave `last_event_id`. Its `id` is the cursor the receiver gave, or
/// the first step when it cannot be read, so that a receiver cut off right after it still gets
/// what it missed (CON-14.2).
pub(crate) fn mode_at_opening(
    is_read_only: bool,
    current: &HeldSession,
    last_event_id: Option<&[u8]>,
) -> Event {
    let cursor = last_event_id.map_or(EventCursor::at(current.number), |text| {
        EventCursor::read(text).unwrap_or(EventCursor::at(StepNumber::FIRST))
    });
    Event::read_only_changed(is_read_only, cursor)
}
