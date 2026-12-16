//! The renewals of one server: one at a time per session (SGN-5.4), refused or failed
//! (SGN-5.5), and the same person with their groups read again (SGN-6.5, SGN-6.6).

use ceyx_contracts::error::Failure;
use ceyx_crypto::{JsonWebKeySet, SignatureAlgorithm};
use ceyx_roles::RoleGrants;
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::sequence::Step;
use ceyx_storage::session::{
    ClaimOutcome, HeldSessions, SessionIdentifier, TokenGeneration, claim_renewal, takes_over,
};

use super::claim::claim_step;
use super::due::{access_token_sendable, renewal_due};
use super::end::{Current, current, end_session};
use super::outcome::{HeldClaim, Renewal, WatchedClaim};
use super::pauses::retry_pause;
use crate::attempt::{
    ClientIdentity, GroupsSource, ProviderCalls, ProviderMetadata, RefreshAnswer, refresh,
};
use crate::session::{SessionRecord, Sessions};

/// What a renewal needs of the configuration of the installation.
#[derive(Clone, Copy, Debug)]
pub struct RenewalSettings<'a> {
    /// The signature algorithms the configuration accepts, `identity.algorithms` (SGN-3.10).
    pub algorithms: &'a [SignatureAlgorithm],
    /// The claim of the groups, `identity.groups_claim` (SGN-2.4).
    pub groups_claim: &'a str,
    /// Where the groups are read, `identity.groups_from` (SGN-2.4).
    pub groups_from: GroupsSource,
    /// The roles the groups give (SGN-6.2).
    pub grants: &'a RoleGrants,
}

/// The renewals of one server: its sessions, its provider, its keys and Ceyx as its client.
pub struct Renewals<'a> {
    /// The sessions of the server, with its clock and randomness ports (SGN-1.6).
    pub sessions: Sessions<'a>,
    /// The calls to the provider.
    pub calls: &'a dyn ProviderCalls,
    /// The provider, as discovered (SGN-2.2).
    pub provider: &'a ProviderMetadata,
    /// The signing keys of the provider (SGN-3.11).
    pub keys: &'a JsonWebKeySet,
    /// Ceyx as its client (SGN-1.1).
    pub client: &'a ClientIdentity,
    /// The settings.
    pub settings: &'a RenewalSettings<'a>,
}

impl Renewals<'_> {
    /// Renews the access token of the session `identifier` when it is due (SGN-5.3), one
    /// renewal at a time (SGN-5.4): this server claims the renewal of the session's token
    /// generation, and renews only when it created the claim; otherwise it watches
    /// ([`Renewal::Watching`]). A claim that does not open ends the session (STO-7.6).
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_REQUIRED` for a session no server gave; the failure of storage, of the
    /// randomness port or of the provider's caller, unchanged.
    pub async fn renew(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
    ) -> Result<Renewal, Failure> {
        let Current::Live(step, record) = current(&self.sessions, memory, identifier).await? else {
            return Ok(Renewal::Ended);
        };
        if !renewal_due(&record.tokens, self.sessions.steps.clock.wall_time()) {
            return Ok(Renewal::NotDue);
        }
        let generation = record.tokens.generation;
        self.claim(
            feed,
            memory,
            identifier,
            (generation, None),
            (step, record),
            0,
        )
        .await
    }

    /// Waits for the result of the claim `watched` of another server (SGN-5.4): the session
    /// renewed or ended by it; or, when the claim has no result after 30 seconds, this server
    /// claims it again after the step it read and renews (STO-7.2).
    ///
    /// # Errors
    ///
    /// Those of [`Renewals::renew`].
    pub async fn watch(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
        watched: WatchedClaim,
    ) -> Result<Renewal, Failure> {
        memory.read_again(identifier)?;
        let Current::Live(step, record) = current(&self.sessions, memory, identifier).await? else {
            return Ok(Renewal::Ended);
        };
        if record.tokens.generation > watched.generation {
            return Ok(Renewal::Renewed(*record));
        }
        if !takes_over(watched.since, self.sessions.steps.clock.monotonic()) {
            return Ok(Renewal::Watching(watched));
        }
        let claim = (watched.generation, Some(watched.claim));
        self.claim(feed, memory, identifier, claim, (step, record), 0)
            .await
    }

    /// Tries again the renewal of the claim `held`, after its pause, while the provider could
    /// not be reached (SGN-5.5): this server claims it again after its own step, so that the
    /// others go on waiting, and refreshes. A session renewed meanwhile by another server is
    /// answered as it is.
    ///
    /// # Errors
    ///
    /// Those of [`Renewals::renew`].
    pub async fn retry(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
        held: HeldClaim,
    ) -> Result<Renewal, Failure> {
        let Current::Live(step, record) = current(&self.sessions, memory, identifier).await? else {
            return Ok(Renewal::Ended);
        };
        if record.tokens.generation > held.generation {
            return Ok(Renewal::Renewed(*record));
        }
        let claim = (held.generation, Some(held.claim));
        let session = (step, record);
        self.claim(feed, memory, identifier, claim, session, held.failures)
            .await
    }

    /// Claims the renewal of generation `claim.0` after the claim step `claim.1` (STO-7.2), the
    /// session's last step and the record it holds being `session`, after `failures` tries that
    /// could not reach the provider; renews when this server created the claim.
    async fn claim(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
        claim: (TokenGeneration, Option<Step>),
        session: (Step, Box<SessionRecord>),
        failures: u32,
    ) -> Result<Renewal, Failure> {
        let (generation, after) = claim;
        let steps = &self.sessions.steps;
        let new_step = claim_step(steps.clock.wall_time()).ok_or_else(Failure::internal)?;
        match claim_renewal(steps, identifier, generation, after.as_ref(), new_step).await? {
            ClaimOutcome::Renew(claimed) => {
                let held = HeldClaim {
                    generation,
                    claim: claimed,
                    failures,
                    pause: std::time::Duration::ZERO,
                };
                self.refresh_held(feed, memory, identifier, held, session)
                    .await
            }
            ClaimOutcome::Watch(taken) => Ok(Renewal::Watching(WatchedClaim {
                generation,
                claim: taken,
                since: steps.clock.monotonic(),
            })),
            ClaimOutcome::NotOpened => {
                end_session(&self.sessions, feed, memory, identifier, session.0).await
            }
        }
    }

    /// Refreshes the tokens of the session whose last step and record are `session`, under the
    /// claim `held` this server created (SGN-5.5): the provider refuses, and the session ends; it
    /// cannot be reached, and the session goes on while its access token is valid, to be tried
    /// again after the next pause; it answers, and the session is renewed.
    async fn refresh_held(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
        held: HeldClaim,
        session: (Step, Box<SessionRecord>),
    ) -> Result<Renewal, Failure> {
        let (step, record) = session;
        let Some(refresh_token) = &record.tokens.refresh_token else {
            return end_session(&self.sessions, feed, memory, identifier, step).await;
        };
        let steps = &self.sessions.steps;
        let ports = (steps.clock, steps.randomness);
        let answer = refresh(self.calls, self.provider, self.client, refresh_token, ports).await?;
        match answer {
            RefreshAnswer::Tokens(answer) => {
                self.renewed(feed, memory, identifier, (step, *record), answer)
                    .await
            }
            RefreshAnswer::Unreachable
                if access_token_sendable(&record.tokens, steps.clock.wall_time()) =>
            {
                let failures = held.failures.saturating_add(1);
                Ok(Renewal::Unreachable(HeldClaim {
                    failures,
                    pause: retry_pause(failures, steps.randomness)?,
                    ..held
                }))
            }
            RefreshAnswer::Refused | RefreshAnswer::Unreachable => {
                end_session(&self.sessions, feed, memory, identifier, step).await
            }
        }
    }
}
