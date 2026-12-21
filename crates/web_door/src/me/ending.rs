//! `DELETE /me/sessions/{session}`: ending one of the person's own sessions, on every server
//! (CON-44.3, SGN-4.6).

use ceyx_activity_log::record::{Act, ActedOn, Door, Ended, RecordedAct, Recording};
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_contracts::generated::ActivityRecordActedOnKind;
use ceyx_http_server::{CookieName, Reply, ReplyBody, RequestHead, SetCookie, Status};
use ceyx_index::session::SessionPerson;
use ceyx_storage::sequence::SequenceName;

use super::list::SESSIONS_PREFIX;
use super::routes::MeRoutes;

/// The digits of a handle: those of a SHA-256 (CON-44.2).
const HANDLE_DIGITS: usize = 64;

impl MeRoutes<'_, '_> {
    /// The reply to `DELETE /me/sessions/{session}` of the request `head`.
    pub(super) async fn end_session(&self, head: &RequestHead) -> Reply {
        self.ended(head).await.unwrap_or_else(Reply::failure)
    }

    /// The reply to `DELETE /me/sessions/{session}` of the request `head`, `request_id`, with
    /// the act recorded by `recorder` before it is answered (ROL-7.1, CON-15.4): one
    /// `sessions_ended`, `object` of kind `session` with the handle, `done`; or `refused` with
    /// its code when the handle, of the form of a handle, is not one of the person's live
    /// sessions (CON-15.9). When the record cannot be written, `CYX_ACT_UNAVAILABLE`.
    pub async fn end_session_recorded(
        &self,
        head: &RequestHead,
        request_id: uuid::Uuid,
        recorder: &dyn Recording,
    ) -> Reply {
        let current = match self.session_of(head).await {
            Ok(current) => current,
            Err(failure) => return Reply::failure(failure),
        };
        let handle = handle_of(&head.target);
        let act = match sessions_ended(&current.record().entry.person, handle, request_id) {
            Ok(act) => act,
            Err(failure) => return Reply::failure(failure),
        };
        match self.ended(head).await {
            Ok(reply) => match recorder.ended(&act, Ended::Done).await {
                Ok(()) => reply,
                Err(failure) => Reply::failure(failure),
            },
            Err(refusal) if handle.is_some() && refusal.code_text() == not_found().code_text() => {
                match recorder.refused(&act, &refusal).await {
                    Ok(()) => Reply::failure(refusal),
                    Err(failure) => Reply::failure(failure),
                }
            }
            Err(failure) => Reply::failure(failure),
        }
    }

    /// Ends the session the handle of `head` names when it is a live session of the person who
    /// asks, as SGN-4.3 ends one, and answers 204. Ending the session that asks signs out of
    /// this device: its 204 also clears the session cookie, and sends no one to the provider.
    ///
    /// # Errors
    ///
    /// `not_signed_in` without a valid session (SGN-4.5); `CYX_HTTP_ROUTE_NOT_FOUND` for a
    /// handle that is not one of the person's own live sessions, whether it exists or not
    /// (PRI-8); the failure of storage.
    async fn ended(&self, head: &RequestHead) -> Result<Reply, Failure> {
        let current = self.session_of(head).await?;
        let sequence = named_sequence(&head.target)?;
        let own = self
            .index
            .entry(&sequence)?
            .is_some_and(|entry| entry.person == current.record().entry.person);
        if !own {
            return Err(not_found());
        }
        let mut feed = self.feed.lock().await;
        let mut memory = self.memory.lock().await;
        let sessions = self.sessions();
        if sequence == current.sequence()? {
            sessions.end(&mut feed, &mut memory, &current).await?;
            let reply = Reply::new(Status::NoContent, ReplyBody::Empty);
            return Ok(reply.with_cookie(SetCookie::Clear(CookieName::Session)));
        }
        if sessions
            .end_named(&mut feed, &mut memory, &sequence)
            .await?
        {
            Ok(Reply::new(Status::NoContent, ReplyBody::Empty))
        } else {
            Err(not_found())
        }
    }
}

/// The act `sessions_ended` of `person` through the browser in the request `request_id`, with
/// `object` of kind `session` naming `handle` when there is one (CON-15.4).
///
/// # Errors
///
/// [`Failure::internal`] when `request_id` is not a version 7 uuid, which the HTTP server
/// never gives.
fn sessions_ended(
    person: &SessionPerson,
    handle: Option<&str>,
    request_id: uuid::Uuid,
) -> Result<Act, Failure> {
    let mut act = Act::of_person(
        RecordedAct::SessionsEnded,
        person.issuer(),
        person.subject(),
        Door::Browser,
        request_id,
    )?;
    act.object = handle.map(|handle| ActedOn::Item {
        kind: ActivityRecordActedOnKind::Session,
        id: handle.to_owned(),
        version: None,
    });
    Ok(act)
}

/// The handle that ends the path of `target`, when it is 64 lowercase hexadecimal digits.
fn handle_of(target: &str) -> Option<&str> {
    let path = target.split('?').next().unwrap_or_default();
    let handle = path.rsplit('/').next().unwrap_or_default();
    let is_handle = handle.len() == HANDLE_DIGITS
        && handle
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    is_handle.then_some(handle)
}

/// The sequence of the session whose handle ends the path of `target`.
///
/// # Errors
///
/// `CYX_HTTP_ROUTE_NOT_FOUND` when it is not 64 lowercase hexadecimal digits.
fn named_sequence(target: &str) -> Result<SequenceName, Failure> {
    let handle = handle_of(target).ok_or_else(not_found)?;
    SequenceName::new(&format!("{SESSIONS_PREFIX}{handle}")).map_err(|_| not_found())
}

/// `CYX_HTTP_ROUTE_NOT_FOUND`: the same answer as an address that does not exist (CON-44.3).
fn not_found() -> Failure {
    Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND)
}

#[cfg(test)]
mod recorded {
    use ceyx_activity_log::record::{ActedOn, Door, RecordedAct};
    use ceyx_contracts::generated::ActivityRecordActedOnKind;
    use ceyx_index::session::SessionPerson;

    use super::{handle_of, sessions_ended};

    /// A handle of the form of CON-44.2.
    const HANDLE: &str = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0";

    #[test]
    fn rol_7_1_con_15_4_ending_a_session_by_its_handle_is_sessions_ended_on_that_session() {
        let person =
            SessionPerson::new("https://id.example.test".to_owned(), "person-1".to_owned());
        let request = uuid::Uuid::from_u128(0x0193_a1b2_7c3d_7e4f_8a5b_6c7d_8e9f_0a21);
        let target = format!("/api/v1/me/sessions/{HANDLE}");
        let act = sessions_ended(&person, handle_of(&target), request).unwrap();
        assert_eq!(act.act, RecordedAct::SessionsEnded);
        assert_eq!(act.door, Door::Browser);
        assert_eq!(
            act.object,
            Some(ActedOn::Item {
                kind: ActivityRecordActedOnKind::Session,
                id: HANDLE.to_owned(),
                version: None,
            })
        );
        assert_eq!(handle_of("/api/v1/me/sessions/NOT-A-HANDLE"), None);
        let other = sessions_ended(&person, None, request).unwrap();
        assert_eq!(other.object, None);
    }
}
