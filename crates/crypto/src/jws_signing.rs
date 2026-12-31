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
    /// A receipt as Accipiter signs one: `typ` `accipiter-receipt+jws`. Only for the tests of what
    /// verifies receipts: Ceyx never signs one (RCT-1.2).
    #[cfg(feature = "receipts-of-tests")]
    AccipiterReceipt,
}

impl SignedContent {
    /// The value of `typ`.
    ///
    /// ```
    /// use ceyx_crypto::SignedContent;
    ///
    /// assert_eq!(SignedContent::DayDigest.media_type(), "ceyx-day-digest+jws");
    /// ```
    #[must_use]
    pub const fn media_type(self) -> &'static str {
        match self {
            Self::DayDigest => "ceyx-day-digest+jws",
            #[cfg(feature = "receipts-of-tests")]
            Self::AccipiterReceipt => "accipiter-receipt+jws",
        }
    }
}

/// The JWS of `payload` signed with `key`, in compact form: the base64url of the header, of
/// `payload` and of the signature, joined by `.`. The header holds `alg` and `kid` of `key`
/// and `typ` of `content`, in the canonical form of RFC 8785 (CON-15.12). With an `EdDSA` key
/// the same key and payload give the same JWS.
///
/// ```
/// use ceyx_crypto::{SignedContent, SigningKey, sign_compact_jws};
///
/// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
/// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
/// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
/// # let document = [prefix.as_slice(), seed].concat();
/// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
/// let key = SigningKey::from_pkcs8(&document).unwrap();
/// let sign = |payload| sign_compact_jws(&key, SignedContent::DayDigest, payload).unwrap();
/// assert!(sign(b"{}").contains(".e30."));
/// assert_eq!(sign(b"{}"), sign(b"{}"));
/// assert_ne!(sign(b"{}"), sign(b"[]"));
/// ```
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
