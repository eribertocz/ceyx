//! What the steps of a session after the one its streams reached say (CON-14.12).

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::EventEvent;
use ceyx_storage::sequence::SequenceName;

use crate::cursor::EventCursor;
use crate::log::{HeldSession, SessionAt, SessionLog};
use crate::message::Event;

/// What one step after the one reached says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// An event to send: `capabilities_changed`.
    Event(Event),
    /// The session reached this step, live.
    Reached(HeldSession),
    /// The session ended at the step of this cursor.
    Ended(EventCursor),
}

/// What the steps of `sequence` after `from`, the step reached, say, in their order up to the
/// last one: for each live step, `capabilities_changed` when it holds another role or other
/// groups than the step before (a change of roles at renewal included, SGN-6.6), then the step
/// reached; a step that ends the session ends the list (CON-14.12, SGN-4.3).
///
/// # Errors
///
/// The failure of storage.
pub async fn changes_after(
    log: &dyn SessionLog,
    sequence: &SequenceName,
    from: HeldSession,
) -> Result<Vec<Change>, Failure> {
    let mut changes = Vec::new();
    let mut held = from;
    while let Some(number) = held.number.next() {
        match SessionAt::of(log.step(sequence, number).await?) {
            SessionAt::Absent => break,
            SessionAt::Ended => {
                changes.push(Change::Ended(EventCursor::at(number)));
                break;
            }
            SessionAt::Live(next) => {
                if held.grants_differ(&next) {
                    changes.push(Change::Event(Event::plain(
                        EventEvent::CapabilitiesChanged,
                        EventCursor::at(number),
                    )));
                }
                changes.push(Change::Reached(next.clone()));
                held = next;
            }
        }
    }
    Ok(changes)
}
