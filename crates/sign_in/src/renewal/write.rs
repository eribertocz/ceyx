//! The session's step at renewal: the tokens of the next generation, with the role and groups
//! read again (SGN-6.2, ROL-1.7).

use ceyx_contracts::error::Failure;
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::sequence::{Step, WriteOutcome};
use ceyx_storage::session::{HeldSessions, SessionIdentifier, SessionWrite, write_session_step};
use ceyx_storage::store::is_read_only;

use super::end::{Current, current, current_of, end_session};
use super::outcome::{KeptRenewal, Renewal};
use super::renewals::Renewals;
use super::tokens::renewed_tokens;
use crate::attempt::TokenAnswer;
use crate::session::SessionRecord;

impl Renewals<'_> {
    /// Keeps the answer `answer` of the provider for the session `identifier`, whose last step
    /// `session.0` holds `session.1`: when it is the same person and their groups give a role,
    /// the step after it holds the tokens of the next generation and that role and those groups,
    /// followed by its notice in `feed` (STO-7.1); otherwise the session ends (SGN-1.2, SGN-4.3,
    /// SGN-6.5, SGN-6.6, ROL-8.2).
    ///
    /// # Errors
    ///
    /// The failure of storage, unchanged; [`Failure::internal`] after the last generation.
    pub(super) async fn renewed(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
        session: (Step, SessionRecord),
        answer: TokenAnswer,
    ) -> Result<Renewal, Failure> {
        let (last, base) = session;
        let Some((role, groups)) = self.person_after(&base, &answer).await else {
            return end_session(&self.sessions, feed, memory, identifier, last).await;
        };
        let now = self.sessions.steps.clock.wall_time();
        let kept = KeptRenewal {
            role,
            groups,
            tokens: renewed_tokens(&base.tokens, answer, now)?,
        };
        self.write_after(feed, memory, identifier, (last, base), kept)
            .await
    }

    /// Writes the renewal `kept` of the session `identifier`, which the read-only mode refused
    /// before (ADM-6.6), after the session's last step. A session renewed meanwhile by another
    /// server is answered as it is.
    ///
    /// # Errors
    ///
    /// Those of [`Renewals::renew`].
    pub async fn write_kept(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
        kept: KeptRenewal,
    ) -> Result<Renewal, Failure> {
        let Current::Live(step, record) = current(&self.sessions, memory, identifier).await? else {
            return Ok(Renewal::Ended);
        };
        if record.tokens.generation >= kept.tokens.generation {
            return Ok(Renewal::Renewed(*record));
        }
        self.write_after(feed, memory, identifier, (step, *record), kept)
            .await
    }

    /// Writes `kept` in the session `identifier` after its last step `session.0`, which holds
    /// `session.1`. When another server took the step meanwhile, the session is read again and
    /// the renewal written after that step. Refused by the read-only mode, it is kept.
    ///
    /// # Errors
    ///
    /// The failure of storage, unchanged.
    async fn write_after(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: &SessionIdentifier,
        session: (Step, SessionRecord),
        kept: KeptRenewal,
    ) -> Result<Renewal, Failure> {
        let steps = &self.sessions.steps;
        let (mut last, mut base) = session;
        loop {
            let renewed = SessionRecord {
                role: kept.role,
                groups: kept.groups.clone(),
                tokens: kept.tokens.clone(),
                ..base
            };
            let new_step = renewed.step().ok_or_else(Failure::internal)?;
            let written = write_session_step(steps, feed, identifier, Some(&last), new_step).await;
            let outcome = match written {
                Ok(SessionWrite { outcome, .. }) => outcome,
                Err(failure) if is_read_only(&failure) => return Ok(Renewal::Unwritten(kept)),
                Err(failure) => return Err(failure),
            };
            let taken = match outcome {
                Ok(WriteOutcome::Written(written)) => {
                    memory.hold(written, steps.clock.monotonic());
                    return Ok(Renewal::Renewed(renewed));
                }
                Ok(WriteOutcome::Taken(taken)) => taken,
                Err(_) => {
                    memory.forget(identifier)?;
                    return Ok(Renewal::Ended);
                }
            };
            memory.hold(taken.clone(), steps.clock.monotonic());
            let Current::Live(step, record) = current_of(taken)? else {
                return Ok(Renewal::Ended);
            };
            if record.tokens.generation >= kept.tokens.generation {
                return Ok(Renewal::Renewed(*record));
            }
            (last, base) = (step, *record);
        }
    }
}
