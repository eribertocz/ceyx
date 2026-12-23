//! The back-channel sign-out (SGN-7.2, CON-45.7, CON-45.8): the sessions a logout token names,
//! ended on every server.

use ceyx_contracts::error::Failure;
use ceyx_http_server::{Reply, ReplyBody, Status};
use ceyx_index::session::SessionPerson;
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::session::HeldSessions;

use super::ending::end_named;
use super::logout_token::{LogoutTarget, read_logout_token};
use super::seen::SeenLogoutTokens;
use crate::attempt::SecretText;
use crate::id_token::LogoutTokenExpectations;
use crate::session::Sessions;

/// What a back-channel sign-out did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BackChannelOutcome {
    /// The token was accepted: the sessions it named that this call ended, none when no session
    /// matched.
    Ended {
        /// How many sessions this call ended.
        sessions: usize,
        /// The person of the sessions ended, for the activity log (ROL-7.1); none when none
        /// was ended.
        person: Option<SessionPerson>,
    },
    /// The pair (`iss`, `jti`) of the token was already seen within 10 minutes: nothing was
    /// done (CON-45.8).
    AlreadySeen,
}

/// The back-channel sign-out of one server: its sessions, the logout tokens it has seen, and
/// what a logout token is checked against.
pub struct BackChannel<'a> {
    /// The sessions of the server, with its clock (SGN-1.6).
    pub sessions: Sessions<'a>,
    /// The logout tokens the server has seen (CON-45.8).
    pub seen: &'a SeenLogoutTokens,
    /// The issuer entry the token's `iss` names, the keys of its issuer and now (SGN-7.2,
    /// REL-5.6).
    pub expectations: LogoutTokenExpectations<'a>,
}

impl BackChannel<'_> {
    /// Signs out what `token` names (SGN-7.2): once [`read_logout_token`] accepts it and its
    /// pair (`iss`, `jti`) was not seen within 10 minutes, every live session of its issuer with
    /// its `sid`, or of its person when it has no `sid`, found in the index (SGN-4.10), is ended by
    /// the name of its sequence, followed by its notice in `feed` (REL-5.6). When a session cannot be ended, the
    /// pair is forgotten, so the same token is read again.
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_TOKEN_INVALID` for a refused token; the failure of storage, unchanged.
    pub async fn sign_out(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        token: &SecretText,
    ) -> Result<BackChannelOutcome, Failure> {
        let token = read_logout_token(token, &self.expectations)?;
        let now = self.sessions.steps.clock.monotonic();
        if !self.seen.first_sight(&token.issuer, &token.jti, now)? {
            return Ok(BackChannelOutcome::AlreadySeen);
        }
        let named = match &token.target {
            LogoutTarget::Sid(sid) => self.sessions.index.of_sid(sid),
            LogoutTarget::Person(person) => self.sessions.index.of_person(person),
        };
        let mut sessions = 0;
        let mut person = None;
        for sequence in named? {
            let entry = self.sessions.index.entry(&sequence)?;
            // Two issuers may give one `sid`: only the sessions of the token's own end (REL-5.6).
            if entry
                .as_ref()
                .is_none_or(|entry| entry.person.issuer() != token.issuer)
            {
                continue;
            }
            match end_named(&self.sessions, feed, memory, &sequence).await {
                Ok(ended) => {
                    sessions += usize::from(ended);
                    if ended && person.is_none() {
                        person = entry.map(|entry| entry.person);
                    }
                }
                Err(failure) => {
                    self.seen.forget(&token.issuer, &token.jti)?;
                    return Err(failure);
                }
            }
        }
        Ok(BackChannelOutcome::Ended { sessions, person })
    }
}

/// The answer of `POST /backchannel-logout` (CON-45.7): 200 with no body when the token was
/// accepted, when its `jti` was already seen and when no session matched;
/// `CYX_SIGN_TOKEN_INVALID` with 400 and `Cache-Control: no-store` for a refused token; any
/// other failure with the status of its class.
#[must_use]
pub fn back_channel_reply(outcome: &Result<BackChannelOutcome, Failure>) -> Reply {
    match outcome {
        Ok(_) => Reply::new(Status::Ok, ReplyBody::Empty),
        Err(failure) => Reply::back_channel_failure(*failure),
    }
}
