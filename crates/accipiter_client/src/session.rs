//! The sessions of Accipiter (`accipiter.session`, CON-1.22).

use ceyx_contracts::generated::{Instant, OpeningSession};

use crate::caller::SessionTicket;

/// The moment a session is asked for (CON-9.15, PRF-6.18).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionMoment {
    /// The instant of "today".
    pub reference_time: Instant,
    /// The IANA name of the time zone; `None` leaves it to Accipiter.
    pub time_zone: Option<String>,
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
    /// What Accipiter says of it, in the form of an opening (CON-9.12).
    pub description: OpeningSession,
}

/// The news of a session (CON-14.7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct News {
    /// The publication Accipiter has now, of data or of the model; every opening of another one is
    /// told `data_published` (CON-14.9).
    pub publication: String,
}
