//! The identity provider of the invented people, in the process of each server. It holds
//! nothing: a code and a refresh token carry who they are of, so that a server that takes the
//! place of another renews the sessions of both (STO-7.2). The tokens open nothing real.

use std::sync::Arc;

use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::document::{Node, SafeInteger, canonical_bytes};
use ceyx_contracts::error::Failure;
use ceyx_crypto::{SignedContent, SigningKey, public_key_set, sign_compact_jws};
use ceyx_sign_in::attempt::{ProviderCalls, ProviderFuture, ProviderReply, ProviderRequest};

use super::json::{with_text, with_texts, written};
use super::{CLIENT_ID, ISSUER};

/// The invented Ed25519 key that signs the ID tokens, in PKCS #8: 32 bytes counting from 0x40.
pub(crate) const KEY: [u8; 48] = [
    0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20,
    0x40, 0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x4b, 0x4c, 0x4d, 0x4e, 0x4f,
    0x50, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x5b, 0x5c, 0x5d, 0x5e, 0x5f,
];

/// How long a token lives, in seconds: a server renews every session within it (SGN-5.3).
const LIFE_SECONDS: i64 = 300;

/// What parts the members of a code and of a refresh token; no name and no `nonce` holds it.
const PART: char = '.';

/// The start of a refresh token.
const REFRESH: &str = "refresh";

/// The code the provider hands to the browser of the person `subject` of `groups` who signs in
/// with `nonce`.
pub(crate) fn code_of(subject: &str, groups: &[&str], nonce: &str) -> String {
    [&[nonce, subject][..], groups].concat().join(".")
}

/// The provider.
pub(crate) struct InventedProvider {
    /// The clock of the server, which reads the times of the tokens.
    clock: Arc<dyn Clock>,
    /// The key.
    key: SigningKey,
}

impl InventedProvider {
    /// The provider on `clock`.
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the invented key is refused, which the tests exclude.
    pub(crate) fn new(clock: Arc<dyn Clock>) -> Result<Self, Failure> {
        let key = SigningKey::from_pkcs8(&KEY).map_err(|_| Failure::internal())?;
        Ok(Self { clock, key })
    }

    /// The answer to a request to `address` with the form `body`.
    fn answer(&self, address: &str, body: &[u8]) -> Result<ProviderReply, Failure> {
        let path = address.strip_prefix(ISSUER).unwrap_or_default();
        let body = match path {
            "/.well-known/openid-configuration" => written(vec![
                with_text("issuer", ISSUER),
                with_text("authorization_endpoint", &format!("{ISSUER}/authorize")),
                with_text("token_endpoint", &format!("{ISSUER}/token")),
                with_text("jwks_uri", &format!("{ISSUER}/keys")),
            ]),
            "/keys" => canonical_bytes(&public_key_set(std::slice::from_ref(&self.key))),
            "/token" => return self.tokens(body),
            _ => return Ok(refused()),
        };
        Ok(ProviderReply { status: 200, body })
    }

    /// The tokens the form `body` asks: with a code, or with a refresh token.
    fn tokens(&self, body: &[u8]) -> Result<ProviderReply, Failure> {
        let form = String::from_utf8_lossy(body);
        let given = form.split('&').find_map(|pair| {
            let (name, value) = pair.split_once('=')?;
            matches!(name, "code" | "refresh_token").then_some(value)
        });
        let mut parts = given.unwrap_or_default().split(PART);
        let (Some(first), Some(subject)) = (parts.next(), parts.next()) else {
            return Ok(refused());
        };
        let groups: Vec<String> = parts.map(str::to_owned).collect();
        let nonce = (first != REFRESH).then_some(first);
        let id_token = self.id_token(subject, &groups, nonce)?;
        let refresh = [&[REFRESH.to_owned(), subject.to_owned()][..], &groups].concat();
        let mut members = vec![
            with_text("token_type", "Bearer"),
            with_text("access_token", "invented-access-token"),
            with_text("refresh_token", &refresh.join(".")),
            with_text("id_token", &id_token),
        ];
        members.push(number("expires_in", LIFE_SECONDS)?);
        Ok(ProviderReply {
            status: 200,
            body: written(members),
        })
    }

    /// The ID token of `subject` of `groups`, now, for the sign-in of `nonce`, if any.
    fn id_token(
        &self,
        subject: &str,
        groups: &[String],
        nonce: Option<&str>,
    ) -> Result<String, Failure> {
        let now = self.clock.wall_time().unix_nanoseconds() / 1_000_000_000;
        let now = i64::try_from(now).map_err(|_| Failure::internal())?;
        let mut claims = vec![
            with_text("iss", ISSUER),
            with_text("sub", subject),
            with_text("aud", CLIENT_ID),
            with_text("name", &format!("Invented {subject}")),
            with_text("sid", &format!("sid-{subject}")),
            with_texts("groups", groups),
            number("iat", now)?,
            number("exp", now + LIFE_SECONDS)?,
        ];
        claims.extend(nonce.map(|nonce| with_text("nonce", nonce)));
        sign_compact_jws(&self.key, SignedContent::DayDigest, &written(claims))
    }
}

/// The member `name` with the integer `value`.
fn number(name: &str, value: i64) -> Result<(String, Node), Failure> {
    let value = SafeInteger::new(value).ok_or_else(Failure::internal)?;
    Ok((name.to_owned(), Node::Integer(value)))
}

/// The answer to a request the provider does not serve.
fn refused() -> ProviderReply {
    ProviderReply {
        status: 400,
        body: b"{\"error\":\"invalid_request\"}".to_vec(),
    }
}

impl ProviderCalls for InventedProvider {
    fn call(&self, request: ProviderRequest) -> ProviderFuture<'_> {
        let answer = self.answer(&request.address, &request.body);
        Box::pin(async move { answer.map(Ok) })
    }
}
