//! Ending a session found in the index by the name of its sequence (SGN-7.2, SGN-4.10): a step
//! that ends it, followed by its notice, so that every server refuses it (STO-7.1).

use ceyx_contracts::error::Failure;
use ceyx_index::session::{SessionState, session_end_body};
use ceyx_storage::feed::{FeedRecord, FeedWriter, Notice};
use ceyx_storage::sequence::{NewStep, SequenceName, StepHolding, WriteOutcome};
use ceyx_storage::session::{HeldSessions, SealedRead};

use crate::session::Sessions;

/// Ends the session of `sequence` when it is live (SGN-4.3): writes the step that ends it after
/// its last step, followed by its notice in `feed` (STO-7.1); this server reads it again at its
/// next request (STO-7.7) and the index drops it at once (STO-5.3). When another server took
/// the step meanwhile, the session is read again: still live, it is ended after that step.
/// Whether this call ended it.
///
/// # Errors
///
/// The failure of storage, unchanged.
pub(super) async fn end_named(
    sessions: &Sessions<'_>,
    feed: &mut FeedWriter<'_>,
    memory: &mut HeldSessions,
    sequence: &SequenceName,
) -> Result<bool, Failure> {
    let mut known = None;
    let mut ended = false;
    while let SealedRead::Found(last) = sessions.steps.end(sequence, known.take()).await? {
        if !matches!(SessionState::of(&last), SessionState::Live(_)) {
            break;
        }
        let step = NewStep {
            holding: StepHolding::State(session_end_body()),
            record_id: None,
            claim: None,
        };
        match sessions.steps.write(sequence, Some(&last), step).await? {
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
    sessions.index.ended(sequence)?;
    Ok(ended)
}
