//! What the server keeps per session, in its sealed step (SGN-4.2): the person, the role, the
//! groups used, the kind, the device kind, the tokens, when it started, when it was last used,
//! the provider's `sid` and the openings of the session (CON-9.11).
//!
//! The body never leaves the sealed step (STO-7.6).

use std::fmt;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::{Node, SafeInteger};
use ceyx_contracts::generated::{SessionsSessionDevice, StepBody};
use ceyx_index::session::{
    SESSION_BODY_VERSION, SESSION_CONTRACT, SessionEntry, body_field, instant_node, instant_of,
};
use ceyx_roles::{Groups, Role};
use ceyx_storage::sequence::{NewStep, StepHolding};
use ceyx_storage::session::TokenGeneration;

use super::openings::StoredOpening;
use crate::accipiter_token::TokenAcceptance;
use crate::attempt::SecretText;

/// The tokens of a session (SGN-4.2, STO-7.2). Its `Debug` shows none of them (SGN-1.3).
#[derive(Clone, PartialEq, Eq)]
pub struct SessionTokens {
    /// The access token.
    pub access_token: SecretText,
    /// The refresh token, when the provider gave one.
    pub refresh_token: Option<SecretText>,
    /// When the access token expires, in whole milliseconds, when the provider said.
    pub access_expires: Option<WallTime>,
    /// The generation of the tokens (STO-7.2).
    pub generation: TokenGeneration,
    /// Whether Accipiter takes the access token (SGN-5.2).
    pub acceptance: TokenAcceptance,
}

impl fmt::Debug for SessionTokens {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SessionTokens")
            .field("generation", &self.generation)
            .finish_non_exhaustive()
    }
}

/// What the server keeps of a live session (SGN-4.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionRecord {
    /// What every server knows of it: the person, the `sid`, the kind and when it started
    /// (SGN-4.10).
    pub entry: SessionEntry,
    /// The role.
    pub role: Role,
    /// The groups the role was worked out from.
    pub groups: Groups,
    /// The device kind (SGN-4.15).
    pub device: SessionsSessionDevice,
    /// When it was last used, in whole milliseconds (SGN-4.8).
    pub last_used: WallTime,
    /// The tokens.
    pub tokens: SessionTokens,
    /// The openings of the session (CON-9.11).
    pub openings: Vec<StoredOpening>,
}

impl SessionRecord {
    /// The state step that holds the record, or `None` when an instant is outside the integers
    /// a body holds.
    #[must_use]
    pub fn step(&self) -> Option<NewStep> {
        let mut fields = self.entry.fields()?;
        fields.extend([
            text("contract", SESSION_CONTRACT),
            text("contract_version", SESSION_BODY_VERSION),
            text("role", role_name(self.role)),
            (
                "groups".to_owned(),
                Node::List(self.groups.iter().map(text_node).collect()),
            ),
            ("device".to_owned(), self.device.to_node()),
            ("last_used".to_owned(), instant_node(self.last_used)?),
            text("access_token", self.tokens.access_token.expose()),
            (
                "generation".to_owned(),
                generation_node(self.tokens.generation)?,
            ),
        ]);
        if let Some(refresh) = &self.tokens.refresh_token {
            fields.push(text("refresh_token", refresh.expose()));
        }
        if let Some(expires) = self.tokens.access_expires {
            fields.push(("access_expires".to_owned(), instant_node(expires)?));
        }
        if let Some(name) = self.tokens.acceptance.name() {
            fields.push(text("acceptance", name));
        }
        if !self.openings.is_empty() {
            let openings = self.openings.iter().map(StoredOpening::node);
            fields.push((
                "openings".to_owned(),
                Node::List(openings.collect::<Option<_>>()?),
            ));
        }
        fields.sort_by(|left, right| left.0.cmp(&right.0));
        Some(NewStep {
            holding: StepHolding::State(StepBody {
                contract: SESSION_CONTRACT.to_owned(),
                contract_version: SESSION_BODY_VERSION.to_owned(),
                as_read: Node::Object(fields),
            }),
            record_id: None,
            claim: None,
        })
    }

    /// The record `body` holds, or `None` when it holds none.
    #[must_use]
    pub fn read(body: &StepBody) -> Option<Self> {
        let entry = SessionEntry::read(body)?;
        let text_of = |name| match body_field(body, name) {
            Some(Node::Text(value)) => Some(value.clone()),
            _ => None,
        };
        let Some(Node::Integer(generation)) = body_field(body, "generation") else {
            return None;
        };
        let tokens = SessionTokens {
            access_token: SecretText::new(text_of("access_token")?),
            refresh_token: match body_field(body, "refresh_token") {
                None => None,
                Some(Node::Text(token)) => Some(SecretText::new(token.clone())),
                Some(_) => return None,
            },
            access_expires: match body_field(body, "access_expires") {
                None => None,
                Some(node) => Some(instant_of(node)?),
            },
            generation: TokenGeneration::new(u64::try_from(generation.get()).ok()?)?,
            acceptance: TokenAcceptance::of(text_of("acceptance").as_deref()),
        };
        let openings = match body_field(body, "openings") {
            None => Vec::new(),
            Some(Node::List(items)) => items
                .iter()
                .map(StoredOpening::read)
                .collect::<Option<_>>()?,
            Some(_) => return None,
        };
        Some(Self {
            entry,
            role: role_of(&text_of("role")?)?,
            groups: groups_of(body_field(body, "groups")?)?,
            device: SessionsSessionDevice::from_node(body_field(body, "device")?)?,
            last_used: instant_of(body_field(body, "last_used")?)?,
            tokens,
            openings,
        })
    }
}

/// The name of `role` in a body.
const fn role_name(role: Role) -> &'static str {
    match role {
        Role::Reader => "reader",
        Role::Author => "author",
        Role::Administrator => "administrator",
    }
}

/// The role named `name` in a body, or `None`.
fn role_of(name: &str) -> Option<Role> {
    Role::ALL.into_iter().find(|role| role_name(*role) == name)
}

/// The groups of the list `node`, or `None` when it is not a list of texts.
fn groups_of(node: &Node) -> Option<Groups> {
    let Node::List(items) = node else {
        return None;
    };
    items
        .iter()
        .all(|item| matches!(item, Node::Text(_)))
        .then(|| Groups::from_claim(Some(node)))
}

/// The node of the token generation `generation`. A generation is at most 999 999 999 999
/// (STO-7.2), under 2^53, so it is always a safe integer and the answer is never `None`.
fn generation_node(generation: TokenGeneration) -> Option<Node> {
    i64::try_from(generation.get())
        .ok()
        .and_then(SafeInteger::new)
        .map(Node::Integer)
}

/// The field `name` holding the text `value`.
fn text(name: &str, value: &str) -> (String, Node) {
    (name.to_owned(), text_node(value))
}

/// The node of the text `value`.
fn text_node(value: &str) -> Node {
    Node::Text(value.to_owned())
}
