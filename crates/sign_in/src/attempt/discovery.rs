//! The discovery document of the provider (SGN-2.2, `OpenID Connect` Discovery 1.0): where its
//! addresses come from, checked before any is used.

use ceyx_contracts::error::Failure;
use ceyx_http_client::Method;

use super::json::{Member, boolean, members, text, texts};
use super::provider::{ProviderCalls, ProviderRequest, is_https};
use super::reason::RefusalReason;
use super::said::ProviderSaid;
use super::unread::ProviderUnread;

/// The path of the discovery document under the issuer (`OpenID Connect` Discovery 1.0 section
/// 4).
const DISCOVERY_PATH: &str = "/.well-known/openid-configuration";

/// The PKCE method Ceyx uses (SGN-3.1).
const PKCE_METHOD: &str = "S256";

/// Where the groups of a person are read at sign-in, the `groups_from` of the entry (SGN-2.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupsSource {
    /// From the ID token, `id_token` [Default].
    IdToken,
    /// From the user information endpoint, `userinfo` (SGN-3.21).
    UserInformation,
}

/// The addresses and choices of the provider that the attempt uses, read from its discovery
/// document (SGN-2.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderMetadata {
    /// The issuer, equal by exact text to the configured one (SGN-1.4).
    issuer: String,
    /// `authorization_endpoint`.
    authorization_endpoint: String,
    /// `token_endpoint`.
    token_endpoint: String,
    /// `jwks_uri`.
    jwks_uri: String,
    /// `pushed_authorization_request_endpoint`, when the provider offers pushed authorization
    /// requests (RFC 9126, SGN-3.4).
    pushed_authorization_request_endpoint: Option<String>,
    /// `authorization_response_iss_parameter_supported` (RFC 9207, SGN-3.4).
    states_issuer_in_answer: bool,
    /// `userinfo_endpoint`, when it is an HTTPS address (SGN-3.21).
    user_information_endpoint: Option<String>,
    /// `end_session_endpoint`, when the provider offers RP-Initiated Logout (CON-45.6).
    end_session_endpoint: Option<String>,
}

impl ProviderMetadata {
    /// The metadata of the discovery document `document` of the configured issuer `issuer`,
    /// whose groups are read from `groups_from`, or `None` when it is not one Ceyx can use: not
    /// a JSON object; an `issuer` that is not `issuer` by exact text (SGN-1.4); an
    /// `authorization_endpoint`, `token_endpoint` or `jwks_uri` absent or not `https`; a
    /// `pushed_authorization_request_endpoint` that is not `https`; a
    /// `code_challenge_methods_supported` without `S256` (SGN-3.1); an `end_session_endpoint`
    /// that is not `https` (CON-45.6); an
    /// `authorization_response_iss_parameter_supported` that is not a boolean; or, when the
    /// groups come from [`GroupsSource::UserInformation`], a `userinfo_endpoint` absent or not
    /// `https` (SGN-3.21).
    #[must_use]
    pub fn read(document: &[u8], issuer: &str, groups_from: GroupsSource) -> Option<Self> {
        let members = members(document)?;
        let address = |name| match text(&members, name) {
            Member::Present(value) if is_https(value) => Some(value.to_owned()),
            _ => None,
        };
        let same_issuer =
            matches!(text(&members, "issuer"), Member::Present(found) if found == issuer);
        let pkce = match texts(&members, "code_challenge_methods_supported") {
            Member::Absent => true,
            Member::Present(methods) => methods.contains(&PKCE_METHOD),
            Member::Other => false,
        };
        let optional_address = |name| match text(&members, name) {
            Member::Absent => Some(None),
            Member::Present(value) if is_https(value) => Some(Some(value.to_owned())),
            _ => None,
        };
        let pushed = optional_address("pushed_authorization_request_endpoint")?;
        let end_session_endpoint = optional_address("end_session_endpoint")?;
        let states_issuer_in_answer =
            match boolean(&members, "authorization_response_iss_parameter_supported") {
                Member::Absent => false,
                Member::Present(value) => value,
                Member::Other => return None,
            };
        let user_information_endpoint = address("userinfo_endpoint");
        let groups_readable =
            groups_from == GroupsSource::IdToken || user_information_endpoint.is_some();
        (same_issuer && pkce && groups_readable).then_some(())?;
        Some(Self {
            issuer: issuer.to_owned(),
            authorization_endpoint: address("authorization_endpoint")?,
            token_endpoint: address("token_endpoint")?,
            jwks_uri: address("jwks_uri")?,
            pushed_authorization_request_endpoint: pushed,
            states_issuer_in_answer,
            user_information_endpoint,
            end_session_endpoint,
        })
    }

    /// The issuer.
    #[must_use]
    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    /// The authorization endpoint.
    #[must_use]
    pub fn authorization_endpoint(&self) -> &str {
        &self.authorization_endpoint
    }

    /// The token endpoint.
    #[must_use]
    pub fn token_endpoint(&self) -> &str {
        &self.token_endpoint
    }

    /// The address of the provider's keys.
    #[must_use]
    pub fn jwks_uri(&self) -> &str {
        &self.jwks_uri
    }

    /// The endpoint of pushed authorization requests, when the provider offers them.
    #[must_use]
    pub fn pushed_authorization_request_endpoint(&self) -> Option<&str> {
        self.pushed_authorization_request_endpoint.as_deref()
    }

    /// Whether the provider states its `iss` in every answer (RFC 9207 section 3).
    #[must_use]
    pub const fn states_issuer_in_answer(&self) -> bool {
        self.states_issuer_in_answer
    }

    /// The user information endpoint, when the document names one with an HTTPS address
    /// (SGN-3.21).
    #[must_use]
    pub fn user_information_endpoint(&self) -> Option<&str> {
        self.user_information_endpoint.as_deref()
    }

    /// The provider's sign-out endpoint, when the document names one (CON-45.6, SGN-7.1).
    #[must_use]
    pub fn end_session_endpoint(&self) -> Option<&str> {
        self.end_session_endpoint.as_deref()
    }
}

/// Reads the discovery document of the configured issuer `issuer`, whose groups are read from
/// `groups_from` (SGN-2.2, SGN-3.21): one `GET` of the issuer, without its final `/`,
/// followed by `/.well-known/openid-configuration`; at most the time of PRF-4 and 1 MiB; no
/// redirect followed.
///
/// # Errors
///
/// `CYX_SIGN_PROVIDER_UNAVAILABLE` when the call gives no answer, the answer is not 200 (a
/// redirect included) or the document is not one [`ProviderMetadata::read`] accepts; the
/// failure of `calls` itself, unchanged.
pub async fn discover(
    calls: &dyn ProviderCalls,
    issuer: &str,
    groups_from: GroupsSource,
) -> Result<ProviderMetadata, Failure> {
    discover_or_say_why(calls, issuer, groups_from)
        .await
        .map_err(ProviderUnread::failure)
}

/// Reads the discovery document as [`discover`] does, and says what the provider answered when it
/// cannot be read (SGN-12.2).
///
/// # Errors
///
/// `discovery_failed`, with the failure [`discover`] answers.
pub async fn discover_or_say_why(
    calls: &dyn ProviderCalls,
    issuer: &str,
    groups_from: GroupsSource,
) -> Result<ProviderMetadata, ProviderUnread> {
    let reason = RefusalReason::DiscoveryFailed;
    let request = ProviderRequest {
        method: Method::Get,
        address: format!("{}{DISCOVERY_PATH}", issuer.trim_end_matches('/')),
        headers: vec![("Accept".to_owned(), b"application/json".to_vec())],
        body: Vec::new(),
    };
    let outcome = calls
        .call(request)
        .await
        .map_err(|failure| ProviderUnread::by_caller(reason, failure))?;
    let metadata = match &outcome {
        Ok(reply) if reply.status == 200 => {
            ProviderMetadata::read(&reply.body, issuer, groups_from)
        }
        _ => None,
    };
    metadata.ok_or_else(|| ProviderUnread::by_provider(reason, ProviderSaid::in_call(&outcome)))
}
