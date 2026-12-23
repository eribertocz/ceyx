//! The answer of `POST /signout` and the address of the provider's sign-out (SGN-7.1,
//! CON-45.6).

use ceyx_contracts::document::canonical_bytes;
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::{SignOutContract, SignOutDocument, write_sign_out};
use ceyx_http_server::{CookieName, Reply, ReplyBody, SetCookie, Status};

use super::signing_out::SignedOut;
use crate::attempt::ProviderMetadata;

/// The longest `address` of `ceyx.sign_out`, in characters (CON-45.9).
const LONGEST_ADDRESS: usize = 2_048;

/// What the address of the sign-out at the provider of one issuer entry is made of (SGN-7.1,
/// SGN-2.3, REL-5.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignOutSettings {
    /// The issuer of the entry, which the sessions it is for are of.
    pub issuer: String,
    /// The client identifier of Ceyx at the provider, the `client_id` of the entry.
    pub client_id: String,
    /// The public address of Ceyx, `server.address`.
    pub public_address: String,
    /// Whether the provider accepts `logout_hint`, as the entry says (SGN-2.3).
    pub accepts_logout_hint: bool,
}

/// The address of the provider's sign-out (`OpenID Connect RP-Initiated Logout`) at `endpoint`:
/// `client_id`, `post_logout_redirect_uri` (the public address followed by `/`) and, when the
/// provider accepts it and `sid` is given, `logout_hint` with the `sid` (SGN-7.1, CON-45.6).
/// Never `id_token_hint`. `None` when the address cannot be the `address` of `ceyx.sign_out`:
/// longer than 2 048 characters (CON-45.9), or holding a control character, a space or a
/// character outside ASCII.
#[must_use]
pub fn provider_sign_out_address(
    endpoint: &str,
    settings: &SignOutSettings,
    sid: Option<&str>,
) -> Option<String> {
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
    let address = format!("{endpoint}{separator}{query}");
    let readable = address.bytes().all(|byte| byte.is_ascii_graphic());
    (readable && address.len() <= LONGEST_ADDRESS).then_some(address)
}

/// The answer of `POST /signout` (CON-45.6): the session cookie cleared in every case; 200 with
/// `ceyx.sign_out` in `contract_version` (CON-45.9), whose `address` is the provider's sign-out
/// when `provider`, the one of the entry of the session, names its `end_session_endpoint`, with
/// `logout_hint` only for a session that was valid; no `address` without that endpoint or without
/// `provider`: discovery failed, or no session says which entry of several it is (REL-5.6).
/// A failure of storage is answered as it is.
#[must_use]
pub fn sign_out_reply(
    signed_out: Result<SignedOut, Failure>,
    provider: Option<(&ProviderMetadata, &SignOutSettings)>,
    contract_version: &str,
) -> Reply {
    let cleared = SetCookie::Clear(CookieName::Session);
    let sid = match signed_out {
        Err(failure) => return Reply::failure(failure).with_cookie(cleared),
        Ok(SignedOut::Ended { sid, .. }) => sid,
        Ok(SignedOut::NoSession) => None,
    };
    let address = provider.and_then(|(metadata, settings)| {
        let endpoint = metadata.end_session_endpoint()?;
        provider_sign_out_address(endpoint, settings, sid.as_deref())
    });
    let document = SignOutDocument {
        address,
        contract: SignOutContract::CeyxSignOut,
        contract_version: contract_version.to_owned(),
    };
    let body = ReplyBody::Json(canonical_bytes(&write_sign_out(&document)));
    Reply::new(Status::Ok, body).with_cookie(cleared)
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
