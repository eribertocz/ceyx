//! The client assertion of `private_key_jwt` (SGN-2.12): a new JWT signed with the client key
//! for each request to the token endpoint.

use std::fmt;
use std::fmt::Write as _;

use ceyx_clock_and_randomness::{Clock, Randomness, random_bytes};
use ceyx_contracts::document::{Node, SafeInteger, canonical_bytes};
use ceyx_contracts::error::Failure;

use crate::base64url;
use crate::client_key::ClientKey;

/// The life of an assertion, in seconds: `exp` is `iat` plus this (SGN-2.12).
const LIFE_SECONDS: i64 = 60;

/// The number of random bytes of `jti`: 128 bits (SGN-2.12).
const JTI_BYTES: usize = 16;

/// The nanoseconds of one second.
const NANOSECONDS_PER_SECOND: i128 = 1_000_000_000;

/// A client assertion: a JWT in compact form. It is a credential: its `Debug` never shows it
/// (ENG-3.10, SGN-1.3).
pub struct ClientAssertion(String);

impl ClientAssertion {
    /// The JWT, to send as `client_assertion` to the token endpoint, and nowhere else.
    ///
    /// ```
    /// use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
    /// use ceyx_crypto::{ClientKey, client_assertion};
    ///
    /// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
    /// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
    /// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
    /// # let document = [prefix.as_slice(), seed].concat();
    /// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
    /// let key = ClientKey::from_pkcs8(&document).unwrap();
    /// let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
    /// let randomness = ScriptedRandomness::new(vec![0; 16]);
    /// let assertion =
    ///     client_assertion(&key, "ceyx", "https://id.example.com/token", &clock, &randomness).unwrap();
    /// assert_eq!(assertion.as_str().split('.').count(), 3);
    /// assert_eq!(format!("{assertion:?}"), "ClientAssertion(..)");
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ClientAssertion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ClientAssertion(..)")
    }
}

/// A new client assertion of `key` for the client `client_identifier` and the token endpoint
/// `token_endpoint` (SGN-2.12). Its header has `alg` by the key, `typ` `JWT` and `kid` the JWK
/// thumbprint of the public key (RFC 7638); its claims are `iss` and `sub` the client
/// identifier, `aud` the token endpoint, `jti` 128 bits of `randomness` as 32 lowercase
/// hexadecimal digits, `iat` the wall time of `clock` in whole seconds and `exp` 60 seconds
/// later. Header and claims are written in the canonical form of RFC 8785.
///
/// ```
/// use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};
/// use ceyx_contracts::document::{canonical_bytes};
/// use ceyx_crypto::{
///     ClientKey, JsonWebKeySet, SignatureAlgorithm, SigningKey, client_assertion, public_key_set,
///     verify_compact_jws,
/// };
///
/// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
/// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
/// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
/// # let document = [prefix.as_slice(), seed].concat();
/// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
/// let key = ClientKey::from_pkcs8(&document).unwrap();
/// let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
/// let randomness = ScriptedRandomness::new(vec![0xab; 16]);
/// let assertion =
///     client_assertion(&key, "ceyx", "https://id.example.com/token", &clock, &randomness).unwrap();
/// let public = canonical_bytes(&public_key_set(&[SigningKey::from_pkcs8(&document).unwrap()]));
/// let keys = JsonWebKeySet::read(&public).unwrap();
/// let verified =
///     verify_compact_jws(assertion.as_str(), &[SignatureAlgorithm::EdDsa], &keys).unwrap();
/// let claims = String::from_utf8(verified.payload().to_vec()).unwrap();
/// assert!(claims.contains(r#""exp":60,"iat":0,"iss":"ceyx""#));
/// assert!(claims.contains(&format!(r#""jti":"{}""#, "ab".repeat(16))));
/// ```
///
/// # Errors
///
/// The failure of `randomness`, unchanged; [`Failure::internal`] when the time is outside the
/// integers of a contract or the library fails to sign.
pub fn client_assertion(
    key: &ClientKey,
    client_identifier: &str,
    token_endpoint: &str,
    clock: &dyn Clock,
    randomness: &dyn Randomness,
) -> Result<ClientAssertion, Failure> {
    let jti = lowercase_hexadecimal(&random_bytes::<JTI_BYTES>(randomness)?);
    let issued_at = clock
        .wall_time()
        .unix_nanoseconds()
        .div_euclid(NANOSECONDS_PER_SECOND);
    let issued_at = i64::try_from(issued_at).map_err(|_| Failure::internal())?;
    let expires_at = issued_at
        .checked_add(LIFE_SECONDS)
        .ok_or_else(Failure::internal)?;
    let header = Node::Object(vec![
        text("alg", key.algorithm().name()),
        text("kid", key.thumbprint()),
        text("typ", "JWT"),
    ]);
    let claims = Node::Object(vec![
        text("iss", client_identifier),
        text("sub", client_identifier),
        text("aud", token_endpoint),
        text("jti", &jti),
        (String::from("iat"), integer(issued_at)?),
        (String::from("exp"), integer(expires_at)?),
    ]);
    let mut assertion = base64url::encode(&canonical_bytes(&header));
    assertion.push('.');
    assertion.push_str(&base64url::encode(&canonical_bytes(&claims)));
    let signature = key.sign(assertion.as_bytes())?;
    assertion.push('.');
    assertion.push_str(&base64url::encode(&signature));
    Ok(ClientAssertion(assertion))
}

/// The member `name` with the string `value`.
fn text(name: &str, value: &str) -> (String, Node) {
    (name.to_owned(), Node::Text(value.to_owned()))
}

/// The integer node of `value`.
fn integer(value: i64) -> Result<Node, Failure> {
    SafeInteger::new(value)
        .map(Node::Integer)
        .ok_or_else(Failure::internal)
}

/// The lowercase hexadecimal digits of `bytes`, two per byte.
fn lowercase_hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().fold(
        String::with_capacity(bytes.len() * 2),
        |mut digits, byte| {
            let _ = write!(digits, "{byte:02x}");
            digits
        },
    )
}
