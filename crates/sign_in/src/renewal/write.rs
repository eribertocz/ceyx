//! The session's step at renewal: the tokens of the next generation, with the role and groups
//! read again (SGN-6.2, ROL-1.7).

use ceyx_contracts::error::Failure;
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::sequence::{Step, WriteOutcome};
use ceyx_storage::session::{HeldSessions, SessionIdentifier, SessionWrite, write_session_step};

use super::end::{Current, current_of, end_session};
use super::outcome::Renewal;
use super::renewals::Renewals;
use super::tokens::renewed_tokens;
use crate::attempt::TokenAnswer;
use crate::session::SessionRecord;

impl Renewals<'_> {
    /// Keeps the answer `answer` of the provider for the session `identifier`, whose last step
    /// `session.0` holds `session.1`: when it is the same person and their groups give a role,
    /// the step after it holds the tokens of the next generation and that role and those groups,
    /// followed by its notice in `feed` (STO-7.1); otherwise the session ends (SGN-1.2, SGN-4.3,
    /// SGN-6.5, SGN-6.6, ROL-8.2). When another server took the step meanwhile, the session is
    /// read again and the renewal written after that step.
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
        let (mut last, mut base) = session;
        let Some((role, groups)) = self.person_after(&base, &answer).await else {
            return end_session(&self.sessions, feed, memory, identifier, last).await;
        };
        let steps = &self.sessions.steps;
        let tokens = renewed_tokens(&base.tokens, answer, steps.clock.wall_time())?;
        loop {
            let renewed = SessionRecord {
                role,
                groups: groups.clone(),
                tokens: tokens.clone(),
                ..base
            };
            let new_step = renewed.step().ok_or_else(Failure::internal)?;
            let SessionWrite { outcome, .. } =
                write_session_step(steps, feed, identifier, Some(&last), new_step).await?;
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
            if record.tokens.generation >= tokens.generation {
                return Ok(Renewal::Renewed(*record));
            }
            (last, base) = (step, *record);
        }
    }
}
