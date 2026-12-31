//! Creating a session at sign-in (SGN-4.1, SGN-4.2, SGN-4.10): a new identifier, its first
//! step sealed, announced in the feed before it is written and `done` after (STO-5.1, STO-5.8).

use std::time::Duration;

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::Node;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{SessionsSessionDevice, SessionsSessionKind};
use ceyx_http_server::{CookieName, CookieValue, SetCookie};
use ceyx_index::session::{SessionEntry, SessionPerson, whole_milliseconds};
use ceyx_roles::{Groups, Role};
use ceyx_storage::feed::{FeedRecord, FeedWriter, Outcome};
use ceyx_storage::sequence::{SequenceName, StepNumber, WriteOutcome};
use ceyx_storage::session::{HeldSessions, SessionIdentifier, TokenGeneration};

use super::record::{SessionRecord, SessionTokens};
use super::sessions::{Sessions, ValidSession};
use crate::accipiter_token::TokenAcceptance;
use crate::attempt::ExchangedTokens;
use crate::id_token::{SignedInPerson, ValidatedIdToken};

/// The claim of the provider's own session identifier.
const SID_CLAIM: &str = "sid";

/// A session to create at the end of a sign-in: its person, role and groups, the `sid` of its
/// ID token, its kind, its device kind and the tokens of the sign-in.
#[derive(Debug)]
pub struct NewSession {
    /// The person.
    person: SessionPerson,
    /// The role.
    role: Role,
    /// The groups the role was worked out from.
    groups: Groups,
    /// The provider's own session identifier, when the ID token gave one.
    sid: Option<String>,
    /// The kind (SGN-4.9).
    kind: SessionsSessionKind,
    /// The device kind (SGN-4.15).
    device: SessionsSessionDevice,
    /// The tokens of the sign-in.
    tokens: ExchangedTokens,
    /// Whether Accipiter takes the access token (SGN-5.2).
    acceptance: TokenAcceptance,
}

impl NewSession {
    /// The session of `person`, signed in with `token` and `tokens`, of `kind` on a device of
    /// `device` ([`device_kind`](super::device_kind)). The `sid` is the claim `sid` of `token`
    /// when it is a text. The ID token itself is not kept (SGN-1.3).
    #[must_use]
    pub fn at_sign_in(
        person: &SignedInPerson,
        token: &ValidatedIdToken,
        tokens: ExchangedTokens,
        kind: SessionsSessionKind,
        device: SessionsSessionDevice,
    ) -> Self {
        let sid = match token.claim(SID_CLAIM) {
            Some(Node::Text(sid)) => Some(sid.clone()),
            _ => None,
        };
        let identity = person.identity();
        Self {
            person: SessionPerson::new(identity.issuer().to_owned(), identity.subject().to_owned()),
            role: person.role(),
            groups: person.groups().clone(),
            sid,
            kind,
            device,
            tokens,
            acceptance: TokenAcceptance::Unknown,
        }
    }

    /// The session, whose access token Accipiter takes or not as `acceptance` says (SGN-5.2).
    #[must_use]
    pub const fn with_acceptance(mut self, acceptance: TokenAcceptance) -> Self {
        self.acceptance = acceptance;
        self
    }
}

/// A session created: the cookie that carries its identifier (SGN-4.1), and the session.
#[derive(Debug)]
pub struct CreatedSession {
    /// The cookie `__Host-Http-ceyx-session` with the 256 bits of the identifier.
    pub cookie: SetCookie,
    /// The session.
    pub session: ValidSession,
}

impl Sessions<'_> {
    /// Creates the session `new` (SGN-4.1, SGN-4.2, SGN-4.10): an identifier of 256 bits of the
    /// randomness port, new at every sign-in; started and last used now, on the clock port, in
    /// whole milliseconds (SGN-1.6); its first step sealed in the sequence named by the digest of
    /// the identifier. The step is announced in `feed` before it is written and followed by its
    /// `done` (STO-5.1, STO-5.8); the index and `memory` hold the session at once (STO-5.3,
    /// STO-7.7). The identifier is carried only by the cookie answered.
    ///
    /// # Errors
    ///
    /// The failure of the randomness port, of the feed or of storage, unchanged; no session is
    /// given after any of them (SGN-1.2). [`Failure::internal`] when the step is taken by
    /// another writer or does not open, which 256 random bits exclude.
    pub async fn create(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        new: NewSession,
    ) -> Result<CreatedSession, Failure> {
        let cookie = CookieValue::new(self.steps.randomness)?;
        let identifier = SessionIdentifier::from_bytes(*cookie.bits());
        let sequence = identifier.sequence()?;
        let record = record_of(new, whole_milliseconds(self.steps.clock.wall_time()));
        let step = record.step().ok_or_else(Failure::internal)?;
        announce(feed, &sequence, None).await?;
        let written = match self.steps.write(&sequence, None, step).await? {
            Ok(WriteOutcome::Written(written)) => written,
            Ok(WriteOutcome::Taken(_)) | Err(_) => {
                announce(feed, &sequence, Some(Outcome::Abandoned)).await?;
                return Err(Failure::internal());
            }
        };
        // The step exists: without its `done`, every follower settles the announcement by
        // reading it (STO-5.8), so a failure to write `done` does not undo the session.
        let _ = announce(feed, &sequence, Some(Outcome::Done)).await;
        self.index.created(sequence, record.entry.clone())?;
        memory.hold(written.clone(), self.steps.clock.monotonic());
        Ok(CreatedSession {
            cookie: SetCookie::Set(CookieName::Session, cookie),
            session: ValidSession::new(identifier, record, written),
        })
    }
}

/// The record of `new`, started and last used at `now`.
fn record_of(new: NewSession, now: WallTime) -> SessionRecord {
    let access_expires = new
        .tokens
        .expires_in
        .and_then(|seconds| u64::try_from(seconds).ok())
        .and_then(|seconds| now + Duration::from_secs(seconds));
    SessionRecord {
        entry: SessionEntry {
            person: new.person,
            sid: new.sid,
            kind: new.kind,
            started: now,
        },
        role: new.role,
        groups: new.groups,
        device: new.device,
        last_used: now,
        tokens: SessionTokens {
            access_token: new.tokens.access_token,
            refresh_token: new.tokens.refresh_token,
            access_expires: access_expires.map(whole_milliseconds),
            generation: TokenGeneration::FIRST,
            acceptance: new.acceptance,
        },
        openings: Vec::new(),
    }
}

/// Writes in `feed` the announcement of the first step of `sequence` (`outcome` `None`), or its
/// `done` with `outcome` (STO-5.1, STO-5.8).
///
/// # Errors
///
/// The failure of the feed.
async fn announce(
    feed: &mut FeedWriter<'_>,
    sequence: &SequenceName,
    outcome: Option<Outcome>,
) -> Result<(), Failure> {
    let (sequence, number) = (sequence.clone(), StepNumber::FIRST);
    let record = match outcome {
        None => FeedRecord::Announcement { sequence, number },
        Some(outcome) => FeedRecord::Done {
            sequence,
            number,
            outcome,
        },
    };
    feed.write(vec![record]).await.failure.map_or(Ok(()), Err)
}
