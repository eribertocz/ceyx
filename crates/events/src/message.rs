//! The messages of a stream (CON-14.5, CON-33.1, CON-33.3): each `ceyx.event` as one message
//! of Server-Sent Events, and the comment that keeps an idle stream open.

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::{Identifier, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    EventAbout, EventContract, EventDetail, EventDocument, EventEvent, EventNewer,
    EventNewerChanged, EventPublished, Identity, Instant, write_event,
};

use crate::cursor::EventCursor;

/// The version of `ceyx.event` this server writes.
pub const EVENT_VERSION: &str = "1.0.0";

/// The most bytes of one event, its whole message (CON-14.10).
pub const MOST_EVENT_BYTES: usize = 2_048;

/// The comment line written every 20 seconds, so that no proxy closes an idle stream
/// (CON-33.3).
pub const KEEP_ALIVE: &[u8] = b":\n";

/// The comment that ends a stream of a server that is stopping (CON-33.4).
pub const CLOSING: &[u8] = b": closing\n";

/// One event to send: what it says, where the stream was, and what only its kind carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    /// The name of the event (CON-14.9).
    pub event: EventEvent,
    /// The cursor, its `id` (CON-14.2).
    pub cursor: EventCursor,
    /// Only for `session_ending`: the time left and the end (SGN-4.7).
    pub detail: Option<EventDetail>,
    /// Only for `library_changed`: the folder it names (CON-14.13).
    pub folder: Option<Identifier>,
    /// Only for `read_only_changed`: whether the server is read-only (REL-6.4).
    pub read_only: Option<bool>,
    /// Only for `version_published`: the dashboard and the version published now (CON-14.14).
    pub published: Option<EventPublished>,
    /// Only for `data_published`: the opening that is behind, and what is newer (CON-14.7).
    pub newer: Option<EventNewer>,
}

impl Event {
    /// The event `event` at `cursor`, without detail.
    #[must_use]
    pub const fn plain(event: EventEvent, cursor: EventCursor) -> Self {
        Self {
            event,
            cursor,
            detail: None,
            folder: None,
            read_only: None,
            published: None,
            newer: None,
        }
    }

    /// `read_only_changed` at `cursor`: the server became read-only, or writes again (REL-6.4).
    #[must_use]
    pub const fn read_only_changed(read_only: bool, cursor: EventCursor) -> Self {
        let mut event = Self::plain(EventEvent::ReadOnlyChanged, cursor);
        event.read_only = Some(read_only);
        event
    }

    /// `library_changed` of `folder` at `cursor` (CON-14.13).
    #[must_use]
    pub fn library_changed(folder: Identifier, cursor: EventCursor) -> Self {
        Self {
            folder: Some(folder),
            ..Self::plain(EventEvent::LibraryChanged, cursor)
        }
    }

    /// `version_published` of `version` of `dashboard` at `cursor` (CON-14.14).
    #[must_use]
    pub fn version_published(
        dashboard: Identifier,
        version: Identity,
        cursor: EventCursor,
    ) -> Self {
        Self {
            published: Some(EventPublished { dashboard, version }),
            ..Self::plain(EventEvent::VersionPublished, cursor)
        }
    }

    /// `data_published` at `cursor`: `changed` is newer than in the opening `open` (CON-14.7).
    #[must_use]
    pub fn data_published(open: String, changed: EventNewerChanged, cursor: EventCursor) -> Self {
        Self {
            newer: Some(EventNewer { changed, open }),
            ..Self::plain(EventEvent::DataPublished, cursor)
        }
    }

    /// The `ceyx.event` of this event at `at` (CON-14.5). It names what changed and carries no
    /// result, definition or value (CON-14.1).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when `at` cannot be written as an instant.
    pub fn document(&self, at: WallTime) -> Result<EventDocument, Failure> {
        let at = at
            .rfc3339()
            .and_then(|text| Instant::parse(&text))
            .ok_or_else(Failure::internal)?;
        Ok(EventDocument {
            about: self.folder.clone().map(|folder| EventAbout { folder }),
            at,
            contract: EventContract::CeyxEvent,
            contract_version: EVENT_VERSION.to_owned(),
            detail: self.detail.clone(),
            event: self.event,
            id: self.cursor.text(),
            newer: self.newer.clone(),
            published: self.published.clone(),
            read_only: self.read_only,
        })
    }

    /// The message of this event at `at` (CON-33.1): its `id`, its `event` and, as `data`, the
    /// canonical JSON of its `ceyx.event`, which holds no line break.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when `at` cannot be written, or when the message is over the 2 KiB
    /// of CON-14.10.
    pub fn message(&self, at: WallTime) -> Result<Vec<u8>, Failure> {
        let data = canonical_bytes(&write_event(&self.document(at)?));
        let mut message = format!(
            "id: {}\nevent: {}\ndata: ",
            self.cursor.text(),
            self.event.as_str()
        )
        .into_bytes();
        message.extend_from_slice(&data);
        message.extend_from_slice(b"\n\n");
        if message.len() > MOST_EVENT_BYTES {
            return Err(Failure::internal());
        }
        Ok(message)
    }
}
