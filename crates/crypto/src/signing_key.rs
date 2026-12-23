//! A key with which Ceyx signs what it states (SGN-11.1, CFG-3.23): Ed25519, which signs with
//! `EdDSA`, or P-256, which signs with `ES256`; and the key set of its public keys.

use std::fmt;

use ceyx_contracts::document::Node;
use ceyx_contracts::error::Failure;

use crate::client_key::{ClientKey, KeyNotAccepted};
use crate::signature_algorithm::SignatureAlgorithm;

/// The value of `use` of every published key: it signs (RFC 7517, section 4.2).
const SIGNATURE_USE: &str = "sig";

/// The bytes of an Ed25519 private key (RFC 8032, 5.1.5).
const ED25519_LENGTH: usize = 32;

/// A private key of Ed25519 or P-256 with which Ceyx signs, found by its `kid`: the JWK
/// thumbprint of its public key (RFC 7638, SHA-256, base64url without padding), never
/// configured (CFG-3.23). Its private bytes cannot be read back, and its `Debug` shows only
/// its `kid` (ENG-3.10, SGN-11.3).
pub struct SigningKey(ClientKey);

impl SigningKey {
    /// The key of the PKCS #8 document `document` (RFC 5208 or RFC 5958, DER).
    ///
    /// # Errors
    ///
    /// [`KeyNotAccepted`] when `document` is not the document of an Ed25519 or a P-256 key: an
    /// RSA key, a key of another curve, or no key.
    pub fn from_pkcs8(document: &[u8]) -> Result<Self, KeyNotAccepted> {
        let key = ClientKey::from_pkcs8(document)?;
        match key.algorithm() {
            SignatureAlgorithm::EdDsa | SignatureAlgorithm::Es256 => Ok(Self(key)),
            SignatureAlgorithm::Rs256 | SignatureAlgorithm::Ps256 => Err(KeyNotAccepted),
        }
    }

    /// The Ed25519 key of the 64 lowercase hexadecimal digits `digits`, which write the 32 bytes of
    /// its private key (RFC 8032, 5.1.5), as an installer makes it (REL-3.6).
    ///
    /// ```
    /// use ceyx_crypto::{SignatureAlgorithm, SigningKey};
    ///
    /// let digits = b"9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";
    /// let key = SigningKey::from_hexadecimal(digits).expect("a key");
    /// assert_eq!(key.algorithm(), SignatureAlgorithm::EdDsa);
    /// assert_eq!(key.key_identifier(), "kPrK_qmxVWaYVA9wwBF6Iuo3vVzz7TxHCTwXBygrS4k");
    /// assert!(SigningKey::from_hexadecimal(b"9d61").is_err());
    /// ```
    ///
    /// # Errors
    ///
    /// [`KeyNotAccepted`] when `digits` are not 64 lowercase hexadecimal digits.
    pub fn from_hexadecimal(digits: &[u8]) -> Result<Self, KeyNotAccepted> {
        let private_key = private_key_of(digits).ok_or(KeyNotAccepted)?;
        ClientKey::from_ed25519(&private_key).map(Self)
    }

    /// The algorithm the key signs with: `EdDSA` or `ES256`.
    #[must_use]
    pub const fn algorithm(&self) -> SignatureAlgorithm {
        self.0.algorithm()
    }

    /// The `kid` of the key: the JWK thumbprint of its public key (RFC 7638), with SHA-256, in
    /// base64url without padding.
    #[must_use]
    pub fn key_identifier(&self) -> &str {
        self.0.thumbprint()
    }

    /// The JWK of the public key only, with `kid`, `alg` and `use` `sig` (CON-27.3): for
    /// Ed25519 `kty` `OKP`, `crv` `Ed25519` and `x`; for P-256 `kty` `EC`, `crv` `P-256`, `x`
    /// and `y`.
    #[must_use]
    pub fn public_json_web_key(&self) -> Node {
        let mut members: Vec<(String, Node)> = self
            .0
            .public_key()
            .required_members()
            .into_iter()
            .map(|(name, value)| (name.to_owned(), Node::Text(value)))
            .collect();
        members.push(text("alg", self.algorithm().name()));
        members.push(text("kid", self.key_identifier()));
        members.push(text("use", SIGNATURE_USE));
        Node::Object(members)
    }

    /// The signature of `message` with the key: for `EdDSA` the 64 bytes of RFC 8032, the same
    /// for the same key and message; for `ES256` `r` then `s`, 32 bytes each (RFC 7518,
    /// section 3.4), whose nonce the library makes (ENG-4.2).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the library fails.
    pub(crate) fn sign(&self, message: &[u8]) -> Result<Vec<u8>, Failure> {
        self.0.sign(message)
    }
}

impl fmt::Debug for SigningKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("SigningKey")
            .field(&self.key_identifier())
            .finish()
    }
}

/// The key set of `keys` as a JWK Set (RFC 7517, section 5): one member `keys`, the public JWK
/// of each key in the order given (CON-27.3).
#[must_use]
pub fn public_key_set(keys: &[SigningKey]) -> Node {
    Node::Object(vec![(
        String::from("keys"),
        Node::List(keys.iter().map(SigningKey::public_json_web_key).collect()),
    )])
}

/// The 32 bytes the 64 lowercase hexadecimal digits `digits` write, or `None` when they are not.
fn private_key_of(digits: &[u8]) -> Option<[u8; ED25519_LENGTH]> {
    let value = |digit: u8| match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    };
    let (pairs, rest) = digits.as_chunks::<2>();
    if !rest.is_empty() || pairs.len() != ED25519_LENGTH {
        return None;
    }
    let mut key = [0; ED25519_LENGTH];
    for (byte, [high, low]) in key.iter_mut().zip(pairs) {
        *byte = value(*high)? << 4 | value(*low)?;
    }
    Some(key)
}

/// The member `name` with the string `value`.
fn text(name: &str, value: &str) -> (String, Node) {
    (name.to_owned(), Node::Text(value.to_owned()))
}
