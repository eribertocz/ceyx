//! One public JSON Web Key of RSA, P-256 or Ed25519 (RFC 7517, RFC 7518 section 6, RFC 8037)
//! and the verification of a signature with it.

use aws_lc_rs::signature::{
    ECDSA_P256_SHA256_FIXED, ED25519, RSA_PKCS1_2048_8192_SHA256, RSA_PSS_2048_8192_SHA256,
    RsaPublicKeyComponents, UnparsedPublicKey,
};
use ceyx_contracts::document::Node;

use crate::base64url;
use crate::signature_algorithm::SignatureAlgorithm;

/// The length of one coordinate of a P-256 point, and of an Ed25519 public key.
const COORDINATE_LENGTH: usize = 32;

/// The first byte of an uncompressed elliptic curve point (SEC 1, 2.3.3).
const UNCOMPRESSED_POINT: u8 = 0x04;

/// The public part of a key of one of the three types Ceyx verifies with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PublicKey {
    /// An RSA key: its modulus and exponent, big-endian.
    Rsa {
        /// The modulus `n`.
        modulus: Vec<u8>,
        /// The exponent `e`.
        exponent: Vec<u8>,
    },
    /// A P-256 key: the coordinates of its point, 32 bytes each, big-endian.
    P256 {
        /// The coordinate `x`.
        x: Vec<u8>,
        /// The coordinate `y`.
        y: Vec<u8>,
    },
    /// An Ed25519 key: its 32 bytes.
    Ed25519(Vec<u8>),
}

impl PublicKey {
    /// The key of the JWK `node`, or `None` when it is not an object with the members of an
    /// RSA (`kty` `RSA`), P-256 (`kty` `EC`, `crv` `P-256`) or Ed25519 (`kty` `OKP`, `crv`
    /// `Ed25519`) public key, each in base64url.
    pub(crate) fn from_json(node: &Node) -> Option<Self> {
        match (text_member(node, "kty")?, text_member(node, "crv")) {
            ("RSA", _) => Some(Self::Rsa {
                modulus: bytes_member(node, "n")?,
                exponent: bytes_member(node, "e")?,
            }),
            ("EC", Some("P-256")) => {
                let x = bytes_member(node, "x")?;
                let y = bytes_member(node, "y")?;
                (x.len() == COORDINATE_LENGTH && y.len() == COORDINATE_LENGTH)
                    .then_some(Self::P256 { x, y })
            }
            ("OKP", Some("Ed25519")) => bytes_member(node, "x")
                .filter(|x| x.len() == COORDINATE_LENGTH)
                .map(Self::Ed25519),
            _ => None,
        }
    }

    /// Whether `algorithm` signs with a key of this type.
    pub(crate) const fn fits(&self, algorithm: SignatureAlgorithm) -> bool {
        matches!(
            (self, algorithm),
            (
                Self::Rsa { .. },
                SignatureAlgorithm::Rs256 | SignatureAlgorithm::Ps256
            ) | (Self::P256 { .. }, SignatureAlgorithm::Es256)
                | (Self::Ed25519(_), SignatureAlgorithm::EdDsa)
        )
    }

    /// Whether `signature` is a valid signature of `message` with this key under `algorithm`.
    /// An RSA modulus shorter than 2048 bits never verifies. A key that does not fit the
    /// algorithm never verifies.
    pub(crate) fn verifies(
        &self,
        algorithm: SignatureAlgorithm,
        message: &[u8],
        signature: &[u8],
    ) -> bool {
        match (self, algorithm) {
            (
                Self::Rsa { modulus, exponent },
                SignatureAlgorithm::Rs256 | SignatureAlgorithm::Ps256,
            ) => {
                let parameters = if algorithm == SignatureAlgorithm::Rs256 {
                    &RSA_PKCS1_2048_8192_SHA256
                } else {
                    &RSA_PSS_2048_8192_SHA256
                };
                RsaPublicKeyComponents {
                    n: modulus,
                    e: exponent,
                }
                .verify(parameters, message, signature)
                .is_ok()
            }
            (Self::P256 { x, y }, SignatureAlgorithm::Es256) => {
                let point = [&[UNCOMPRESSED_POINT][..], x, y].concat();
                UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, &point)
                    .verify(message, signature)
                    .is_ok()
            }
            (Self::Ed25519(key), SignatureAlgorithm::EdDsa) => {
                UnparsedPublicKey::new(&ED25519, key)
                    .verify(message, signature)
                    .is_ok()
            }
            _ => false,
        }
    }

    /// The required members of the key, in the lexicographic order of their names, with their
    /// values: the input of its thumbprint (RFC 7638, section 3.2).
    pub(crate) fn required_members(&self) -> Vec<(&'static str, String)> {
        match self {
            Self::Rsa { modulus, exponent } => vec![
                ("e", base64url::encode(strip_leading_zeros(exponent))),
                ("kty", "RSA".to_owned()),
                ("n", base64url::encode(strip_leading_zeros(modulus))),
            ],
            Self::P256 { x, y } => vec![
                ("crv", "P-256".to_owned()),
                ("kty", "EC".to_owned()),
                ("x", base64url::encode(x)),
                ("y", base64url::encode(y)),
            ],
            Self::Ed25519(key) => vec![
                ("crv", "Ed25519".to_owned()),
                ("kty", "OKP".to_owned()),
                ("x", base64url::encode(key)),
            ],
        }
    }
}

/// `bytes` without the zero bytes they start with (RFC 7518, section 6.3.1).
fn strip_leading_zeros(bytes: &[u8]) -> &[u8] {
    let first = bytes
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(bytes.len());
    &bytes[first..]
}

/// The value of the member `name` of the object `node`, when it has one.
pub(crate) fn member<'node>(node: &'node Node, name: &str) -> Option<&'node Node> {
    match node {
        Node::Object(members) => members
            .iter()
            .find(|(member_name, _)| member_name == name)
            .map(|(_, value)| value),
        _ => None,
    }
}

/// The text of the member `name` of the object `node`, when it has one and it is a string.
pub(crate) fn text_member<'node>(node: &'node Node, name: &str) -> Option<&'node str> {
    match member(node, name)? {
        Node::Text(text) => Some(text),
        _ => None,
    }
}

/// The bytes of the base64url member `name` of the object `node`, when it has one that is not
/// empty.
fn bytes_member(node: &Node, name: &str) -> Option<Vec<u8>> {
    base64url::decode(text_member(node, name)?).filter(|bytes| !bytes.is_empty())
}
