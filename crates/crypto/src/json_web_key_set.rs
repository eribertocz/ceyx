//! A JSON Web Key Set of an issuer (RFC 7517, section 5): its signing keys, each found by its
//! `kid` (SGN-3.11).

use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, read_json_object,
};

use crate::json_web_key::{PublicKey, member, text_member};
use crate::signature_algorithm::SignatureAlgorithm;

/// The largest key set read: the 1 MiB of a request to the provider (SGN-2.2).
const LARGEST_KEY_SET: u64 = 1024 * 1024;

/// The deepest key set read.
const DEEPEST_KEY_SET: u32 = 100;

/// One signing key of a set, with its identifier.
#[derive(Clone, Debug, PartialEq, Eq)]
struct IdentifiedKey {
    /// The `kid` of the key.
    identifier: String,
    /// The algorithm the key is for, when its JWK names one in `alg`.
    algorithm: Option<SignatureAlgorithm>,
    /// The public key.
    key: PublicKey,
}

/// The signing keys of a key set: every key that has a `kid`, is of a type Ceyx verifies with
/// (RSA, P-256, Ed25519), is not for encryption (`use`, when present, is `sig`) and names in
/// `alg`, when present, one of the algorithms of [`SignatureAlgorithm`]. Every other key of the
/// set is left out, so that the keys of other types a provider publishes never stop the others.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct JsonWebKeySet {
    /// The signing keys, in the order of the set.
    keys: Vec<IdentifiedKey>,
}

/// The document is not a JSON Web Key Set: not a JSON object of at most 1 MiB, or without a
/// list `keys` of objects. An outcome, not a failure: the caller decides what it means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotAKeySet;

/// The key of a set that `kid` and `algorithm` select.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum KeySelection<'set> {
    /// No signing key, or more than one, has the `kid`.
    Unknown,
    /// The one key with the `kid` is of another type, or for another algorithm.
    DoesNotFit,
    /// The one key with the `kid`, fit for the algorithm.
    Found(&'set PublicKey),
}

impl JsonWebKeySet {
    /// The signing keys of the key set `document`.
    ///
    /// ```
    /// use ceyx_crypto::{JsonWebKeySet, NotAKeySet};
    ///
    /// let nothing_to_verify_with = JsonWebKeySet::read(br#"{"keys":[{"kty":"oct","kid":"1"}]}"#);
    /// assert_eq!(nothing_to_verify_with, Ok(JsonWebKeySet::default()));
    /// assert_eq!(JsonWebKeySet::read(br#"{"keys":"none"}"#), Err(NotAKeySet));
    /// ```
    ///
    /// # Errors
    ///
    /// [`NotAKeySet`] when `document` is not a JSON Web Key Set.
    pub fn read(document: &[u8]) -> Result<Self, NotAKeySet> {
        let bytes = MaxDocumentBytes::new(LARGEST_KEY_SET).ok_or(NotAKeySet)?;
        let depth = MaxDepth::new(DEEPEST_KEY_SET).ok_or(NotAKeySet)?;
        let root =
            read_json_object(document, DocumentLimits { bytes, depth }).map_err(|_| NotAKeySet)?;
        let Some(Node::List(items)) = member(&root, "keys") else {
            return Err(NotAKeySet);
        };
        if !items.iter().all(|item| matches!(item, Node::Object(_))) {
            return Err(NotAKeySet);
        }
        Ok(Self {
            keys: items.iter().filter_map(signing_key).collect(),
        })
    }

    /// The key whose `kid` is `identifier`, for `algorithm`.
    pub(crate) fn select(
        &self,
        identifier: &str,
        algorithm: SignatureAlgorithm,
    ) -> KeySelection<'_> {
        let mut with_identifier = self.keys.iter().filter(|key| key.identifier == identifier);
        let (Some(key), None) = (with_identifier.next(), with_identifier.next()) else {
            return KeySelection::Unknown;
        };
        let algorithm_fits = key.algorithm.is_none_or(|named| named == algorithm);
        if algorithm_fits && key.key.fits(algorithm) {
            KeySelection::Found(&key.key)
        } else {
            KeySelection::DoesNotFit
        }
    }
}

/// The signing key of the JWK `node`, or `None` when the set leaves it out.
fn signing_key(node: &Node) -> Option<IdentifiedKey> {
    let identifier = text_member(node, "kid")?.to_owned();
    if member(node, "use").is_some_and(|usage| *usage != Node::Text("sig".to_owned())) {
        return None;
    }
    let algorithm = match member(node, "alg") {
        None => None,
        Some(Node::Text(name)) => Some(SignatureAlgorithm::from_name(name)?),
        Some(_) => return None,
    };
    Some(IdentifiedKey {
        identifier,
        algorithm,
        key: PublicKey::from_json(node)?,
    })
}
