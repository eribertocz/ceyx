//! The session of a request (SGN-4.1, SGN-4.5, SGN-4.8, SGN-4.10): found by its cookie alone,
//! from memory when held, refused with `not_signed_in` otherwise, and its "last used" moved by
//! an act of the person.

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_server::{CookieName, RequestHead, request_cookie};
use ceyx_index::session::{SessionState, whole_milliseconds};
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::sequence::{Step, WriteOutcome};
use ceyx_storage::session::{
    HeldSessions, SealedRead, SessionIdentifier, SessionWrite, write_session_step, writes_last_used,
};
use ceyx_storage::store::is_read_only;

use super::record::SessionRecord;
use super::sessions::{Sessions, ValidSession};
use super::usage::session_use;

impl Sessions<'_> {
    /// The session of the request `head` (SGN-4.5). Its identifier is read from the session
    /// cookie and from nothing else: never from the address, another header or the body
    /// (SGN-4.1). A session `memory` serves it from memory, with no storage request; a session
    /// not held is read at a cost of at most 3 requests, and a held one again after 5 minutes or
    /// a feed step about it (SGN-4.10, STO-7.7).
    ///
    /// When `head` is an act of the person ([`session_use`]) and 5 minutes or more passed since
    /// "last used", a new step records it now, followed by its notice in `feed` (SGN-4.8,
    /// STO-7.1). The checks of 8.2 against other sites come before, in the HTTP server.
    ///
    /// While the server is read-only that step is refused: the use is kept in `memory` and counts
    /// for the idle time there, and the act is answered (ADM-6.6). The first act after the mode
    /// writes its own use, since the recorded one is 5 minutes old or more.
    ///
    /// A session whose issuer is no longer configured is ended here, on every server (REL-5.6).
    ///
    /// # Errors
    ///
    /// `CYX_SIGN_REQUIRED` without a cookie, or for an identifier no server gave;
    /// `CYX_SIGN_SESSION_ENDED` for a session that ended, by time as [`Sessions::limits`] says
    /// or otherwise, whose stored step does not open or holds no session, or whose issuer is not
    /// configured (SGN-4.3, SGN-4.9, REL-5.6); the failure of storage, unchanged.
    pub async fn of_request(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        head: &RequestHead,
    ) -> Result<ValidSession, Failure> {
        let cookie = request_cookie(head, CookieName::Session).ok_or_else(required)?;
        let identifier = SessionIdentifier::from_bytes(*cookie.bits());
        let step = match memory.session(&self.steps, &identifier).await? {
            SealedRead::Found(step) => step,
            SealedRead::Absent => return Err(required()),
            SealedRead::NotOpened => return Err(ended()),
        };
        let mut record = live_record(&step)?;
        let recorded = record.last_used;
        if let Some(kept) = memory.kept_use(&identifier)? {
            record.last_used = recorded.max(kept);
        }
        let wall_time = self.steps.clock.wall_time();
        if self.limits.ended_by_time(&record, wall_time) {
            return Err(ended());
        }
        if !self.issuers.holds(record.entry.person.issuer()) {
            // Refused whether or not the step that ends it can be written now: a failure leaves
            // it to the next use, which is refused the same.
            let session = ValidSession::new(identifier, record, step);
            let _ = self.end(feed, memory, &session).await;
            return Err(ended());
        }
        let now = whole_milliseconds(wall_time);
        if !writes_last_used(recorded, now, session_use(head)) {
            return Ok(ValidSession::new(identifier, record, step));
        }
        record.last_used = now;
        let written = self
            .write_step(feed, memory, identifier.clone(), &step, record.clone())
            .await;
        match written {
            Err(failure) if is_read_only(&failure) => {
                memory.keep_use(&identifier, now)?;
                Ok(ValidSession::new(identifier, record, step))
            }
            written => written,
        }
    }

    /// Writes `record` as the step of `identifier` after `step`, followed by its notice, and
    /// holds the step that results: this one, or the one another server took.
    ///
    /// # Errors
    ///
    /// Those of [`Sessions::of_request`].
    async fn write_step(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        identifier: SessionIdentifier,
        step: &Step,
        record: SessionRecord,
    ) -> Result<ValidSession, Failure> {
        let new_step = record.step().ok_or_else(Failure::internal)?;
        let SessionWrite { outcome, .. } =
            write_session_step(&self.steps, feed, &identifier, Some(step), new_step).await?;
        let written = match outcome {
            Ok(WriteOutcome::Written(written)) => {
                memory.hold(written.clone(), self.steps.clock.monotonic());
                return Ok(ValidSession::new(identifier, record, written));
            }
            Ok(WriteOutcome::Taken(taken)) => taken,
            Err(_) => {
                memory.forget(&identifier)?;
                return Err(ended());
            }
        };
        memory.hold(written.clone(), self.steps.clock.monotonic());
        let record = live_record(&written)?;
        Ok(ValidSession::new(identifier, record, written))
    }
}

/// The record of the live session whose last step is `step`.
///
/// # Errors
///
/// `CYX_SIGN_REQUIRED` when the session never was (a void step); `CYX_SIGN_SESSION_ENDED` when
/// it ended or holds no session.
pub(super) fn live_record(step: &Step) -> Result<SessionRecord, Failure> {
    match SessionState::of(step) {
        SessionState::Never => Err(required()),
        SessionState::Ended => Err(ended()),
        SessionState::Live(_) => step
            .document()
            .body
            .as_ref()
            .and_then(SessionRecord::read)
            .ok_or_else(ended),
    }
}

/// `CYX_SIGN_REQUIRED` (SGN-4.5).
fn required() -> Failure {
    Failure::new(ErrorCode::SIGN_REQUIRED)
}

/// `CYX_SIGN_SESSION_ENDED` (SGN-4.5).
pub(super) fn ended() -> Failure {
    Failure::new(ErrorCode::SIGN_SESSION_ENDED)
}
