//! The sessions of another person: `GET /admin/people/{person}/sessions` and
//! `DELETE /admin/people/{person}/sessions/{session}` (CON-67.1, SGN-4.6, ADM-3.7).

use ceyx_activity_log::record::{Act, ActedOn, Door, Ended, RecordedAct};
use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::{
    ActivityRecordActedOnKind, Instant, PersonDocument, SessionsContract, SessionsDocument,
    SessionsSession, write_sessions,
};
use ceyx_http_server::{Reply, ReplyBody, Status};
use ceyx_index::session::SessionPerson;
use ceyx_storage::person::read_person;
use ceyx_storage::sequence::SequenceName;

use super::asker::{AdminAsker, LiveSession};
use super::path::Digits;
use super::routes::AdminRoutes;

/// The version of `ceyx.sessions` written (CON-44.2).
const SESSIONS_VERSION: &str = "1.0.0";

/// The most sessions listed: those used last (CON-44.4).
const MOST_SESSIONS: usize = 100;

/// The prefix of the sequence of a person (STO-2.3).
pub(super) const PEOPLE_PREFIX: &str = "people/";

/// The prefix of the sequence of a session (STO-2.3), before its handle (CON-44.2).
const SESSIONS_PREFIX: &str = "sessions/";

/// The nanoseconds of a minute.
const NANOSECONDS_PER_MINUTE: i128 = 60_000_000_000;

/// `CYX_HTTP_ROUTE_NOT_FOUND`: a `{person}` or a `{session}` that does not exist (CON-67.8).
pub(super) fn not_found() -> Failure {
    Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND)
}

impl AdminRoutes<'_, '_> {
    /// The record of the person `person` names, who is neither forgotten nor without a record.
    ///
    /// # Errors
    ///
    /// `CYX_HTTP_ROUTE_NOT_FOUND` when `person` names nobody (CON-67.8); the failure of
    /// storage.
    pub(super) async fn person_named(
        &self,
        person: Option<&Digits>,
    ) -> Result<(SequenceName, PersonDocument), Failure> {
        let digits = person.ok_or_else(not_found)?;
        let sequence = SequenceName::new(&format!("{PEOPLE_PREFIX}{}", digits.as_str()))
            .map_err(|_| not_found())?;
        let held = read_person(self.store, &sequence).await?;
        let record = held.record().cloned().ok_or_else(not_found)?;
        Ok((sequence, record))
    }

    /// The answer of `GET /admin/people/{person}/sessions`: their live sessions, `current` only
    /// for the session of the request (CON-67.1, CON-44.2).
    ///
    /// # Errors
    ///
    /// `CYX_HTTP_ROUTE_NOT_FOUND` for a person that does not exist; the failure of storage.
    pub(super) async fn person_sessions(
        &self,
        asker: &AdminAsker,
        person: &Option<Digits>,
    ) -> Result<Reply, Failure> {
        let (_, record) = self.person_named(person.as_ref()).await?;
        let live = self
            .sessions
            .live_sessions(&session_person(&record))
            .await?;
        let document = sessions_document(&asker.session, live)?;
        let bytes = canonical_bytes(&write_sessions(&document));
        Ok(Reply::new(Status::Ok, ReplyBody::Json(bytes)))
    }

    /// The answer of `DELETE /admin/people/{person}/sessions/{session}`: the session ended on
    /// every server, and the act `sessions_ended` recorded on it (CON-67.1, CON-15.4); 404 for a
    /// person that does not exist or a session that is not one of theirs (CON-67.8).
    ///
    /// # Errors
    ///
    /// `CYX_HTTP_ROUTE_NOT_FOUND`; `CYX_ACT_UNAVAILABLE` when the record cannot be written; the
    /// failure of storage.
    pub(super) async fn end_person_session(
        &self,
        asker: &AdminAsker,
        person: &Option<Digits>,
        handle: &str,
        request_id: uuid::Uuid,
    ) -> Result<Reply, Failure> {
        let (_, record) = self.person_named(person.as_ref()).await?;
        let act = sessions_ended(asker, Digits::parse(handle).as_ref(), request_id)?;
        let sequence = Digits::parse(handle)
            .and_then(|digits| {
                SequenceName::new(&format!("{SESSIONS_PREFIX}{}", digits.as_str())).ok()
            })
            .ok_or_else(not_found)?;
        let owner = session_person(&record);
        let live = self.sessions.live_sessions(&owner).await?;
        let theirs = live.iter().any(|session| session.sequence == sequence);
        if !theirs || !self.sessions.end_session(&sequence).await? {
            let refusal = not_found();
            self.recorder.refused(&act, &refusal).await?;
            return Err(refusal);
        }
        self.recorder.ended(&act, Ended::Done).await?;
        Ok(Reply::new(Status::NoContent, ReplyBody::Empty))
    }
}

/// The person of the sessions of `record`.
pub(super) fn session_person(record: &PersonDocument) -> SessionPerson {
    SessionPerson::new(record.id.issuer.clone(), record.id.subject.clone())
}

/// The act `sessions_ended` of `asker` through the browser in the request `request_id`, on the
/// session of `handle` when it has the form of a handle (CON-15.4, CON-15.9).
///
/// # Errors
///
/// [`Failure::internal`] when `request_id` is not a version 7 uuid, which the HTTP server never
/// gives.
pub(super) fn sessions_ended(
    asker: &AdminAsker,
    handle: Option<&Digits>,
    request_id: uuid::Uuid,
) -> Result<Act, Failure> {
    let mut act = Act::of_person(
        RecordedAct::SessionsEnded,
        asker.person.issuer(),
        asker.person.subject(),
        Door::Browser,
        request_id,
    )?;
    act.object = handle.map(|handle| ActedOn::Item {
        kind: ActivityRecordActedOnKind::Session,
        id: handle.as_str().to_owned(),
        version: None,
    });
    Ok(act)
}

/// `ceyx.sessions` of `live`, the session of `current` marked: the 100 used last, latest
/// first, then by handle (CON-44.2, CON-44.4).
///
/// # Errors
///
/// [`Failure::internal`] when a name is not a session's or an instant is outside the years
/// Ceyx writes.
fn sessions_document(
    current: &SequenceName,
    live: Vec<LiveSession>,
) -> Result<SessionsDocument, Failure> {
    let mut sessions = live
        .into_iter()
        .map(|session| {
            let handle = session
                .sequence
                .as_str()
                .strip_prefix(SESSIONS_PREFIX)
                .ok_or_else(Failure::internal)?;
            Ok(SessionsSession {
                current: session.sequence == *current,
                device: session.record.device,
                handle: handle.to_owned(),
                kind: session.record.entry.kind,
                last_used: to_the_minute(session.record.last_used)?,
                started: to_the_minute(session.record.entry.started)?,
            })
        })
        .collect::<Result<Vec<_>, Failure>>()?;
    sessions.sort_by(|left, right| {
        right
            .last_used
            .as_str()
            .cmp(left.last_used.as_str())
            .then_with(|| left.handle.cmp(&right.handle))
    });
    sessions.truncate(MOST_SESSIONS);
    Ok(SessionsDocument {
        contract: SessionsContract::CeyxSessions,
        contract_version: SESSIONS_VERSION.to_owned(),
        sessions,
    })
}

/// `instant` rounded toward the past to the minute (CON-44.2).
///
/// # Errors
///
/// [`Failure::internal`] when it is outside the years Ceyx writes.
fn to_the_minute(instant: WallTime) -> Result<Instant, Failure> {
    let minutes = instant
        .unix_nanoseconds()
        .div_euclid(NANOSECONDS_PER_MINUTE);
    WallTime::from_unix_nanoseconds(minutes * NANOSECONDS_PER_MINUTE)
        .rfc3339()
        .and_then(|text| Instant::parse(&text))
        .ok_or_else(Failure::internal)
}
