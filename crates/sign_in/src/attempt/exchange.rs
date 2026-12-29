//! The exchange of the code at the token endpoint (SGN-3.1, SGN-3.5): the code, the fixed
//! return address and the PKCE verifier, proved by the client (SGN-1.1); and the refresh of the
//! tokens of a session at renewal, proved the same way (SGN-5.3, SGN-5.5).

use ceyx_clock_and_randomness::{Clock, Randomness};
use ceyx_contracts::error::Failure;

use super::client::ClientIdentity;
use super::discovery::ProviderMetadata;
use super::json::{Member, integer, members, text};
use super::provider::ProviderCalls;
use super::said::ProviderSaid;
use super::scopes::{AccipiterScope, missing_scopes};
use super::start::SignInAttempts;
use super::values::SecretText;

/// The statuses of an answer of a provider that cannot serve now (RFC 9110 section 15.6).
const SERVER_ERRORS: std::ops::RangeInclusive<u16> = 500..=599;

/// The tokens the exchange obtained. Its `Debug` shows none of them (SGN-1.3).
#[derive(PartialEq, Eq)]
pub struct ExchangedTokens {
    /// The ID token, not yet validated (SGN-3.6).
    pub id_token: SecretText,
    /// The access token.
    pub access_token: SecretText,
    /// The refresh token, when the provider gave one.
    pub refresh_token: Option<SecretText>,
    /// The seconds the access token lives, when the provider said.
    pub expires_in: Option<i64>,
}

impl std::fmt::Debug for ExchangedTokens {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("ExchangedTokens(..)")
    }
}

/// A code exchanged.
pub(super) struct Exchange {
    /// The tokens.
    pub(super) tokens: ExchangedTokens,
    /// The scopes of Accipiter asked for and not given (SGN-12.5).
    pub(super) missing_scopes: Vec<AccipiterScope>,
}

/// Exchanges `code` with `verifier` at the token endpoint of the provider of `attempts`
/// (RFC 6749 section 4.1.3, RFC 7636 section 4.5).
///
/// # Errors
///
/// What the provider said (SGN-12.1) when the code cannot be exchanged: no answer, an answer that
/// is not 200, or a body that is not a JSON object with an `id_token`, an `access_token` and a
/// `token_type` of `Bearer` (in any case).
pub(super) async fn exchange(
    attempts: &SignInAttempts<'_>,
    code: &SecretText,
    verifier: &SecretText,
) -> Result<Exchange, ProviderSaid> {
    let token_endpoint = attempts.provider.token_endpoint();
    let pairs = [
        ("grant_type", "authorization_code"),
        ("code", code.expose()),
        ("redirect_uri", attempts.settings.return_address.as_str()),
        ("code_verifier", verifier.expose()),
    ];
    let ports = (attempts.steps.clock, attempts.steps.randomness);
    // A request that could not be made has no answer, as one the provider did not answer.
    let outcome = async {
        let client = attempts.client;
        let request = client.form_request(token_endpoint, token_endpoint, &pairs, ports)?;
        attempts.calls.call(request).await
    }
    .await;
    let Ok(Ok(reply)) = &outcome else {
        return Err(ProviderSaid::default());
    };
    let exchanged = match reply.status {
        200 => read_exchange(&reply.body),
        _ => None,
    };
    exchanged.ok_or_else(|| ProviderSaid::in_reply(reply))
}

/// The answer of the token endpoint to a refresh (SGN-5.5).
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RefreshAnswer {
    /// A token answer of status 200.
    Tokens(TokenAnswer),
    /// The provider refuses: any other answer, but one of status 5xx.
    Refused,
    /// The provider cannot be reached: no answer, or an answer of status 5xx.
    Unreachable,
}

/// Refreshes the tokens with `refresh_token` at the token endpoint of `provider`, proved by
/// `client` (RFC 6749 section 6, SGN-1.1, SGN-2.3): one `POST` within the limits of SGN-2.2,
/// no redirect followed.
///
/// # Errors
///
/// The failure of the client's proof or of `calls` itself, unchanged.
pub(crate) async fn refresh(
    calls: &dyn ProviderCalls,
    provider: &ProviderMetadata,
    client: &ClientIdentity,
    refresh_token: &SecretText,
    ports: (&dyn Clock, &dyn Randomness),
) -> Result<RefreshAnswer, Failure> {
    let token_endpoint = provider.token_endpoint();
    let pairs = [
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token.expose()),
    ];
    let request = client.form_request(token_endpoint, token_endpoint, &pairs, ports)?;
    Ok(match calls.call(request).await? {
        Err(_) => RefreshAnswer::Unreachable,
        Ok(reply) if SERVER_ERRORS.contains(&reply.status) => RefreshAnswer::Unreachable,
        Ok(reply) if reply.status == 200 => {
            read_token_answer(&reply.body).map_or(RefreshAnswer::Refused, RefreshAnswer::Tokens)
        }
        Ok(_) => RefreshAnswer::Refused,
    })
}

/// The exchange the answer `body` of the token endpoint makes of a code (RFC 6749 section 5.1),
/// which must hold an ID token (`OpenID Connect` Core 1.0 section 3.1.3.3).
fn read_exchange(body: &[u8]) -> Option<Exchange> {
    let answer = read_token_answer(body)?;
    Some(Exchange {
        tokens: ExchangedTokens {
            id_token: answer.id_token?,
            access_token: answer.access_token,
            refresh_token: answer.refresh_token,
            expires_in: answer.expires_in,
        },
        missing_scopes: missing_scopes(given_scope(body).as_deref()),
    })
}

/// The `scope` of the token answer `body`, or `None` when it has none or one that is not a text,
/// which says nothing of what was given.
fn given_scope(body: &[u8]) -> Option<String> {
    match text(&members(body)?, "scope") {
        Member::Present(scope) => Some(scope.to_owned()),
        Member::Absent | Member::Other => None,
    }
}

/// A token answer of the token endpoint: an access token of type `Bearer`, with an ID token, a
/// refresh token and a life when the provider gave them. Its `Debug` shows none of them
/// (SGN-1.3).
#[derive(PartialEq, Eq)]
pub(crate) struct TokenAnswer {
    /// The ID token, not yet validated, when the answer holds one.
    pub(crate) id_token: Option<SecretText>,
    /// The access token.
    pub(crate) access_token: SecretText,
    /// The refresh token, when the provider gave one.
    pub(crate) refresh_token: Option<SecretText>,
    /// The seconds the access token lives, when the provider said.
    pub(crate) expires_in: Option<i64>,
}

impl std::fmt::Debug for TokenAnswer {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("TokenAnswer(..)")
    }
}

/// The token answer `body` of the token endpoint (RFC 6749 section 5.1), or `None` when it is
/// not a JSON object with a non-empty `access_token` and a `token_type` of `Bearer` (in any
/// case), or a member it reads holds another kind of value or an empty ID token.
pub(crate) fn read_token_answer(body: &[u8]) -> Option<TokenAnswer> {
    let members = members(body)?;
    let bearer = matches!(text(&members, "token_type"),
        Member::Present(kind) if kind.eq_ignore_ascii_case("bearer"));
    let access_token = match text(&members, "access_token") {
        Member::Present(value) if !value.is_empty() => SecretText::new(value.to_owned()),
        _ => return None,
    };
    let id_token = match text(&members, "id_token") {
        Member::Absent => None,
        Member::Present(value) if !value.is_empty() => Some(SecretText::new(value.to_owned())),
        Member::Present(_) | Member::Other => return None,
    };
    let refresh_token = match text(&members, "refresh_token") {
        Member::Absent => None,
        Member::Present(value) => Some(SecretText::new(value.to_owned())),
        Member::Other => return None,
    };
    let expires_in = match integer(&members, "expires_in") {
        Member::Absent => None,
        Member::Present(seconds) => Some(seconds),
        Member::Other => return None,
    };
    bearer.then_some(TokenAnswer {
        id_token,
        access_token,
        refresh_token,
        expires_in,
    })
}
