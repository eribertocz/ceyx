//! The tests of the check of a token for Accipiter (SGN-5.2, SGN-5.7): cases 31 to 34 of the sign-in.

mod check;
mod claims;

use std::collections::VecDeque;
use std::sync::Mutex;

use ceyx_accipiter_client::{
    Accipiter, BrakeShare, CallFailure, CallFuture, CallReport, Called, Caller, Catalog,
    CompactReceipt, LaneLimits, NeighborError, News, OfferedValues, OpenedSession,
    PersonCapabilities, QueryAnswer, QueryRequest, RequestIdentifier, SessionOpening,
    SessionTicket, ValuesRequest,
};
use ceyx_contracts::document::Node;
use ceyx_contracts::error::{ErrorClass, Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::{ErrorUpstream, ErrorUpstreamClass};
use ceyx_text::collation::InterfaceLanguage;

use crate::attempt::SecretText;

/// The identifier of the Accipiter of the tests.
pub(crate) const RESOURCE: &str = "https://accipiter.example";

/// A token of the claims `claims`, whose signature nobody verified.
pub(crate) fn token(claims: &str) -> SecretText {
    let part = |text: &str| crate::attempt::base64url(text.as_bytes());
    let text = format!(r#"{}.{}.c2ln"#, part(r#"{"alg":"EdDSA"}"#), part(claims));
    SecretText::new(text)
}

/// The claims of a token for [`RESOURCE`] issued at `issued` that expires at `expires`, in seconds.
pub(crate) fn claims(issued: i64, expires: i64) -> String {
    format!(r#"{{"aud":["other","{RESOURCE}"],"iat":{issued},"exp":{expires}}}"#)
}

/// What an Accipiter answers when it is asked for its capabilities.
pub(crate) enum Says {
    /// Its capabilities.
    Yes,
    /// The error `code` of `class`.
    Error(&'static str, ErrorUpstreamClass),
    /// Nothing: it cannot be reached.
    Nothing,
    /// Nothing leaves: the brake of this installation is on.
    Braked,
}

/// An Accipiter that answers what it is told and writes down each token it receives.
#[derive(Default)]
pub(crate) struct Told {
    /// The answers, in their order; then its capabilities.
    pub(crate) says: Mutex<VecDeque<Says>>,
    /// The tokens it was sent.
    pub(crate) sent: Mutex<Vec<String>>,
}

impl Told {
    /// The Accipiter that answers `says`.
    pub(crate) fn of(says: impl IntoIterator<Item = Says>) -> Self {
        Self {
            says: Mutex::new(says.into_iter().collect()),
            sent: Mutex::default(),
        }
    }
}

/// The failure of the brake.
pub(crate) fn braked() -> Failure {
    let wait = RetryAfterSeconds::at_least_one(55);
    Failure::retry_after(RetryAfterErrorCode::SIGN_TOO_MANY_FAILURES, wait)
}

/// Capabilities as any person has.
fn capabilities() -> PersonCapabilities {
    let one = std::num::NonZeroU32::MIN;
    PersonCapabilities {
        version: "0.9.0".to_owned(),
        functions: std::collections::BTreeSet::new(),
        requests_at_once: one,
        requests_per_minute: one,
        interactive: LaneLimits {
            time_limit: std::time::Duration::from_secs(30),
            longest_wait: std::time::Duration::from_secs(10),
        },
        longest_session: std::time::Duration::from_hours(24),
        as_read: Node::Object(Vec::new()),
    }
}

/// The call that ended with `outcome`.
fn called<'a, T: Send + 'a>(outcome: Result<T, CallFailure>) -> CallFuture<'a, T> {
    let report = CallReport::default();
    Box::pin(std::future::ready(Called { outcome, report }))
}

impl Accipiter for Told {
    fn takes_new_tokens(&self, _: BrakeShare) -> Result<(), Failure> {
        match self.says.lock().unwrap().front() {
            Some(Says::Braked) => Err(braked()),
            _ => Ok(()),
        }
    }

    fn capabilities<'a>(&'a self, caller: &'a Caller) -> CallFuture<'a, PersonCapabilities> {
        let says = self.says.lock().unwrap().pop_front().unwrap_or(Says::Yes);
        if !matches!(says, Says::Braked) {
            let token = caller.token.expose().to_owned();
            self.sent.lock().unwrap().push(token);
        }
        called(match says {
            Says::Yes => Ok(capabilities()),
            Says::Error(code, class) => Err(CallFailure::Neighbor(Box::new(NeighborError {
                class: ErrorClass::Internal,
                upstream: ErrorUpstream {
                    class,
                    code: code.to_owned(),
                    diagnostics: None,
                    location: None,
                    request_id: "r-1".to_owned(),
                },
                message: "Any.".to_owned(),
                retry_after: None,
                defective_query: false,
            }))),
            Says::Nothing => Err(CallFailure::Call(Failure::internal())),
            Says::Braked => Err(CallFailure::Call(braked())),
        })
    }

    fn ready(&self) -> CallFuture<'_, ()> {
        panic!("not asked")
    }
    fn receipt_keys(&self) -> CallFuture<'_, Vec<u8>> {
        panic!("not asked")
    }
    fn catalog<'a>(&'a self, _: &'a Caller, _: InterfaceLanguage) -> CallFuture<'a, Catalog> {
        panic!("not asked")
    }
    fn open_session<'a>(
        &'a self,
        _: &'a Caller,
        _: &'a SessionOpening,
    ) -> CallFuture<'a, OpenedSession> {
        panic!("not asked")
    }
    fn news<'a>(&'a self, _: &'a Caller, _: &'a SessionTicket) -> CallFuture<'a, News> {
        panic!("not asked")
    }
    fn query<'a>(
        &'a self,
        _: &'a Caller,
        _: &'a SessionTicket,
        _: &'a PersonCapabilities,
        _: &'a QueryRequest,
    ) -> CallFuture<'a, QueryAnswer> {
        panic!("not asked")
    }
    fn values<'a>(
        &'a self,
        _: &'a Caller,
        _: &'a SessionTicket,
        _: &'a PersonCapabilities,
        _: &'a ValuesRequest,
    ) -> CallFuture<'a, OfferedValues> {
        panic!("not asked")
    }
    fn receipt<'a>(
        &'a self,
        _: &'a Caller,
        _: &'a RequestIdentifier,
    ) -> CallFuture<'a, Option<CompactReceipt>> {
        panic!("not asked")
    }
    fn session_summary<'a>(
        &'a self,
        _: &'a Caller,
        _: &'a SessionTicket,
    ) -> CallFuture<'a, CompactReceipt> {
        panic!("not asked")
    }
    fn cancel<'a>(&'a self, _: &'a Caller, _: &'a RequestIdentifier) -> CallFuture<'a, ()> {
        panic!("not asked")
    }
}
