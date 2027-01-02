//! The three parts of a renewal: what is done with the sessions held before the provider is asked,
//! the question, and what is done with them after. A server that signs people in at several issuers
//! makes them apart, so that no request waits for a provider that does not answer (REL-5.1).

use ceyx_contracts::error::Failure;
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::sequence::Step;
use ceyx_storage::session::{
    ClaimOutcome, HeldSessions, SessionIdentifier, TokenGeneration, claim_renewal, takes_over,
};

use super::claim::claim_step;
use super::due::{access_token_sendable, renewal_due};
use super::end::{Current, current, end_session};
use super::outcome::{HeldClaim, KeptRenewal, Renewal, WatchedClaim};
use super::pauses::retry_pause;
use super::renewals::Renewals;
use super::tokens::renewed_tokens;
use crate::accipiter_token::TokenAcceptance;
use crate::attempt::{RefreshAnswer, refresh};
use crate::session::{SessionRecord, SessionTokens};

/// What the first part of a renewal, made with the sessions held, leaves to do.
#[derive(Debug)]
pub enum RenewalStart {
    /// Nothing: the answer of the renewal.
    Answered(Box<Renewal>),
    /// To ask the provider under the claim this server created ([`Renewals::ask`]).
    Ask(Box<ClaimedRenewal>),
}

/// A renewal this server claimed, before the provider is asked. Its `Debug` shows nothing of it.
pub struct ClaimedRenewal {
    /// The claim.
    held: HeldClaim,
    /// The last step of the session.
    last: Step,
    /// The record that step holds.
    record: SessionRecord,
}

impl std::fmt::Debug for ClaimedRenewal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("ClaimedRenewal(..)")
    }
}

/// What the provider answered to a claimed renewal, before it is kept ([`Renewals::keep`]).
pub struct AskedRenewal {
    /// The last step of the session when it was claimed.
    last: Step,
    /// The record that step holds.
    record: SessionRecord,
    /// What the answer makes of the session.
    answer: ProviderAnswered,
}

/// What the answer of the provider makes of a session.
enum ProviderAnswered {
    /// The session has the tokens of the next generation.
    Renewed(KeptRenewal),
    /// The provider could not be reached, and the access token is still valid (SGN-5.5).
    Unreachable(HeldClaim),
    /// The session ends (SGN-1.2, SGN-5.5).
    Refused,
}

impl RenewalStart {
    /// The answer `renewal`, with nothing left to do.
    fn answered(renewal: Renewal) -> Self {
        Self::Answered(Box::new(renewal))
    }
}

impl Renewals<'_> {
    /// The first part of [`Renewals::renew`].
    ///
    /// # Errors
    ///
    /// Those of [`Renewals::renew`].
    pub async fn start_renew(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
    ) -> Result<RenewalStart, Failure> {
        let Current::Live(step, record) = self.of_the_entry(feed, memory, identifier).await? else {
            return Ok(RenewalStart::answered(Renewal::Ended));
        };
        let now = self.sessions.steps.clock.wall_time();
        // While no new token may be sent, a renewal waits, as long as its token is still good.
        let waits =
            access_token_sendable(&record.tokens, now) && self.accipiter.takes_new().is_err();
        if !renewal_due(&record.tokens, now) || waits {
            return Ok(RenewalStart::answered(Renewal::NotDue));
        }
        let claim = (record.tokens.generation, None);
        self.claim(feed, memory, identifier, claim, (step, record), 0)
            .await
    }

    /// The first part of [`Renewals::watch`].
    ///
    /// # Errors
    ///
    /// Those of [`Renewals::renew`].
    pub async fn start_watch(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
        watched: WatchedClaim,
    ) -> Result<RenewalStart, Failure> {
        memory.read_again(identifier)?;
        let Current::Live(step, record) = self.of_the_entry(feed, memory, identifier).await? else {
            return Ok(RenewalStart::answered(Renewal::Ended));
        };
        if record.tokens.generation > watched.generation {
            return Ok(RenewalStart::answered(Renewal::Renewed(*record)));
        }
        if !takes_over(watched.since, self.sessions.steps.clock.monotonic()) {
            return Ok(RenewalStart::answered(Renewal::Watching(watched)));
        }
        let claim = (watched.generation, Some(watched.claim));
        self.claim(feed, memory, identifier, claim, (step, record), 0)
            .await
    }

    /// The first part of [`Renewals::retry`].
    ///
    /// # Errors
    ///
    /// Those of [`Renewals::renew`].
    pub async fn start_retry(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
        held: HeldClaim,
    ) -> Result<RenewalStart, Failure> {
        let Current::Live(step, record) = self.of_the_entry(feed, memory, identifier).await? else {
            return Ok(RenewalStart::answered(Renewal::Ended));
        };
        if record.tokens.generation > held.generation {
            return Ok(RenewalStart::answered(Renewal::Renewed(*record)));
        }
        let claim = (held.generation, Some(held.claim));
        let session = (step, record);
        self.claim(feed, memory, identifier, claim, session, held.failures)
            .await
    }

    /// The session `identifier` as `memory` gives it. One of another issuer than the entry of these
    /// renewals is ended: its tokens never go to this provider (REL-5.6, SGN-1.2).
    async fn of_the_entry(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
    ) -> Result<Current, Failure> {
        let found = current(&self.sessions, memory, identifier).await?;
        match found {
            Current::Live(step, record)
                if record.entry.person.issuer() != self.provider.issuer() =>
            {
                end_session(&self.sessions, feed, memory, identifier, step).await?;
                Ok(Current::Ended)
            }
            found => Ok(found),
        }
    }

    /// Claims the renewal of generation `claim.0` after the claim step `claim.1` (STO-7.2), the
    /// session's last step and the record it holds being `session`, after `failures` tries that
    /// could not reach the provider; to ask the provider when this server created the claim.
    async fn claim(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
        claim: (TokenGeneration, Option<Step>),
        session: (Step, Box<SessionRecord>),
        failures: u32,
    ) -> Result<RenewalStart, Failure> {
        let (generation, after) = claim;
        let (last, record) = session;
        let steps = &self.sessions.steps;
        let new_step = claim_step(steps.clock.wall_time()).ok_or_else(Failure::internal)?;
        match claim_renewal(steps, identifier, generation, after.as_ref(), new_step).await? {
            ClaimOutcome::Renew(claimed) => Ok(RenewalStart::Ask(Box::new(ClaimedRenewal {
                held: HeldClaim {
                    generation,
                    claim: claimed,
                    failures,
                    pause: std::time::Duration::ZERO,
                },
                last,
                record: *record,
            }))),
            ClaimOutcome::Watch(taken) => {
                Ok(RenewalStart::answered(Renewal::Watching(WatchedClaim {
                    generation,
                    claim: taken,
                    since: steps.clock.monotonic(),
                })))
            }
            ClaimOutcome::NotOpened => end_session(&self.sessions, feed, memory, identifier, last)
                .await
                .map(RenewalStart::answered),
        }
    }

    /// Asks the provider to refresh the tokens of `claimed`, with nothing of the server held
    /// (SGN-5.5): the provider refuses, and the session is to end; it cannot be reached, and the
    /// session goes on while its access token is valid, to be tried again after the next pause; it
    /// answers, and the session is renewed when it is the same person and their groups give a role
    /// (SGN-6.5, SGN-6.6, ROL-8.2).
    ///
    /// # Errors
    ///
    /// The failure of the randomness port or of the provider's caller, unchanged;
    /// [`Failure::internal`] after the last generation.
    pub async fn ask(&self, claimed: ClaimedRenewal) -> Result<AskedRenewal, Failure> {
        let ClaimedRenewal { held, last, record } = claimed;
        let answer = self.answered(held, &record).await?;
        Ok(AskedRenewal {
            last,
            record,
            answer,
        })
    }

    /// What the provider makes of the session of `record`, asked under the claim `held`.
    async fn answered(
        &self,
        held: HeldClaim,
        record: &SessionRecord,
    ) -> Result<ProviderAnswered, Failure> {
        let Some(refresh_token) = &record.tokens.refresh_token else {
            return Ok(ProviderAnswered::Refused);
        };
        let steps = &self.sessions.steps;
        let ports = (steps.clock, steps.randomness);
        let answer = refresh(self.calls, self.provider, self.client, refresh_token, ports).await?;
        match answer {
            RefreshAnswer::Tokens(answer) => {
                let Some((role, groups)) = self.person_after(record, &answer).await else {
                    return Ok(ProviderAnswered::Refused);
                };
                let now = steps.clock.wall_time();
                let mut tokens = renewed_tokens(&record.tokens, answer, now)?;
                tokens.acceptance = self.acceptance_of(&tokens).await;
                Ok(ProviderAnswered::Renewed(KeptRenewal {
                    role,
                    groups,
                    tokens,
                }))
            }
            RefreshAnswer::Unreachable
                if access_token_sendable(&record.tokens, steps.clock.wall_time()) =>
            {
                let failures = held.failures.saturating_add(1);
                Ok(ProviderAnswered::Unreachable(HeldClaim {
                    failures,
                    pause: retry_pause(failures, steps.randomness)?,
                    ..held
                }))
            }
            RefreshAnswer::Refused | RefreshAnswer::Unreachable => Ok(ProviderAnswered::Refused),
        }
    }

    /// Whether Accipiter takes the renewed access token of `tokens`; the line of the log says why
    /// not (SGN-5.2). One the brake keeps from leaving is found out at its first use (SGN-5.7).
    async fn acceptance_of(&self, tokens: &SessionTokens) -> TokenAcceptance {
        let checked = self.accipiter.check(&tokens.access_token).await;
        let checked = checked.unwrap_or_default();
        if let Some(refusal) = checked.refusal {
            refusal.log(None);
        }
        checked.acceptance
    }

    /// The last part of a renewal: the session `identifier` as `asked`, the answer of the provider,
    /// makes it: renewed after its last step, ended, or left to be tried again.
    ///
    /// # Errors
    ///
    /// The failure of storage, unchanged.
    pub async fn keep(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
        asked: AskedRenewal,
    ) -> Result<Renewal, Failure> {
        let AskedRenewal {
            last,
            record,
            answer,
        } = asked;
        match answer {
            ProviderAnswered::Renewed(kept) => {
                self.write_after(feed, memory, identifier, (last, record), kept)
                    .await
            }
            ProviderAnswered::Unreachable(held) => Ok(Renewal::Unreachable(held)),
            ProviderAnswered::Refused => {
                end_session(&self.sessions, feed, memory, identifier, last).await
            }
        }
    }
}
