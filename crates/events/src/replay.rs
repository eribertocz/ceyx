//! The events a reconnecting receiver missed (CON-14.2, CON-33.2): replayed from the steps of
//! its session after its cursor, or `resync`.

use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::EventEvent;
use ceyx_storage::sequence::SequenceName;

use crate::cursor::EventCursor;
use crate::log::{HeldSession, SessionAt, SessionLog};
use crate::message::Event;

/// The most events replayed to one receiver; more missed is `resync` (CON-14.2).
pub const MOST_REPLAYED: usize = 100;

/// The first events of a stream whose receiver gave `last_event_id`, the session of `sequence`
/// being `current` (CON-33.2): nothing without the header; the `capabilities_changed` it
/// missed, in order and once each (CON-14.9: the only replayable event of 0.2.0); or `resync`
/// alone when more than 100 were missed, when the cursor names a step no longer kept or not
/// reached, or when it cannot be read (CON-14.2).
///
/// # Errors
///
/// The failure of storage.
pub async fn first_events(
    log: &dyn SessionLog,
    sequence: &SequenceName,
    current: &HeldSession,
    last_event_id: Option<&[u8]>,
) -> Result<Vec<Event>, Failure> {
    let Some(text) = last_event_id else {
        return Ok(Vec::new());
    };
    let resync = vec![Event::plain(
        EventEvent::Resync,
        EventCursor::at(current.number),
    )];
    let Some(cursor) = EventCursor::read(text) else {
        return Ok(resync);
    };
    Ok(missed(log, sequence, cursor, current)
        .await?
        .unwrap_or(resync))
}

/// The `capabilities_changed` of the steps of `sequence` after `cursor` up to `current`, or
/// `None` when they cannot be replayed.
///
/// # Errors
///
/// The failure of storage.
async fn missed(
    log: &dyn SessionLog,
    sequence: &SequenceName,
    cursor: EventCursor,
    current: &HeldSession,
) -> Result<Option<Vec<Event>>, Failure> {
    if cursor.step() > current.number {
        return Ok(None);
    }
    let SessionAt::Live(mut held) = SessionAt::of(log.step(sequence, cursor.step()).await?) else {
        return Ok(None);
    };
    let mut events = Vec::new();
    while held.number < current.number {
        let Some(number) = held.number.next() else {
            return Ok(None);
        };
        let SessionAt::Live(next) = SessionAt::of(log.step(sequence, number).await?) else {
            return Ok(None);
        };
        if held.grants_differ(&next) {
            if events.len() == MOST_REPLAYED {
                return Ok(None);
            }
            events.push(Event::plain(
                EventEvent::CapabilitiesChanged,
                EventCursor::at(number),
            ));
        }
        held = next;
    }
    Ok(Some(events))
}
