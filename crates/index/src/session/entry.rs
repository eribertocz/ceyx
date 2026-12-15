//! What the index holds of a session, and how the step of a session carries it (SGN-4.2,
//! SGN-4.10, STO-5.2).
//!
//! A session step holds a state body of the contract [`SESSION_CONTRACT`]: the fields of its
//! entry ([`SessionEntry::fields`]) and the others its owner, Sign-in, keeps. The step that ends a
//! session holds a body of the contract [`SESSION_END_CONTRACT`]. Both bodies stay inside sealed
//! steps (STO-7.6).

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::{Node, SafeInteger};
use ceyx_contracts::generated::{SessionsSessionKind, StepBody};
use ceyx_storage::sequence::{SequenceName, Step};

/// The contract of the body of a live session.
pub const SESSION_CONTRACT: &str = "ceyx.session";

/// The contract of the body of the step that ends a session.
pub const SESSION_END_CONTRACT: &str = "ceyx.session_end";

/// The version of both contracts.
pub const SESSION_BODY_VERSION: &str = "1.0.0";

/// The prefix of the sequence of a session (STO-2.3).
const SESSIONS: &str = "sessions/";

/// Nanoseconds in a millisecond.
const NANOSECONDS_PER_MILLISECOND: i128 = 1_000_000;

/// The person of a session: the pair of the issuer and `sub` (SGN-3.7).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SessionPerson {
    /// The issuer, `iss`.
    issuer: String,
    /// The subject, `sub`.
    subject: String,
}

impl SessionPerson {
    /// The person of `issuer` and `subject`.
    #[must_use]
    pub const fn new(issuer: String, subject: String) -> Self {
        Self { issuer, subject }
    }

    /// The issuer.
    #[must_use]
    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    /// The subject at that issuer.
    #[must_use]
    pub fn subject(&self) -> &str {
        &self.subject
    }
}

/// What every server knows of a session (SGN-4.10): the person, the provider's `sid` when
/// given, the kind and when it started, in whole milliseconds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionEntry {
    /// The person.
    pub person: SessionPerson,
    /// The provider's own session identifier, when the ID token gave one.
    pub sid: Option<String>,
    /// The kind of the session (SGN-4.9).
    pub kind: SessionsSessionKind,
    /// When it started, in whole milliseconds.
    pub started: WallTime,
}

impl SessionEntry {
    /// The fields of the entry in a session body, without `contract` and `contract_version`:
    /// `issuer`, `kind`, `sid` (absent when there is none), `started` and `subject`. `None` when
    /// `started` is outside the integers a body holds.
    #[must_use]
    pub fn fields(&self) -> Option<Vec<(String, Node)>> {
        let mut fields = vec![
            text("issuer", self.person.issuer()),
            ("kind".to_owned(), self.kind.to_node()),
            ("started".to_owned(), instant_node(self.started)?),
            text("subject", self.person.subject()),
        ];
        if let Some(sid) = &self.sid {
            fields.push(text("sid", sid));
        }
        Some(fields)
    }

    /// The entry a session body holds, or `None` when `body` is not a session body.
    #[must_use]
    pub fn read(body: &StepBody) -> Option<Self> {
        if !is_body_of(body, SESSION_CONTRACT) {
            return None;
        }
        let text_of = |name| match body_field(body, name) {
            Some(Node::Text(value)) => Some(value.clone()),
            _ => None,
        };
        let sid = match body_field(body, "sid") {
            None => None,
            Some(Node::Text(sid)) => Some(sid.clone()),
            Some(_) => return None,
        };
        Some(Self {
            person: SessionPerson::new(text_of("issuer")?, text_of("subject")?),
            sid,
            kind: SessionsSessionKind::from_node(body_field(body, "kind")?)?,
            started: instant_of(body_field(body, "started")?)?,
        })
    }
}

/// What the last step of a session's sequence says of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionState {
    /// A void step: the act that would have created it was settled without it (STO-5.8), so
    /// the session never was.
    Never,
    /// A live session, with its entry.
    Live(SessionEntry),
    /// The session ended: its step ends it, or holds no session body, which closes it
    /// (SGN-1.2).
    Ended,
}

impl SessionState {
    /// What `step`, the last step of a session's sequence, says of the session.
    #[must_use]
    pub fn of(step: &Step) -> Self {
        if step.is_void() {
            return Self::Never;
        }
        step.document()
            .body
            .as_ref()
            .and_then(SessionEntry::read)
            .map_or(Self::Ended, Self::Live)
    }
}

/// The state body that ends a session.
#[must_use]
pub fn session_end_body() -> StepBody {
    StepBody {
        contract: SESSION_END_CONTRACT.to_owned(),
        contract_version: SESSION_BODY_VERSION.to_owned(),
        as_read: Node::Object(vec![
            text("contract", SESSION_END_CONTRACT),
            text("contract_version", SESSION_BODY_VERSION),
        ]),
    }
}

/// Whether `sequence` is the sequence of a session (STO-2.3).
#[must_use]
pub fn is_session_sequence(sequence: &SequenceName) -> bool {
    sequence.as_str().starts_with(SESSIONS)
}

/// Whether `body` is of `contract`, at the version of session bodies.
#[must_use]
pub fn is_body_of(body: &StepBody, contract: &str) -> bool {
    body.contract == contract && body.contract_version == SESSION_BODY_VERSION
}

/// The field `name` of `body`, or `None` when it has none.
#[must_use]
pub fn body_field<'a>(body: &'a StepBody, name: &str) -> Option<&'a Node> {
    let Node::Object(fields) = &body.as_read else {
        return None;
    };
    fields
        .iter()
        .find(|(found, _)| found == name)
        .map(|(_, value)| value)
}

/// `instant` as a body holds it: its whole milliseconds since 1970, or `None` outside the
/// integers a body holds.
#[must_use]
pub fn instant_node(instant: WallTime) -> Option<Node> {
    let milliseconds = i64::try_from(instant.unix_milliseconds()).ok()?;
    Some(Node::Integer(SafeInteger::new(milliseconds)?))
}

/// The instant a body holds as `node`, or `None` when it is not an integer.
#[must_use]
pub fn instant_of(node: &Node) -> Option<WallTime> {
    let Node::Integer(milliseconds) = node else {
        return None;
    };
    Some(WallTime::from_unix_nanoseconds(
        i128::from(milliseconds.get()) * NANOSECONDS_PER_MILLISECOND,
    ))
}

/// `instant` without what it holds beyond whole milliseconds, as a body keeps it.
#[must_use]
pub fn whole_milliseconds(instant: WallTime) -> WallTime {
    WallTime::from_unix_nanoseconds(instant.unix_milliseconds() * NANOSECONDS_PER_MILLISECOND)
}

/// The field `name` holding the text `value`.
fn text(name: &str, value: &str) -> (String, Node) {
    (name.to_owned(), Node::Text(value.to_owned()))
}
