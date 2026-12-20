//! Ending the session of a request's cookie (SGN-7.1, CON-45.6).

use ceyx_contracts::error::{ErrorClass, Failure};
use ceyx_http_server::RequestHead;
use ceyx_index::session::SessionPerson;
use ceyx_storage::feed::FeedWriter;
use ceyx_storage::session::HeldSessions;

use crate::session::Sessions;

/// What signing out found.
#[derive(Clone, PartialEq, Eq)]
pub enum SignedOut {
    /// The request had no valid session: nothing was ended.
    NoSession,
    /// The session of the request was ended; the provider's `sid` of it, when it has one.
    Ended {
        /// The provider's own session identifier.
        sid: Option<String>,
        /// The person whose session it was, for the activity log (ROL-7.1).
        person: SessionPerson,
    },
}

impl std::fmt::Debug for SignedOut {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoSession => formatter.write_str("NoSession"),
            Self::Ended { .. } => formatter.write_str("Ended(..)"),
        }
    }
}

impl Sessions<'_> {
    /// Ends the session of the cookie of `head` when it is valid (SGN-7.1): its step that ends
    /// it, followed by its notice in `feed`, so that every server refuses it within 5 seconds
    /// (SGN-4.3, SGN-4.10). A request without a valid session ends nothing.
    ///
    /// # Errors
    ///
    /// The failure of storage, unchanged.
    pub async fn sign_out(
        &self,
        feed: &mut FeedWriter<'_>,
        memory: &mut HeldSessions,
        head: &RequestHead,
    ) -> Result<SignedOut, Failure> {
        let session = match self.of_request(feed, memory, head).await {
            Ok(session) => session,
            Err(failure) if failure.class() == ErrorClass::NotSignedIn => {
                return Ok(SignedOut::NoSession);
            }
            Err(failure) => return Err(failure),
        };
        let sid = session.record().entry.sid.clone();
        let person = session.record().entry.person.clone();
        self.end(feed, memory, &session).await?;
        Ok(SignedOut::Ended { sid, person })
    }
}
