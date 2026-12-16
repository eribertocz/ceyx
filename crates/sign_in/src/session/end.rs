//! Ending a session, known by its cookie or by the name of its sequence: a step that ends it,
//! followed by its notice, so that every server refuses it (SGN-4.10, STO-7.1).

use ceyx_contracts::error::Failure;
use ceyx_index::session::{SessionState, session_end_body};
use ceyx_storage::feed::{FeedRecord, FeedWriter, Notice};
use ceyx_storage::sequence::{NewStep, SequenceName, StepHolding, WriteOutcome};
use ceyx_storage::session::{HeldSessions, SealedRead, SessionWrite, write_session_step};

use super::request::live_record;
use super::sessions::{Sessions, ValidSession};

impl Sessions<'_> {
    /// Ends `session`: writes the step that ends it after its last step, followed by its notice
    /// in `feed` (STO-7.1), and stops holding it here and in the index at once (STO-5.3). Every
    /// other server reads it at the notice, and its requests receive `CYX_SIGN_SESSION_ENDED`
    /// (SGN-4.5). When another server took the step meanwhile, the session is read again: still
    /// live, it is ended after that step.
    ///
    /// # Errors
    ///
    /// The failure of storage, unchanged.
    pub async fn end(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        session: &ValidSession,
    ) -> Result<(), Failure> {
        let mut last = session.step().clone();
        loop {
            let step = NewStep {
                holding: StepHolding::State(session_end_body()),
                record_id: None,
                claim: None,
            };
            let SessionWrite { outcome, .. } =
                write_session_step(&self.steps, feed, session.identifier(), Some(&last), step)
                    .await?;
            match outcome {
                Ok(WriteOutcome::Taken(taken)) if live_record(&taken).is_ok() => last = taken,
                Ok(_) | Err(_) => break,
            }
        }
        memory.forget(session.identifier())?;
        self.index.ended(&session.sequence()?)
    }

    /// Ends the live session whose sequence is `sequence`, known by that name alone, as
    /// [`Sessions::end`] ends one (CON-44.3, SGN-4.3): the step that ends it after its last
    /// step, followed by its notice in `feed` (STO-7.1). `memory` reads it again at once and the
    /// index drops it (STO-5.3, STO-7.7); every other server refuses it at the notice. When
    /// another server took the step meanwhile, the session is read again: still live, it is
    /// ended after that step. A session that is not live, or whose step does not open, is left
    /// as it is. Whether this call ended it.
    ///
    /// # Errors
    ///
    /// The failure of storage, unchanged.
    pub async fn end_named(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        sequence: &SequenceName,
    ) -> Result<bool, Failure> {
        let mut known = None;
        let mut ended = false;
        while let SealedRead::Found(last) = self.steps.end(sequence, known.take()).await? {
            if !matches!(SessionState::of(&last), SessionState::Live(_)) {
                break;
            }
            let step = NewStep {
                holding: StepHolding::State(session_end_body()),
                record_id: None,
                claim: None,
            };
            match self.steps.write(sequence, Some(&last), step).await? {
                Ok(WriteOutcome::Written(written)) => {
                    let notice = FeedRecord::Notice(Notice::SessionStep {
                        sequence: sequence.clone(),
                        number: written.number(),
                    });
                    feed.write(vec![notice.clone()]).await;
                    memory.note(&notice);
                    ended = true;
                    break;
                }
                Ok(WriteOutcome::Taken(taken)) => known = Some(taken),
                Err(_) => break,
            }
        }
        self.index.ended(sequence)?;
        Ok(ended)
    }
}
