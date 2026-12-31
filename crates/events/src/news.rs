//! The event of newer data (CON-14.7, 0.5.0): `data_published` to the streams of each session with an
//! opening that is behind what Accipiter publishes now.
//!
//! Accipiter pushes nothing: the composition root asks its news once per round (PRF-6.19), with the
//! newest live session of Accipiter that a stream of this server holds
//! ([`EventStreams::newest_opening`]), and tells the answer here ([`EventStreams::news_told`]). A stream is
//! told of an opening once, and again only when more is newer; one that opens compares with the last
//! answer instead of replaying.

use std::collections::{BTreeMap, BTreeSet};

use ceyx_accipiter_client::Changed;
use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{EventNewerChanged, Instant, OpeningSessionKind};
use ceyx_sign_in::session::{OPENING_LIFE, OPENING_USE_PERIOD, StoredOpening};
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::session::idle_end;

use crate::cursor::EventCursor;
use crate::lifetimes::has_come;
use crate::log::HeldSession;
use crate::message::Event;
use crate::stream::StreamNote;
use crate::streams::EventStreams;

/// What the streams hold of an opening: what it pinned in Accipiter. It holds no ticket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldOpening {
    /// Its identifier.
    pub open: String,
    /// The publication it pinned.
    pub publication: String,
    /// The version of the model it pinned.
    pub model: String,
    /// When that publication was made.
    pub published_at: Instant,
    /// Its "today".
    pub reference_time: Instant,
    /// When its session of Accipiter ends.
    pub ends_at: Instant,
    /// Whether it is of a past moment, which nothing newer reaches (DSH-7.7).
    pub is_past: bool,
    /// When it was last used, as written.
    last_used: WallTime,
}

/// A session of Accipiter of an opening.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SessionKey {
    /// The identifier of the opening.
    open: String,
    /// When the session ends.
    ends_at: String,
}

impl HeldOpening {
    /// What the streams hold of `opening`.
    #[must_use]
    pub fn of(opening: &StoredOpening) -> Self {
        let pinned = &opening.description;
        Self {
            open: opening.open.clone(),
            publication: pinned.publication.clone(),
            model: opening.model.clone(),
            published_at: pinned.published_at.clone(),
            reference_time: pinned.reference_time.clone(),
            ends_at: pinned.ends_at.clone(),
            is_past: pinned.kind == OpeningSessionKind::Past,
            last_used: opening.last_used,
        }
    }

    /// What names its session of Accipiter, without its ticket: the opening, and when the session ends.
    /// One opened again in the same opening is another.
    #[must_use]
    pub fn session_key(&self) -> SessionKey {
        SessionKey {
            open: self.open.clone(),
            ends_at: self.ends_at.as_str().to_owned(),
        }
    }

    /// Its place from the oldest to the newest: its publication, then its "today".
    fn age(&self) -> [(&str, &str); 2] {
        [ordered(&self.published_at), ordered(&self.reference_time)]
    }

    /// What is newer than in this opening, when the session of `newest` was told `changed`.
    fn behind(&self, newest: &Self, changed: Changed) -> Option<EventNewerChanged> {
        // One opened after that answer knows more than it.
        if self.is_past || self.age() > newest.age() {
            return None;
        }
        let data = changed.data || self.publication != newest.publication;
        let model = changed.model || self.model != newest.model;
        match (data, model) {
            (true, true) => Some(EventNewerChanged::Both),
            (true, false) => Some(EventNewerChanged::Data),
            (false, true) => Some(EventNewerChanged::Model),
            (false, false) => None,
        }
    }
}

/// `instant`, in UTC as every contract writes it, as something that is ordered: its seconds, then its
/// fraction.
fn ordered(instant: &Instant) -> (&str, &str) {
    let text = instant.as_str().trim_end_matches('Z');
    let (seconds, fraction) = text.split_once('.').unwrap_or((text, ""));
    (seconds, fraction.trim_end_matches('0'))
}

/// The last answer of Accipiter: the opening whose session asked, and what changed since it.
pub(crate) type KnownNews = (HeldOpening, Changed);

/// What a stream was told of each opening.
pub(crate) type ToldNews = BTreeMap<String, EventNewerChanged>;

/// The events that a stream of `session`, already told `told`, lacks after `news`.
pub(crate) fn events_of(
    session: &HeldSession,
    news: &KnownNews,
    told: &mut ToldNews,
) -> Vec<Event> {
    let (newest, changed) = news;
    let is_held = |open: &String| session.openings.iter().any(|opening| opening.open == *open);
    told.retain(|open, _| is_held(open));
    let mut events = Vec::new();
    for opening in &session.openings {
        let Some(behind) = opening.behind(newest, *changed) else {
            continue;
        };
        if told.insert(opening.open.clone(), behind) != Some(behind) {
            let cursor = EventCursor::at(session.number);
            events.push(Event::data_published(opening.open.clone(), behind, cursor));
        }
    }
    events
}

impl EventStreams {
    /// The newest opening of a session with a stream here whose session of Accipiter lives, and the
    /// session it is of; none of `except`. `None` when there is none:
    /// nothing is asked then.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock of the registry is broken.
    pub fn newest_opening(
        &self,
        except: &BTreeSet<SessionKey>,
    ) -> Result<Option<(SequenceName, HeldOpening)>, Failure> {
        let now = self.clock().wall_time();
        let text = now.rfc3339().and_then(|text| Instant::parse(&text));
        let now = text.ok_or_else(Failure::internal)?;
        let held = self.lock()?;
        let openings = held.sessions.iter().flat_map(|(sequence, streams)| {
            let openings = streams.session.openings.iter();
            openings.map(move |opening| (sequence, opening))
        });
        let newest = openings
            .filter(|(_, opening)| {
                let lives = ordered(&opening.ends_at) > ordered(&now);
                lives && !opening.is_past && !except.contains(&opening.session_key())
            })
            .max_by_key(|(_, opening)| opening.age());
        Ok(newest.map(|(sequence, opening)| (sequence.clone(), opening.clone())))
    }

    /// Tells the streams of this server that Accipiter answered `changed` to the session of `newest`:
    /// each one whose session has an opening that is behind receives `data_published` (CON-14.7).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the lock of the registry is broken.
    pub fn news_told(&self, newest: HeldOpening, changed: Changed) -> Result<(), Failure> {
        let news = (newest, changed);
        let now = self.clock().wall_time();
        let mut held = self.lock()?;
        for session in held.sessions.values_mut() {
            let ends = |opening: &HeldOpening| {
                has_come(
                    now,
                    idle_end(opening.last_used, OPENING_LIFE + OPENING_USE_PERIOD),
                )
            };
            session.session.openings.retain(|opening| !ends(opening));
            for stream in session.streams.values_mut() {
                for event in events_of(&session.session, &news, &mut stream.told) {
                    let _closed = stream.sender.send(StreamNote::Event(event));
                }
            }
        }
        held.news = Some(news);
        Ok(())
    }
}
