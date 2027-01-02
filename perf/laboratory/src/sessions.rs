//! The sessions: opened, described, renewed and closed as Accipiter does (Accipiter SES-3,
//! SES-5), each with a signed ticket. One opens on the current publication, on one that another open
//! session pinned before, by its `manifest_id`, or at an instant (`at`, Accipiter SES-4.1): the last
//! is always of the kind `past`, and the one before when its publication is no longer the current.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use serde_json::{Map, Value, json};

use crate::instant;
use crate::problem::Problem;
use crate::receipts::PUBLISHED_AT;
use crate::signing::Key;

/// The type of a ticket.
const TICKET_TYPE: &str = "accipiter-session+jwt";

/// How long a session lasts when nobody says (Accipiter SES-3.6).
const DEFAULT_SECONDS: u64 = 8 * 3_600;

/// How long a session lasts at most (Accipiter SES-3.6).
const MOST_SECONDS: u64 = 24 * 3_600;

/// The time zone of the business.
pub(crate) const TIME_ZONE: &str = "America/La_Paz";

/// What is current when a session opens: the version of the model and the publication.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Current {
    /// The version of the model.
    pub(crate) model: String,
    /// The publication.
    pub(crate) manifest_id: String,
}

/// A session.
#[derive(Clone, Debug)]
pub(crate) struct Session {
    /// Its identifier.
    pub(crate) id: String,
    /// Its owner.
    owner: String,
    /// What it pinned.
    pub(crate) pinned: Current,
    /// Its "now", as it was sent.
    pub(crate) reference_time: String,
    /// When it ends, since 1970-01-01T00:00:00Z.
    expires: Duration,
    /// Whether its duration was shortened.
    is_shortened: bool,
    /// `current`, or `past` for one opened on a publication before the current one or at an instant.
    kind: &'static str,
}

/// What a person asks of a session when it opens or renews.
#[derive(Debug, Default)]
pub(crate) struct Wanted {
    /// The "now".
    reference_time: Option<String>,
    /// The duration in seconds.
    seconds: Option<u64>,
    /// The publication; the current one when absent.
    manifest_id: Option<String>,
    /// The past instant whose publication is wanted (Accipiter SES-4.1).
    at: Option<String>,
}

impl Wanted {
    /// Reads the body of a request that opens a session, or renews it when it `is_renewal`.
    ///
    /// # Errors
    ///
    /// The error of Accipiter for the first member that is wrong.
    pub(crate) fn read(body: &[u8], is_renewal: bool) -> Result<Self, Problem> {
        if body.is_empty() {
            return Ok(Self::default());
        }
        let members: Map<String, Value> =
            serde_json::from_slice(body).map_err(|_| Problem::malformed(""))?;
        let mut wanted = Self::default();
        let mut refusal = None;
        for (name, value) in members {
            let wrong = || Problem::malformed(&format!("/{name}"));
            match (name.as_str(), is_renewal) {
                ("reference_time", _) => {
                    let text = value.as_str().filter(|text| instant::is_instant(text));
                    wanted.reference_time = Some(text.ok_or_else(wrong)?.to_owned());
                }
                ("duration_seconds", false) => {
                    let seconds = value.as_u64().filter(|seconds| *seconds > 0);
                    wanted.seconds = Some(seconds.ok_or_else(wrong)?);
                }
                // The one time zone a session of the business has.
                ("time_zone", false) if value == TIME_ZONE => {}
                ("time_zone", false) => refusal = Some("ACC_SES_TIME_ZONE_NOT_ALLOWED"),
                ("manifest_id", false) => {
                    wanted.manifest_id = Some(value.as_str().ok_or_else(wrong)?.to_owned());
                }
                ("at", false) => {
                    let text = value.as_str().filter(|text| instant::is_instant(text));
                    wanted.at = Some(text.ok_or_else(wrong)?.to_owned());
                }
                _ => return Err(wrong()),
            }
        }
        refusal.map_or(Ok(wanted), |code| Err(Problem::of(code)))
    }
}

impl Session {
    /// Opens a session of `owner` with what is `current`.
    pub(crate) fn open(id: String, owner: &str, current: Current, wanted: Wanted) -> Self {
        let now = instant::now();
        let seconds = wanted.seconds.unwrap_or(DEFAULT_SECONDS);
        let is_past = wanted.at.is_some()
            || wanted
                .manifest_id
                .as_ref()
                .is_some_and(|manifest_id| *manifest_id != current.manifest_id);
        let pinned = Current {
            manifest_id: wanted.manifest_id.unwrap_or(current.manifest_id),
            ..current
        };
        Self {
            id,
            owner: owner.to_owned(),
            pinned,
            reference_time: wanted
                .reference_time
                .or(wanted.at)
                .unwrap_or_else(|| instant::with_microseconds(now)),
            expires: Duration::from_secs(now.as_secs() + seconds.min(MOST_SECONDS)),
            is_shortened: seconds > MOST_SECONDS,
            kind: if is_past { "past" } else { "current" },
        }
    }

    /// Its ticket, signed with `key`.
    fn ticket(&self, key: &Key) -> String {
        let claims = json!({
            "iss": "https://accipiter.company.example",
            "jti": self.id,
            "issuer_id": "corporate",
            "sub": self.owner,
            "iat": instant::now().as_secs(),
            "exp": self.expires.as_secs(),
            "env": "prod",
            "model": self.pinned.model,
            "manifest": self.pinned.manifest_id,
            "ref": self.reference_time,
            "tz": TIME_ZONE,
            "kind": self.kind,
            "short": self.is_shortened,
        });
        key.sign(TICKET_TYPE, &claims)
    }

    /// Its description.
    pub(crate) fn description(&self) -> Value {
        json!({
            "contract": "accipiter.session",
            "contract_version": "1.0.0",
            "session_id": self.id,
            "kind": self.kind,
            "model": self.pinned.model,
            "manifest_id": self.pinned.manifest_id,
            "published_at": PUBLISHED_AT,
            "reference_time": self.reference_time,
            "time_zone": TIME_ZONE,
            "expires_at": instant::with_seconds(self.expires),
            "expiry_shortened": self.is_shortened,
            "has_live_tables": false,
        })
    }

    /// What a renewal would change, with what is `current` (Accipiter SES-5.3).
    pub(crate) fn changed(&self, current: &Current) -> Vec<&'static str> {
        let data = self.pinned.manifest_id != current.manifest_id;
        let model = self.pinned.model != current.model;
        [(data, "data"), (model, "model")]
            .into_iter()
            .filter_map(|(is_changed, what)| is_changed.then_some(what))
            .collect()
    }

    /// Whether it ended.
    pub(crate) fn is_expired(&self) -> bool {
        instant::now() >= self.expires
    }
}

/// The open sessions, by their tickets.
pub(crate) struct Sessions {
    /// The key of the tickets, which signs nothing else.
    key: Key,
    /// The sessions.
    open: BTreeMap<String, Session>,
    /// The tickets that were closed.
    closed: BTreeSet<String>,
}

impl Sessions {
    /// No session; nothing when the library refuses the key.
    pub(crate) fn new() -> Option<Self> {
        Some(Self {
            key: Key::of("ceyx laboratory session key")?,
            open: BTreeMap::new(),
            closed: BTreeSet::new(),
        })
    }

    /// Checks that the publication `wanted` names is one that Accipiter keeps: the current one, or one
    /// that an open session pinned before.
    ///
    /// # Errors
    ///
    /// `ACC_SES_PUBLICATION_NOT_AVAILABLE`.
    pub(crate) fn check_publication(
        &self,
        wanted: &Wanted,
        current: &Current,
    ) -> Result<(), Problem> {
        let is_kept = wanted.manifest_id.as_ref().is_none_or(|manifest_id| {
            let mut sessions = self.open.values();
            *manifest_id == current.manifest_id
                || sessions.any(|session| session.pinned.manifest_id == *manifest_id)
        });
        is_kept
            .then_some(())
            .ok_or_else(|| Problem::of("ACC_SES_PUBLICATION_NOT_AVAILABLE"))
    }

    /// Forgets every session.
    pub(crate) fn forget(&mut self) {
        self.open.clear();
        self.closed.clear();
    }

    /// Keeps `session` and gives its description with its ticket.
    pub(crate) fn keep(&mut self, session: Session) -> Value {
        let ticket = session.ticket(&self.key);
        let mut description = session.description();
        description["ticket"] = json!(ticket);
        self.open.insert(ticket, session);
        description
    }

    /// The session of `ticket`, of `person`; one that ended only when it `may_be_expired`.
    ///
    /// # Errors
    ///
    /// The error of Accipiter, which never says which check failed but the expiry.
    pub(crate) fn find(
        &self,
        ticket: Option<&str>,
        person: &str,
        may_be_expired: bool,
    ) -> Result<Session, Problem> {
        let session = ticket
            .filter(|ticket| !self.closed.contains(*ticket))
            .and_then(|ticket| self.open.get(ticket))
            .filter(|session| session.owner == person)
            .ok_or_else(|| Problem::of("ACC_SES_TICKET_INVALID"))?;
        if session.is_expired() && !may_be_expired {
            return Err(Problem::of("ACC_SES_EXPIRED"));
        }
        Ok(session.clone())
    }

    /// Closes the session of `ticket`.
    pub(crate) fn close(&mut self, ticket: &str) {
        self.closed.insert(ticket.to_owned());
    }
}
