//! The session read at renewal, and its end when the renewal fails (SGN-4.3, SGN-5.5).

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_index::session::{SessionState, session_end_body};
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::sequence::{NewStep, Step, StepHolding, WriteOutcome};
use ceyx_storage::session::{
    HeldSessions, SealedRead, SessionIdentifier, SessionWrite, write_session_step,
};

use super::outcome::Renewal;
use crate::session::{SessionRecord, Sessions};

/// What a session is when a renewal reads it.
pub(super) enum Current {
    /// It is live: its last step, and the record that step holds.
    Live(Step, Box<SessionRecord>),
    /// It ended, or its last step does not open or holds no session.
    Ended,
}

/// The session `identifier` as `memory` gives it (SGN-4.10).
///
/// # Errors
///
/// `CYX_SIGN_REQUIRED` for a session no server gave; the failure of storage, unchanged.
pub(super) async fn current(
    sessions: &Sessions<'_>,
    memory: &mut HeldSessions,
    identifier: &SessionIdentifier,
) -> Result<Current, Failure> {
    match memory.session(&sessions.steps, identifier).await? {
        SealedRead::Found(step) => current_of(step),
        SealedRead::Absent => Err(Failure::new(ErrorCode::SIGN_REQUIRED)),
        SealedRead::NotOpened => Ok(Current::Ended),
    }
}

/// What the session whose last step is `step` is.
///
/// # Errors
///
/// `CYX_SIGN_REQUIRED` when the session never was (a void step).
pub(super) fn current_of(step: Step) -> Result<Current, Failure> {
    match SessionState::of(&step) {
        SessionState::Never => Err(Failure::new(ErrorCode::SIGN_REQUIRED)),
        SessionState::Ended => Ok(Current::Ended),
        SessionState::Live(_) => {
            let record = step.document().body.as_ref().and_then(SessionRecord::read);
            Ok(record.map_or(Current::Ended, |record| {
                Current::Live(step, Box::new(record))
            }))
        }
    }
}

/// Ends the session `identifier`, whose last step this server read is `last` (SGN-4.3): the
/// step that ends it, followed by its notice in `feed` (STO-7.1), as
/// [`Sessions::end`](crate::session::Sessions::end) writes it; it is no longer held here nor
/// in the index (STO-5.3). When another server took the step meanwhile and the session is still
/// live, it is ended after that step.
///
/// # Errors
///
/// The failure of storage, unchanged.
pub(super) async fn end_session(
    sessions: &Sessions<'_>,
    feed: &mut FeedWriter<'_>,
    memory: &mut HeldSessions,
    identifier: &SessionIdentifier,
    last: Step,
) -> Result<Renewal, Failure> {
    let mut last = last;
    loop {
        let step = NewStep {
            holding: StepHolding::State(session_end_body()),
            record_id: None,
            claim: None,
        };
        let SessionWrite { outcome, .. } =
            write_session_step(&sessions.steps, feed, identifier, Some(&last), step).await?;
        match outcome {
            Ok(WriteOutcome::Taken(taken))
                if matches!(current_of(taken.clone()), Ok(Current::Live(..))) =>
            {
                last = taken;
            }
            Ok(_) | Err(_) => break,
        }
    }
    memory.forget(identifier)?;
    sessions.index.ended(&identifier.sequence()?)?;
    Ok(Renewal::Ended)
}
