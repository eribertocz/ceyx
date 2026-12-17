//! A session signed in on a server for the measurement, and what the store holds of it.
//!
//! The session is written as a sign-in writes it (SGN-4.1, SGN-4.2): 256 bits of the randomness
//! port as its identifier, its first step sealed in the sequence named by their digest. The test
//! identity provider signs no ID token, so the step is written here rather than through
//! `Sessions::create`, which validates one. The identifier is held in memory only.

use ceyx_clock_and_randomness::random_bytes;
use ceyx_contracts::error::Failure;
use ceyx_http_server::{CookieName, RequestHead};
use ceyx_sign_in::session::SessionRecord;
use ceyx_storage::sequence::WriteOutcome;
use ceyx_storage::session::{HeldSessions, SealedRead, SessionIdentifier};

use crate::installation::signed_in;
use crate::servers::Server;

/// The hexadecimal digits of a cookie, in order.
const DIGITS: &[u8; 16] = b"0123456789abcdef";

/// A session signed in: the 256 bits of its identifier.
#[derive(Clone, Copy)]
pub(crate) struct SignedIn([u8; 32]);

impl SignedIn {
    /// The identifier of the session.
    pub(crate) const fn identifier(&self) -> SessionIdentifier {
        SessionIdentifier::from_bytes(self.0)
    }

    /// The head of a request of the browser on the session that is not an act of the person:
    /// a `GET` of the sessions with the session cookie (SGN-4.1).
    pub(crate) fn request(&self) -> RequestHead {
        let value: String = self
            .0
            .iter()
            .flat_map(|byte| [byte >> 4, byte & 0x0f])
            .map(|digit| char::from(DIGITS[usize::from(digit)]))
            .collect();
        let cookie = format!("{}={value}", CookieName::Session.as_str());
        RequestHead {
            method: "GET".to_owned(),
            target: "/api/v1/sessions".to_owned(),
            headers: vec![("Cookie".to_owned(), cookie.into_bytes())],
        }
    }
}

/// Signs a session in on `server`, now: an author whose renewal is due.
///
/// # Errors
///
/// The failure of the randomness or of storage; [`Failure::internal`] when the step is taken or
/// does not open, which 256 random bits exclude.
pub(crate) async fn sign_in(server: &Server) -> Result<SignedIn, Failure> {
    let signed = SignedIn(random_bytes::<32>(&*server.ports.randomness)?);
    let record = signed_in(server.ports.clock.wall_time())?;
    let step = record.step().ok_or_else(Failure::internal)?;
    let sequence = signed.identifier().sequence()?;
    match server.steps().write(&sequence, None, step).await? {
        Ok(WriteOutcome::Written(_)) => Ok(signed),
        Ok(WriteOutcome::Taken(_)) | Err(_) => Err(Failure::internal()),
    }
}

/// The generation of the tokens of the live session `signed` as `server` reads it from the
/// store; `None` when it is not live.
///
/// # Errors
///
/// The failure of storage.
pub(crate) async fn generation(server: &Server, signed: &SignedIn) -> Result<Option<u64>, Failure> {
    let read = HeldSessions::new()
        .session(&server.steps(), &signed.identifier())
        .await?;
    let SealedRead::Found(step) = read else {
        return Ok(None);
    };
    Ok(step
        .document()
        .body
        .as_ref()
        .and_then(SessionRecord::read)
        .map(|record| record.tokens.generation.get()))
}
