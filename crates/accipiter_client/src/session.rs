//! The sessions of Accipiter (`accipiter.session`, CON-1.22).

use std::time::Duration;

use ceyx_contracts::document::{Node, SafeInteger, canonical_bytes};
use ceyx_contracts::generated::{Instant, OpeningSession, OpeningSessionKind};

use crate::caller::SessionTicket;
use crate::document::{boolean, list, object, of_contract, text};
use crate::instants::in_utc;

/// The moment a session is asked for (CON-9.15, PRF-6.18).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionMoment {
    /// The instant of "today".
    pub reference_time: Instant,
    /// The IANA name of the time zone; `None` leaves it to Accipiter.
    pub time_zone: Option<String>,
    /// How long the session is to live: the longest the capabilities allow (CON-9.15); `None`
    /// leaves it to Accipiter.
    pub life: Option<Duration>,
}

/// The session to open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionOpening {
    /// On the current publication.
    Current(SessionMoment),
    /// On the publication `publication`, a session `past` when it is no longer the current one
    /// (CON-9.15).
    Of {
        /// The `manifest_id` of the publication.
        publication: String,
        /// The moment.
        moment: SessionMoment,
    },
    /// On the publication in force at the instant `at`: a session in the past (DSH-7.7).
    At {
        /// The instant.
        at: Instant,
        /// The moment.
        moment: SessionMoment,
    },
}

/// The identifier Accipiter gives a session. It is no secret: the ticket is.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SessionIdentifier(pub String);

/// A session Accipiter opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenedSession {
    /// Its ticket.
    pub ticket: SessionTicket,
    /// Its identifier, which every receipt of it carries (RCT-2.4).
    pub identifier: SessionIdentifier,
    /// The version of the model it pinned.
    pub model: String,
    /// What Accipiter says of it, in the form of an opening (CON-9.12).
    pub description: OpeningSession,
}

/// What Accipiter has now that is not what a session pinned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Changed {
    /// Whether it has another publication.
    pub data: bool,
    /// Whether it has another active model.
    pub model: bool,
}

/// The news of a session (CON-14.7), as Accipiter tells them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct News {
    /// What changed since the session was opened.
    pub changed: Changed,
    /// Whether the session can still be used.
    pub usable: bool,
}

/// The body that asks for the session `opening` (Accipiter SES-3.10).
pub(crate) fn opening_body(opening: &SessionOpening) -> Vec<u8> {
    let (publication, at, moment) = match opening {
        SessionOpening::Current(moment) => (None, None, moment),
        SessionOpening::Of {
            publication,
            moment,
        } => (Some(publication), None, moment),
        SessionOpening::At { at, moment } => (None, Some(at), moment),
    };
    let life = moment
        .life
        .and_then(|life| i64::try_from(life.as_secs()).ok())
        .and_then(SafeInteger::new)
        .map(|seconds| ("duration_seconds".to_owned(), Node::Integer(seconds)));
    let members = [
        ("at", at.map(Instant::as_str)),
        ("manifest_id", publication.map(String::as_str)),
        ("reference_time", Some(moment.reference_time.as_str())),
        ("time_zone", moment.time_zone.as_deref()),
    ];
    let written = members.into_iter().filter_map(|(name, value)| {
        value.map(|value| (name.to_owned(), Node::Text(value.to_owned())))
    });
    canonical_bytes(&Node::Object(written.chain(life).collect()))
}

/// The session `body` describes, an `accipiter.session` with its ticket; `None` when it is not one.
pub(crate) fn read_session(body: &[u8]) -> Option<OpenedSession> {
    let document = of_contract(body, "accipiter.session")?;
    let owned = |name: &str| text(&document, name).map(str::to_owned);
    let instant = |name: &str| in_utc(text(&document, name)?);
    Some(OpenedSession {
        ticket: SessionTicket::new(owned("ticket")?),
        identifier: SessionIdentifier(owned("session_id")?),
        model: owned("model")?,
        description: OpeningSession {
            ends_at: instant("expires_at")?,
            expiry_shortened: boolean(&document, "expiry_shortened")?,
            has_live_tables: boolean(&document, "has_live_tables")?,
            kind: OpeningSessionKind::from_text(text(&document, "kind")?)?,
            publication: owned("manifest_id")?,
            published_at: instant("published_at")?,
            reference_time: instant("reference_time")?,
            time_zone: owned("time_zone")?,
        },
    })
}

/// The news `body` holds (Accipiter SES-5.2); `None` when it holds none.
pub(crate) fn read_news(body: &[u8]) -> Option<News> {
    let document = object(body)?;
    let changed = list(&document, "changed")?;
    let has = |what: &str| changed.contains(&Node::Text(what.to_owned()));
    Some(News {
        changed: Changed {
            data: has("data"),
            model: has("model"),
        },
        usable: boolean(&document, "usable")?,
    })
}
