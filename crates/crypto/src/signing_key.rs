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
    /// ```
    /// use ceyx_crypto::{KeyNotAccepted, SigningKey};
    ///
    /// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
    /// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
    /// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
    /// # let document = [prefix.as_slice(), seed].concat();
    /// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
    /// let key = SigningKey::from_pkcs8(&document).unwrap();
    /// assert_eq!(key.key_identifier(), "kPrK_qmxVWaYVA9wwBF6Iuo3vVzz7TxHCTwXBygrS4k");
    /// assert_eq!(SigningKey::from_pkcs8(b"no key").unwrap_err(), KeyNotAccepted);
    /// ```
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
    ///
    /// ```
    /// use ceyx_crypto::{SignatureAlgorithm, SigningKey};
    ///
    /// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
    /// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
    /// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
    /// # let document = [prefix.as_slice(), seed].concat();
    /// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
    /// let key = SigningKey::from_pkcs8(&document).unwrap();
    /// assert_eq!(key.algorithm(), SignatureAlgorithm::EdDsa);
    /// ```
    #[must_use]
    pub const fn algorithm(&self) -> SignatureAlgorithm {
        self.0.algorithm()
    }

    /// The `kid` of the key: the JWK thumbprint of its public key (RFC 7638), with SHA-256, in
    /// base64url without padding.
    ///
    /// ```
    /// use ceyx_crypto::SigningKey;
    ///
    /// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
    /// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
    /// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
    /// # let document = [prefix.as_slice(), seed].concat();
    /// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
    /// let key = SigningKey::from_pkcs8(&document).unwrap();
    /// // The thumbprint of RFC 8037, appendix A.3.
    /// assert_eq!(key.key_identifier(), "kPrK_qmxVWaYVA9wwBF6Iuo3vVzz7TxHCTwXBygrS4k");
    /// ```
    #[must_use]
    pub fn key_identifier(&self) -> &str {
        self.0.thumbprint()
    }

    /// The JWK of the public key only, with `kid`, `alg` and `use` `sig` (CON-27.3): for
    /// Ed25519 `kty` `OKP`, `crv` `Ed25519` and `x`; for P-256 `kty` `EC`, `crv` `P-256`, `x`
    /// and `y`.
    ///
    /// ```
    /// use ceyx_contracts::document::canonical_bytes;
    /// use ceyx_crypto::SigningKey;
    ///
    /// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
    /// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
    /// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
    /// # let document = [prefix.as_slice(), seed].concat();
    /// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
    /// let key = SigningKey::from_pkcs8(&document).unwrap();
    /// assert_eq!(
    ///     String::from_utf8(canonical_bytes(&key.public_json_web_key())).unwrap(),
    ///     concat!(
    ///         r#"{"alg":"EdDSA","crv":"Ed25519","#,
    ///         r#""kid":"kPrK_qmxVWaYVA9wwBF6Iuo3vVzz7TxHCTwXBygrS4k","kty":"OKP","use":"sig","#,
    ///         r#""x":"11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo"}"#,
    ///     )
    /// );
    /// ```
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
///
/// ```
/// use ceyx_contracts::document::{Node, canonical_bytes};
/// use ceyx_crypto::{SigningKey, public_key_set};
///
/// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
/// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
/// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
/// # let document = [prefix.as_slice(), seed].concat();
/// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
/// let key = SigningKey::from_pkcs8(&document).unwrap();
/// let public = key.public_json_web_key();
/// assert_eq!(
///     public_key_set(&[key]),
///     Node::Object(vec![("keys".to_owned(), Node::List(vec![public]))])
/// );
/// assert_eq!(canonical_bytes(&public_key_set(&[])), br#"{"keys":[]}"#);
/// ```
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
