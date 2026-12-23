//! The groups of the person read from the user information endpoint at sign-in (SGN-3.21,
//! `identity.groups_from` `userinfo`): one call, with the access token, after the ID token is
//! validated.

use std::fmt;

use ceyx_contracts::document::Node;
use ceyx_contracts::error::{ErrorCode, Failure};
use ceyx_http_client::Method;
use ceyx_roles::Groups;

use super::discovery::ProviderMetadata;
use super::json::{Member, member, members, text};
use super::provider::{ProviderCalls, ProviderRequest};
use super::values::SecretText;

/// Why the user information could not be used at sign-in. The person sees only
/// `CYX_SIGN_FAILED` and gets no session (SGN-1.2); the reason goes to the log. It holds no
/// value of the answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UserInformationRefusal {
    /// The call failed: no endpoint, no answer, a failure of the caller, or an answer that is
    /// not 200 (a redirect included).
    CallFailed,
    /// The answer is not one JSON object.
    NotAnObject,
    /// Its `sub` differs from the ID token's, or it has none.
    SubjectDifferent,
}

impl UserInformationRefusal {
    /// The name of the reason, for the log.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CallFailed => "user_information_call_failed",
            Self::NotAnObject => "user_information_not_an_object",
            Self::SubjectDifferent => "user_information_subject_different",
        }
    }

    /// The failure the person's request answers: `CYX_SIGN_FAILED` (SGN-3.21).
    #[must_use]
    pub fn failure(self) -> Failure {
        Failure::new(ErrorCode::SIGN_FAILED)
    }
}

/// The answer of the user information endpoint of the person of the ID token. Its `Debug`
/// shows nothing of it (SGN-1.3).
#[derive(Clone, PartialEq, Eq)]
pub struct UserInformation {
    /// The members of the answer, in its order.
    members: Vec<(String, Node)>,
}

impl UserInformation {
    /// The groups the member `claim` gives, the claim the `groups_claim` of the entry names
    /// (SGN-2.4): none when it is missing or is not a list of texts (SGN-6.3).
    #[must_use]
    pub fn groups(&self, claim: &str) -> Groups {
        Groups::from_claim(member(&self.members, claim))
    }
}

impl fmt::Debug for UserInformation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("UserInformation(..)")
    }
}

/// Asks the user information endpoint of `provider` once for the person whose validated ID
/// token has the `sub` `subject` (SGN-3.21): a `GET` with `Authorization: Bearer` and
/// `access_token`, at most the time of PRF-4 and 1 MiB, no redirect followed (SGN-2.2).
///
/// # Errors
///
/// [`UserInformationRefusal`], `CYX_SIGN_FAILED`: when the provider has no user information
/// endpoint or the call fails; when the answer is not one JSON object; when its `sub` is not
/// `subject` by exact text.
pub async fn read_user_information(
    calls: &dyn ProviderCalls,
    provider: &ProviderMetadata,
    access_token: &SecretText,
    subject: &str,
) -> Result<UserInformation, UserInformationRefusal> {
    let endpoint = provider
        .user_information_endpoint()
        .ok_or(UserInformationRefusal::CallFailed)?;
    let authorization = format!("Bearer {}", access_token.expose());
    let request = ProviderRequest {
        method: Method::Get,
        address: endpoint.to_owned(),
        headers: vec![
            ("Authorization".to_owned(), authorization.into_bytes()),
            ("Accept".to_owned(), b"application/json".to_vec()),
        ],
        body: Vec::new(),
    };
    let reply = match calls.call(request).await {
        Ok(Ok(reply)) if reply.status == 200 => reply,
        _ => return Err(UserInformationRefusal::CallFailed),
    };
    let members = members(&reply.body).ok_or(UserInformationRefusal::NotAnObject)?;
    match text(&members, "sub") {
        Member::Present(found) if found == subject => Ok(UserInformation { members }),
        _ => Err(UserInformationRefusal::SubjectDifferent),
    }
}
