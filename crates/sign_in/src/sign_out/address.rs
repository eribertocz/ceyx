//! The answer of `POST /signout` and the address of the provider's sign-out (SGN-7.1,
//! CON-45.6).

use ceyx_contracts::error::Failure;
use ceyx_http_server::{CookieName, RedirectAddress, Reply, ReplyBody, SetCookie, Status};

use super::signing_out::SignedOut;
use crate::attempt::ProviderMetadata;

/// What the address of the provider's sign-out is made of (SGN-7.1, SGN-2.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignOutSettings {
    /// The client identifier of Ceyx, `identity.client_id`.
    pub client_id: String,
    /// The public address of Ceyx, `server.address`.
    pub public_address: String,
    /// Whether the provider accepts `logout_hint`, `identity.logout_hint` (SGN-2.3).
    pub accepts_logout_hint: bool,
}

/// The address of the provider's sign-out (`OpenID Connect RP-Initiated Logout`) at `endpoint`:
/// `client_id`, `post_logout_redirect_uri` (the public address followed by `/`) and, when the
/// provider accepts it and `sid` is given, `logout_hint` with the `sid` (SGN-7.1, CON-45.6).
/// Never `id_token_hint`. `None` when the address cannot be an answer's redirect.
#[must_use]
pub fn provider_sign_out_address(
    endpoint: &str,
    settings: &SignOutSettings,
    sid: Option<&str>,
) -> Option<RedirectAddress> {
    let return_address = format!("{}/", settings.public_address.trim_end_matches('/'));
    let mut pairs = vec![
        ("client_id", settings.client_id.as_str()),
        ("post_logout_redirect_uri", return_address.as_str()),
    ];
    if let Some(sid) = sid.filter(|_| settings.accepts_logout_hint) {
        pairs.push(("logout_hint", sid));
    }
    let query = pairs
        .iter()
        .map(|(name, value)| format!("{name}={}", percent_encoded(value)))
        .collect::<Vec<_>>()
        .join("&");
    let separator = if endpoint.contains('?') { '&' } else { '?' };
    RedirectAddress::new(format!("{endpoint}{separator}{query}"))
}

/// The answer of `POST /signout` (CON-45.6): the session cookie cleared in every case; 303 to
/// the provider's sign-out when `provider` names its `end_session_endpoint`, with
/// `logout_hint` only for a session that was valid; 204 without that endpoint or without
/// `provider`, when discovery failed. A failure of storage is answered as it is.
#[must_use]
pub fn sign_out_reply(
    signed_out: Result<SignedOut, Failure>,
    provider: Option<&ProviderMetadata>,
    settings: &SignOutSettings,
) -> Reply {
    let cleared = SetCookie::Clear(CookieName::Session);
    let sid = match signed_out {
        Err(failure) => return Reply::failure(failure).with_cookie(cleared),
        Ok(SignedOut::Ended { sid }) => sid,
        Ok(SignedOut::NoSession) => None,
    };
    let address = provider
        .and_then(ProviderMetadata::end_session_endpoint)
        .and_then(|endpoint| provider_sign_out_address(endpoint, settings, sid.as_deref()));
    let status = address.map_or(Status::NoContent, Status::ToProviderSignOut);
    Reply::new(status, ReplyBody::Empty).with_cookie(cleared)
}

/// `value` percent-encoded for a query (RFC 3986): every byte but the unreserved ones.
fn percent_encoded(value: &str) -> String {
    value
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}
