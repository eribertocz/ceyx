//! `DELETE /me/sessions/{session}`: ending one of the person's own sessions, on every server
//! (CON-44.3, SGN-4.6).

use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_server::{CookieName, Reply, ReplyBody, RequestHead, SetCookie, Status};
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

/// The sequence of the session whose handle ends the path of `target`.
///
/// # Errors
///
/// `CYX_HTTP_ROUTE_NOT_FOUND` when it is not 64 lowercase hexadecimal digits.
fn named_sequence(target: &str) -> Result<SequenceName, Failure> {
    let path = target.split('?').next().unwrap_or_default();
    let handle = path.rsplit('/').next().unwrap_or_default();
    let is_handle = handle.len() == HANDLE_DIGITS
        && handle
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    if !is_handle {
        return Err(not_found());
    }
    SequenceName::new(&format!("{SESSIONS_PREFIX}{handle}")).map_err(|_| not_found())
}

/// `CYX_HTTP_ROUTE_NOT_FOUND`: the same answer as an address that does not exist (CON-44.3).
fn not_found() -> Failure {
    Failure::new(ErrorCode::HTTP_ROUTE_NOT_FOUND)
}
