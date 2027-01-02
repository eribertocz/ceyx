//! The openings kept with a session (CON-9.11, STO-7.9): each with the ticket of its session of
//! Accipiter, which follows the rules of a token (SGN-5.6) and never leaves the sealed step.

use std::time::Duration;

use ceyx_accipiter_client::{SessionIdentifier, SessionTicket};
use ceyx_clock_and_randomness::{Randomness, WallTime, random_bytes};
use ceyx_contracts::document::{Identifier, Node};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{Identity, Instant, OpeningSession, OpeningSessionKind};
use ceyx_index::session::{instant_node, instant_of};

use crate::attempt::base64url;

/// How long an opening lives after its last use [Default] (CON-9.10).
pub const OPENING_LIFE: Duration = Duration::from_mins(30);

/// How long after the last use written an opening writes the next one, so that a call makes no
/// write of its own: as "last used" of the session (STO-7.1).
pub const OPENING_USE_PERIOD: Duration = Duration::from_mins(5);

/// The most openings a session keeps, so that its step stays within its size (STO-7.6): the one used
/// longest ago ends when another one enters.
pub const MOST_OPENINGS: usize = 200;

/// The random bytes of the identifier of an opening: 128 bits (CON-9.10).
const OPEN_BYTES: usize = 16;

/// The identifier of a new opening, from `randomness`: 22 characters of base64url (CON-9.12).
///
/// # Errors
///
/// The failure of `randomness`.
pub fn new_open(randomness: &dyn Randomness) -> Result<String, Failure> {
    let bytes = random_bytes::<OPEN_BYTES>(randomness)?;
    Ok(base64url(&bytes))
}

/// An opening, as its session keeps it. Its `Debug` shows no ticket (ENG-3.10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredOpening {
    /// Its identifier, 128 random bits in base64url (CON-9.10).
    pub open: String,
    /// The dashboard.
    pub dashboard: Identifier,
    /// The version.
    pub version: Identity,
    /// The ticket of its session of Accipiter.
    pub ticket: SessionTicket,
    /// The identifier of that session, which every receipt of it carries.
    pub session: SessionIdentifier,
    /// The version of the model that session pinned.
    pub model: String,
    /// What Accipiter said of the session when the dashboard was opened (CON-9.12).
    pub description: OpeningSession,
    /// When it was last used, as written.
    pub last_used: WallTime,
}

impl StoredOpening {
    /// Whether it ended by `now`: 30 minutes after its last use (CON-9.10).
    #[must_use]
    pub fn has_ended(&self, now: WallTime) -> bool {
        is_past(self.last_used, OPENING_LIFE, now)
    }

    /// Whether a use at `now` is written: 5 minutes after the last one written.
    #[must_use]
    pub fn writes_use(&self, now: WallTime) -> bool {
        is_past(self.last_used, OPENING_USE_PERIOD, now)
    }

    /// The node of the opening in the body of a step; `None` when an instant is outside the integers
    /// a body holds.
    pub(super) fn node(&self) -> Option<Node> {
        let text = |name: &str, value: &str| (name.to_owned(), Node::Text(value.to_owned()));
        let truth = |name: &str, value| (name.to_owned(), Node::Boolean(value));
        let of = &self.description;
        Some(Node::Object(vec![
            text("dashboard", self.dashboard.as_str()),
            text("ends_at", of.ends_at.as_str()),
            truth("expiry_shortened", of.expiry_shortened),
            truth("has_live_tables", of.has_live_tables),
            text("kind", of.kind.as_str()),
            ("last_used".to_owned(), instant_node(self.last_used)?),
            text("model", &self.model),
            text("open", &self.open),
            text("publication", &of.publication),
            text("published_at", of.published_at.as_str()),
            text("reference_time", of.reference_time.as_str()),
            text("session", &self.session.0),
            text("ticket", self.ticket.expose()),
            text("time_zone", &of.time_zone),
            text("version", self.version.as_str()),
        ]))
    }

    /// The opening `node` holds, or `None` when it holds none.
    pub(super) fn read(node: &Node) -> Option<Self> {
        let Node::Object(members) = node else {
            return None;
        };
        let member = |name: &str| {
            let mut members = members.iter();
            members.find_map(|(found, value)| (found == name).then_some(value))
        };
        let text = |name: &str| match member(name)? {
            Node::Text(text) => Some(text.as_str()),
            _ => None,
        };
        let truth = |name: &str| match member(name)? {
            Node::Boolean(value) => Some(*value),
            _ => None,
        };
        let instant = |name: &str| Instant::parse(text(name)?);
        Some(Self {
            open: text("open")?.to_owned(),
            dashboard: Identifier::parse(text("dashboard")?)?,
            version: Identity::parse(text("version")?)?,
            ticket: SessionTicket::new(text("ticket")?.to_owned()),
            session: SessionIdentifier(text("session")?.to_owned()),
            model: text("model")?.to_owned(),
            description: OpeningSession {
                ends_at: instant("ends_at")?,
                expiry_shortened: truth("expiry_shortened")?,
                has_live_tables: truth("has_live_tables")?,
                kind: OpeningSessionKind::from_text(text("kind")?)?,
                publication: text("publication")?.to_owned(),
                published_at: instant("published_at")?,
                reference_time: instant("reference_time")?,
                time_zone: text("time_zone")?.to_owned(),
            },
            last_used: instant_of(member("last_used")?)?,
        })
    }
}

/// Whether `period` or more passed from `since` to `now`.
fn is_past(since: WallTime, period: Duration, now: WallTime) -> bool {
    let period = i128::try_from(period.as_nanos()).unwrap_or(i128::MAX);
    now.unix_nanoseconds() - since.unix_nanoseconds() >= period
}

/// Keeps `opening` among `openings` at `now`, in the place of the one of the same `open`: those that
/// ended leave, and the one used longest ago when there are more than [`MOST_OPENINGS`].
pub fn keep_opening(openings: &mut Vec<StoredOpening>, opening: StoredOpening, now: WallTime) {
    openings.retain(|held| held.open != opening.open && !held.has_ended(now));
    if openings.len() >= MOST_OPENINGS {
        let oldest = openings
            .iter()
            .enumerate()
            .min_by_key(|(_, held)| held.last_used.unix_nanoseconds())
            .map(|(place, _)| place);
        if let Some(place) = oldest {
            openings.remove(place);
        }
    }
    openings.push(opening);
}

/// What changes in an opening that a session keeps. Its `Debug` shows no ticket (ENG-3.10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpeningChange {
    /// It was used at this instant (CON-9.10).
    Used(WallTime),
    /// Its session of Accipiter was opened again (CON-9.15).
    Reopened {
        /// The ticket of the session that ended.
        from: SessionTicket,
        /// The opening, with the new session.
        opening: Box<StoredOpening>,
    },
}

impl OpeningChange {
    /// Makes the change in `held`, and says whether there was one: a use is never moved back, and a
    /// session opened again takes the place only of the one that ended, not of one that another query
    /// or another server opened meanwhile.
    pub fn apply(&self, held: &mut StoredOpening) -> bool {
        match self {
            Self::Used(now) => {
                let is_later = now.unix_nanoseconds() > held.last_used.unix_nanoseconds();
                if is_later {
                    held.last_used = *now;
                }
                is_later
            }
            Self::Reopened { from, opening } => {
                let is_it = held.ticket == *from;
                if is_it {
                    *held = StoredOpening {
                        last_used: held.last_used,
                        ..(**opening).clone()
                    };
                }
                is_it
            }
        }
    }
}

/// Makes `change` in the opening `open` of `openings`, and says whether there was one: an opening that
/// was closed meanwhile does not come back.
pub fn change_opening(openings: &mut [StoredOpening], open: &str, change: &OpeningChange) -> bool {
    let mut held = openings.iter_mut();
    let held = held.find(|held| held.open == open);
    held.is_some_and(|held| change.apply(held))
}
