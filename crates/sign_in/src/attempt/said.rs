//! What the provider said, as far as the log may repeat it (SGN-12.1, SGN-12.4): the status of its
//! answer, and its error when it is a code of the standards.

use ceyx_http_client::OutboundFailure;

use super::json::{Member, members, text};
use super::provider::ProviderReply;

/// The error codes of RFC 6749, RFC 8707 and `OpenID Connect` Core 1.0 section 3.1.2.6 that the log
/// may hold (SGN-12.4).
const STANDARD_CODES: [&str; 20] = [
    "invalid_request",
    "unauthorized_client",
    ACCESS_DENIED,
    "unsupported_response_type",
    "invalid_scope",
    "server_error",
    "temporarily_unavailable",
    "invalid_client",
    "invalid_grant",
    "unsupported_grant_type",
    "invalid_target",
    "interaction_required",
    LOGIN_REQUIRED,
    "account_selection_required",
    "consent_required",
    "invalid_request_uri",
    "invalid_request_object",
    "request_not_supported",
    "request_uri_not_supported",
    "registration_not_supported",
];

/// The code of a person who refused, or was refused, at the provider.
const ACCESS_DENIED: &str = "access_denied";

/// The code of a person who did not sign in at the provider.
const LOGIN_REQUIRED: &str = "login_required";

/// What the log holds in place of any other error (SGN-12.4).
const UNRECOGNIZED: &str = "unrecognized";

/// What the provider said when a sign-in was refused: the status of its answer and the code of its
/// error, each only when there was one. It holds no text of the provider: its code is one of the
/// texts of SGN-12.4, written here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProviderSaid {
    /// The status of its answer.
    status: Option<u16>,
    /// The code of its error.
    code: Option<&'static str>,
}

impl ProviderSaid {
    /// What `reply` says: its status and the code of its member `error`, when it is a JSON object
    /// that has one.
    pub(super) fn in_reply(reply: &ProviderReply) -> Self {
        let code = members(&reply.body).and_then(|members| match text(&members, "error") {
            Member::Absent => None,
            Member::Present(error) => Some(code_of(error)),
            Member::Other => Some(UNRECOGNIZED),
        });
        Self {
            status: Some(reply.status),
            code,
        }
    }

    /// What the call that ended as `outcome` says: nothing when it had no answer.
    pub(super) fn in_call(outcome: &Result<ProviderReply, OutboundFailure>) -> Self {
        outcome
            .as_ref()
            .map_or_else(|_| Self::default(), Self::in_reply)
    }

    /// What the parameter `error` of an answer at the return address says. The browser brings that
    /// answer, so it has no status.
    pub(super) fn in_parameter(error: &str) -> Self {
        Self {
            status: None,
            code: Some(code_of(error)),
        }
    }

    /// The status of the answer, `neighbor_status` in the log.
    #[must_use]
    pub const fn status(self) -> Option<u16> {
        self.status
    }

    /// The code of the error, `neighbor_code` in the log.
    #[must_use]
    pub const fn code(self) -> Option<&'static str> {
        self.code
    }

    /// Whether the error is something the person did, not something the installation has wrong
    /// (SGN-12.3).
    pub(super) fn is_of_the_person(self) -> bool {
        self.code
            .is_some_and(|code| [ACCESS_DENIED, LOGIN_REQUIRED].contains(&code))
    }
}

/// `error` as the log holds it: the code of SGN-12.4 it is by exact text, or [`UNRECOGNIZED`].
fn code_of(error: &str) -> &'static str {
    STANDARD_CODES
        .into_iter()
        .find(|code| *code == error)
        .unwrap_or(UNRECOGNIZED)
}
