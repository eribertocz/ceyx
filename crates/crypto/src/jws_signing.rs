//! The JWS in compact form (RFC 7515, section 7.1) with which Ceyx signs what it states
//! (SGN-11.1, CON-15.12).

use ceyx_contracts::document::{Node, canonical_bytes};
use ceyx_contracts::error::Failure;

use crate::base64url;
use crate::signing_key::SigningKey;

/// What a JWS of Ceyx signs: the value of its `typ` (RFC 7515, section 4.1.9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignedContent {
    /// The daily digest of the activity log: `typ` `ceyx-day-digest+jws` (CON-15.12).
    DayDigest,
}

impl SignedContent {
    /// The value of `typ`.
    #[must_use]
    pub const fn media_type(self) -> &'static str {
        match self {
            Self::DayDigest => "ceyx-day-digest+jws",
        }
    }
}

/// The JWS of `payload` signed with `key`, in compact form: the base64url of the header, of
/// `payload` and of the signature, joined by `.`. The header holds `alg` and `kid` of `key`
/// and `typ` of `content`, in the canonical form of RFC 8785 (CON-15.12). With an `EdDSA` key
/// the same key and payload give the same JWS.
///
/// # Errors
///
/// [`Failure::internal`] when the library fails to sign.
pub fn sign_compact_jws(
    key: &SigningKey,
    content: SignedContent,
    payload: &[u8],
) -> Result<String, Failure> {
    let header = Node::Object(vec![
        text("alg", key.algorithm().name()),
        text("kid", key.key_identifier()),
        text("typ", content.media_type()),
    ]);
    let mut jws = base64url::encode(&canonical_bytes(&header));
    jws.push('.');
    jws.push_str(&base64url::encode(payload));
    let signature = key.sign(jws.as_bytes())?;
    jws.push('.');
    jws.push_str(&base64url::encode(&signature));
    Ok(jws)
}

/// The member `name` with the string `value`.
fn text(name: &str, value: &str) -> (String, Node) {
    (name.to_owned(), Node::Text(value.to_owned()))
}
