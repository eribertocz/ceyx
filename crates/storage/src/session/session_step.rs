//! A step of a session, followed by its notice (STO-7.1, STO-5.11).

use ceyx_contracts::error::Failure;

use super::names::SessionIdentifier;
use super::sealed::{SealedRead, SealedSteps};
use crate::feed::{FeedRecord, FeedReport, FeedWriter, Notice};
use crate::sequence::{NewStep, SequenceName, Step, StepNumber, WriteOutcome};

/// The answer of [`write_session_step`].
#[derive(Debug, PartialEq, Eq)]
pub struct SessionWrite {
    /// The outcome of the step, or [`SealedRead::NotOpened`] when the step another server took
    /// does not open.
    pub outcome: Result<WriteOutcome, SealedRead>,
    /// The report of the notice `session_step` that followed the step, when this server
    /// created a step after the first (STO-7.1); `None` otherwise.
    pub notice: Option<FeedReport>,
}

/// Writes `step` in the sequence of `session` after `after` (STO-7.1, STO-7.6), sealed. When
/// this server created it and it is not the first step, the notice `session_step` naming it is
/// written next in `feed` (STO-5.11, CON-39.2), so that every server reads the session again
/// (STO-7.7). A step another server took is followed by that server's notice, not by one here.
///
/// # Errors
///
/// Those of [`SealedSteps::write`]; [`Failure::internal`] when the name of the session is not a
/// sequence name, which its form excludes.
pub async fn write_session_step(
    steps: &SealedSteps<'_>,
    feed: &mut FeedWriter<'_>,
    session: &SessionIdentifier,
    after: Option<&Step>,
    step: NewStep,
) -> Result<SessionWrite, Failure> {
    write_named_session_step(steps, feed, &session.sequence()?, after, step).await
}

/// Writes `step` in `sequence`, that of a session known by its name alone, as
/// [`write_session_step`] does.
///
/// # Errors
///
/// Those of [`SealedSteps::write`].
pub async fn write_named_session_step(
    steps: &SealedSteps<'_>,
    feed: &mut FeedWriter<'_>,
    sequence: &SequenceName,
    after: Option<&Step>,
    step: NewStep,
) -> Result<SessionWrite, Failure> {
    let outcome = steps.write(sequence, after, step).await?;
    let notice = match &outcome {
        Ok(WriteOutcome::Written(written)) if written.number() > StepNumber::FIRST => {
            let record = FeedRecord::Notice(Notice::SessionStep {
                sequence: sequence.clone(),
                number: written.number(),
            });
            Some(feed.write(vec![record]).await)
        }
        _ => None,
    };
    Ok(SessionWrite { outcome, notice })
}
