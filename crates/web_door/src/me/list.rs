//! `GET /me/sessions`: the person's own live sessions, from every server, as `ceyx.sessions`
//! (CON-44.1, CON-44.2, CON-44.4, SGN-4.6).

use ceyx_clock_and_randomness::WallTime;
use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{
    Instant, SessionsContract, SessionsDocument, SessionsSession, write_sessions,
};
use ceyx_http_server::{Reply, ReplyBody, RequestHead, Status};
use ceyx_index::session::SessionState;
use ceyx_sign_in::session::SessionRecord;
use ceyx_storage::sequence::SequenceName;
use ceyx_storage::session::{SealedRead, SealedSteps};

use super::routes::MeRoutes;

/// The version of `ceyx.sessions` written (CON-44.2).
const SESSIONS_VERSION: &str = "1.0.0";

/// The most sessions listed: those used last (CON-44.4).
const MOST_SESSIONS: usize = 100;

/// The prefix of the sequence of a session (STO-2.3), before its handle (CON-44.2).
pub(super) const SESSIONS_PREFIX: &str = "sessions/";

/// The nanoseconds of a minute.
const NANOSECONDS_PER_MINUTE: i128 = 60_000_000_000;

impl MeRoutes<'_, '_> {
    /// The reply to `GET /me/sessions` of the request `head`, never kept by a cache
    /// (CON-44.1).
    pub(super) async fn list_sessions(&self, head: &RequestHead) -> Reply {
        self.sessions_reply(head)
            .await
            .unwrap_or_else(Reply::failure)
    }

    /// The live sessions of the person of the session of `head`, which the index names
    /// (SGN-4.10), each read from its step: the session that asks as it holds it.
    ///
    /// # Errors
    ///
    /// `not_signed_in` without a valid session (SGN-4.5); the failure of storage.
    async fn sessions_reply(&self, head: &RequestHead) -> Result<Reply, Failure> {
        let current = self.session_of(head).await?;
        let current_sequence = current.sequence()?;
        let sessions = self.sessions();
        let mut listed = vec![(current_sequence.clone(), current.record().clone())];
        for sequence in self.index.of_person(&current.record().entry.person)? {
            if sequence == current_sequence {
                continue;
            }
            if let Some(record) = live_record(&sessions.steps, &sequence).await? {
                listed.push((sequence, record));
            }
        }
        let document = sessions_document(&current_sequence, listed)?;
        let bytes = canonical_bytes(&write_sessions(&document));
        Ok(Reply::new(Status::Ok, ReplyBody::Json(bytes)))
    }
}

/// What is kept of the live session of `sequence`, or `None` when it is not live or its step
/// does not open.
///
/// # Errors
///
/// The failure of storage.
async fn live_record(
    steps: &SealedSteps<'_>,
    sequence: &SequenceName,
) -> Result<Option<SessionRecord>, Failure> {
    let SealedRead::Found(step) = steps.end(sequence, None).await? else {
        return Ok(None);
    };
    if !matches!(SessionState::of(&step), SessionState::Live(_)) {
        return Ok(None);
    }
    Ok(step.document().body.as_ref().and_then(SessionRecord::read))
}

/// `ceyx.sessions` of `listed`, the session of `current` marked: the 100 used last, latest
/// first, then by handle (CON-44.2, CON-44.4).
///
/// # Errors
///
/// [`Failure::internal`] when a name is not a session's or an instant is outside the years
/// Ceyx writes.
fn sessions_document(
    current: &SequenceName,
    listed: Vec<(SequenceName, SessionRecord)>,
) -> Result<SessionsDocument, Failure> {
    let mut sessions = listed
        .into_iter()
        .map(|(sequence, record)| {
            let handle = sequence
                .as_str()
                .strip_prefix(SESSIONS_PREFIX)
                .ok_or_else(Failure::internal)?;
            Ok(SessionsSession {
                current: sequence == *current,
                device: record.device,
                handle: handle.to_owned(),
                kind: record.entry.kind,
                last_used: to_the_minute(record.last_used)?,
                started: to_the_minute(record.entry.started)?,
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
