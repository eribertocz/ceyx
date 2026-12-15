//! Ending a session: a step that ends it, followed by its notice, so that every server refuses
//! it (SGN-4.10, STO-7.1).

use ceyx_contracts::error::Failure;
use ceyx_index::session::session_end_body;
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::sequence::{NewStep, StepHolding, WriteOutcome};
use ceyx_storage::session::{HeldSessions, SessionWrite, write_session_step};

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
}
