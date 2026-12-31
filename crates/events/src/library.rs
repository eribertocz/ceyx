//! The events of the library (CON-14.13, 0.3.0): after an act on folders, grants or entries,
//! `capabilities_changed` to every stream of a session whose groups gained or lost a level on
//! some folder, and of every administrator, when the act changes who may see or do what; and
//! `library_changed` with the folder in `about.folder` to every stream of a session that may
//! view that folder before or after the act, one event per folder. Within one second a stream
//! receives each of these events at most once per folder. After `publish`, `version_published` goes to
//! every stream of a session that may view the dashboard (CON-14.14).
//!
//! Their carrier is the feed record "done" of the act, which every server reads (CON-14.4):
//! [`EventStreams`] notes each one as a [`FeedSink`] and reads what it changed through
//! [`LibraryActs`] ([`EventStreams::read_noted_acts`]); the server that made the act says so at
//! once ([`EventStreams::library_acted`]). Who may view what is the composition root's
//! ([`LibraryViews`]).

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use ceyx_contracts::document::Identifier;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{EventEvent, Identity};
use ceyx_roles::Role;
use ceyx_storage::sequence::StepPlace;

#[cfg(doc)]
use ceyx_index::follow::FeedSink;

use crate::cursor::EventCursor;
use crate::log::HeldSession;
use crate::message::Event;
use crate::stream::StreamNote;
use crate::streams::EventStreams;

/// The time within which a stream receives each event of the library at most once per folder
/// (CON-14.13).
pub const JOINED_WITHIN: Duration = Duration::from_secs(1);

/// The prefixes of the sequences whose acts the library's events follow (STO-2.3).
const LIBRARY_SEQUENCES: [&str; 3] = ["entries/", "grants/", "folders"];

/// What one act of the library changed (CON-14.13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryAct {
    /// The folders whose content, or which themselves, changed: for a move, the folder left and
    /// the folder reached.
    pub folders: Vec<Identifier>,
    /// Whether it changed who may see or do what: `set_grants`, or an act on the tree that
    /// does.
    pub grants_changed: bool,
    /// The version it published, when it was a `publish` of a dashboard (CON-14.14).
    pub published: Option<PublishedVersion>,
}

/// A version of a dashboard published now (CON-14.14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublishedVersion {
    /// The dashboard.
    pub dashboard: Identifier,
    /// The folder it is in, which decides who may view it.
    pub folder: Identifier,
    /// The version.
    pub version: Identity,
}

/// Who may view what, before and after one act, as the composition root reads it.
pub trait LibraryViews: Send + Sync {
    /// Whether the session `session` may view `folder` before or after the act; a personal
    /// folder only for its owner.
    fn may_view(&self, session: &HeldSession, folder: &Identifier) -> bool;

    /// Whether the groups of `session` gained or lost a level on some folder (the `effective`
    /// of before against after).
    fn level_changed(&self, session: &HeldSession) -> bool;
}

/// The future of [`LibraryActs::act_of`].
pub type ActFuture<'a> = Pin<
    Box<
        dyn Future<Output = Result<Option<(LibraryAct, Box<dyn LibraryViews>)>, Failure>>
            + Send
            + 'a,
    >,
>;

/// What an act whose "done" a feed carried changed, as the composition root reads it.
pub trait LibraryActs: Send + Sync {
    /// The act of the step `place` and who may view what before and after it; `None` when it
    /// is no act of the library.
    fn act_of<'a>(&'a self, place: &'a StepPlace) -> ActFuture<'a>;
}

/// Whether the step `place` is of a sequence of the library.
pub(crate) fn is_library_step(place: &StepPlace) -> bool {
    let name = place.sequence.as_str();
    LIBRARY_SEQUENCES
        .iter()
        .any(|prefix| name == *prefix || name.starts_with(prefix))
}

impl EventStreams {
    /// Sends on the streams of this server what `act` changed, as `views` reads it: at once,
    /// by the server that made the act (CON-14.13).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock of the registry is broken.
    pub fn library_acted(&self, act: &LibraryAct, views: &dyn LibraryViews) -> Result<(), Failure> {
        let now = self.clock().monotonic();
        let mut held = self.lock()?;
        let held = &mut *held;
        for (sequence, streams) in &held.sessions {
            let session = &streams.session;
            let cursor = EventCursor::at(session.number);
            let mut events = Vec::new();
            if act.grants_changed
                && (session.role == Role::Administrator || views.level_changed(session))
            {
                events.push(Event::plain(EventEvent::CapabilitiesChanged, cursor));
            }
            for folder in &act.folders {
                let key = (sequence.clone(), folder.as_str().to_owned());
                let joined = held.library_sent.get(&key).is_some_and(|sent| {
                    now.duration_since(*sent)
                        .is_some_and(|since| since < JOINED_WITHIN)
                });
                if views.may_view(session, folder) && !joined {
                    held.library_sent.insert(key, now);
                    events.push(Event::library_changed(folder.clone(), cursor));
                }
            }
            for event in events {
                for stream in streams.streams.values() {
                    let _closed = stream.sender.send(StreamNote::Event(event.clone()));
                }
            }
            if let Some(published) = &act.published
                && views.may_view(session, &published.folder)
            {
                for stream in streams.streams.values() {
                    let note = StreamNote::Published(published.clone(), cursor);
                    let _closed = stream.sender.send(note);
                }
            }
        }
        held.library_sent.retain(|_, sent| {
            now.duration_since(*sent)
                .is_none_or(|since| since < JOINED_WITHIN)
        });
        Ok(())
    }

    /// Notes the step `place`, whose "done" a feed carried, when it is of the library.
    pub(crate) fn note_done(&self, place: &StepPlace) {
        if is_library_step(place)
            && let Ok(mut held) = self.lock()
            && !held.sessions.is_empty()
        {
            held.acts_to_read.push(place.clone());
        }
    }

    /// Reads, through `acts`, what each act noted since the last call changed, and sends it on
    /// the streams of this server (CON-14.4, CON-14.13).
    ///
    /// # Errors
    ///
    /// The failure of `acts`: the act that failed, and those not yet read, are read at the
    /// next call. [`Failure::internal`] when the lock of the registry is broken.
    pub async fn read_noted_acts(&self, acts: &dyn LibraryActs) -> Result<(), Failure> {
        let noted = std::mem::take(&mut self.lock()?.acts_to_read);
        let mut remaining = noted.into_iter();
        while let Some(place) = remaining.next() {
            match acts.act_of(&place).await {
                Ok(Some((act, views))) => self.library_acted(&act, views.as_ref())?,
                Ok(None) => {}
                Err(failure) => {
                    let mut held = self.lock()?;
                    held.acts_to_read.push(place);
                    held.acts_to_read.extend(remaining);
                    return Err(failure);
                }
            }
        }
        Ok(())
    }
}
