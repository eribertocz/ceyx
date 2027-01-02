//! Events (8.5, number 21): tells open browsers and programs that something changed, never a
//! value (CON-14).
//!
//! It derives every event from the feeds and from what it reads below; no module calls it to
//! emit.
//!
//! In 0.2.0 a stream carries `capabilities_changed`, `session_ending`, `session_ended` and
//! `resync` (CON-14.11). [`EventStreams`] holds the streams of one server, at most 4 per
//! session (CON-14.10), and follows the steps of each session's sequence (CON-14.12): told of a
//! step by a notice `session_step` of a feed, as a [`FeedSink`], or at once by the server that
//! wrote it ([`EventStreams::note_step`]), it reads the session again ([`EventStreams::read_noted`])
//! and sends `session_ended` and closes the streams of a session that ended (SGN-4.3), or
//! `capabilities_changed` when the role or the groups changed. Each stream ([`StreamSink`])
//! writes a comment every 20 seconds (CON-33.3) and `session_ending` the time of SGN-2.10 before
//! the end that comes first, computed from the session record ([`SessionLifetimes`], CON-14.8);
//! at its end by time it sends `session_ended` and closes. A receiver that reconnects with its
//! last `id` ([`EventCursor`]) receives the `capabilities_changed` it missed, or `resync`
//! ([`first_events`], CON-14.2, CON-33.2). Each event is one message of Server-Sent Events of at
//! most 2 KiB ([`Event`], CON-14.5, CON-33.1).
//!
//! From 0.3.0 a stream also carries `library_changed`, and `capabilities_changed` after an act
//! on folders or grants that changes who may see or do what ([`LibraryAct`], CON-14.13): told
//! of an act by the "done" of its feed record, or at once by the server that made it
//! ([`EventStreams::library_acted`]).
//!
//! From 0.4.0 a stream also carries `read_only_changed`: each stream a server holds when its
//! mode changes ([`EventStreams::read_only_changed`]), and first of all every one that opens,
//! in either mode (REL-6.4).
//!
//! From 0.5.0 a stream also carries `version_published`, after `publish`, to who may view the
//! dashboard ([`PublishedVersion`], CON-14.14), and `data_published` for each opening that is behind the
//! news of Accipiter ([`HeldOpening`], CON-14.7).
//!
//! A stream reads its session through [`SessionLog`] and never writes a step, so it never moves
//! "last used" and does not keep a session alive (CON-33.5). Time comes from the clock port
//! (ENG-4.2). Nothing here logs an identifier, a step or a token.

mod changes;
mod cursor;
mod feed;
mod library;
mod lifetimes;
mod log;
mod message;
mod news;
mod read_only;
mod replay;
mod stream;
mod streams;

pub use changes::{Change, changes_after};
pub use cursor::EventCursor;
pub use library::{
    ActFuture, JOINED_WITHIN, LibraryAct, LibraryActs, LibraryViews, PublishedVersion,
};
pub use lifetimes::{SessionEnd, SessionLifetimes, SessionTimes, ending_detail, has_come, until};
pub use log::{HeldSession, LogFuture, SessionAt, SessionLog};
pub use message::{EVENT_VERSION, Event, KEEP_ALIVE, MOST_EVENT_BYTES};
pub use news::{HeldOpening, SessionKey};
pub use replay::{MOST_REPLAYED, first_events};
pub use stream::{KEEP_ALIVE_PERIOD, SinkFuture, StreamSink};
pub use streams::{EventStreams, MOST_STREAMS, TOO_MANY_STREAMS_WAIT};

#[cfg(doc)]
use ceyx_index::follow::FeedSink;

#[cfg(test)]
mod tests;
