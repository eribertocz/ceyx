//! The exchange of the code at the token endpoint (SGN-3.1, SGN-3.5): the code, the fixed
//! return address and the PKCE verifier, proved by the client (SGN-1.1).

use super::json::{Member, integer, members, text};
use super::start::SignInAttempts;
use super::values::SecretText;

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

/// Exchanges `code` with `verifier` at the token endpoint of the provider of `attempts`
/// (RFC 6749 section 4.1.3, RFC 7636 section 4.5), or `None` when it cannot be exchanged: no
/// answer, an answer that is not 200, or a body that is not a JSON object with an `id_token`,
/// an `access_token` and a `token_type` of `Bearer` (in any case).
pub(super) async fn exchange(
    attempts: &SignInAttempts<'_>,
    code: &SecretText,
    verifier: &SecretText,
) -> Option<ExchangedTokens> {
    let token_endpoint = attempts.provider.token_endpoint();
    let pairs = [
        ("grant_type", "authorization_code"),
        ("code", code.expose()),
        ("redirect_uri", attempts.settings.return_address.as_str()),
        ("code_verifier", verifier.expose()),
    ];
    let ports = (attempts.steps.clock, attempts.steps.randomness);
    let request = attempts
        .client
        .form_request(token_endpoint, token_endpoint, &pairs, ports)
        .ok()?;
    let reply = attempts.calls.call(request).await.ok()?.ok()?;
    if reply.status != 200 {
        return None;
    }
    read_tokens(&reply.body)
}

/// The tokens of the answer `body` of the token endpoint (RFC 6749 section 5.1).
fn read_tokens(body: &[u8]) -> Option<ExchangedTokens> {
    let members = members(body)?;
    let required = |name| match text(&members, name) {
        Member::Present(value) if !value.is_empty() => Some(SecretText::new(value.to_owned())),
        _ => None,
    };
    let bearer = matches!(text(&members, "token_type"),
        Member::Present(kind) if kind.eq_ignore_ascii_case("bearer"));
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
    bearer.then_some(())?;
    Some(ExchangedTokens {
        id_token: required("id_token")?,
        access_token: required("access_token")?,
        refresh_token,
        expires_in,
    })
}
