//! The verification of a JWS in compact form (RFC 7515) with the keys of an issuer
//! (SGN-3.10, SGN-3.11).

use ceyx_contracts::document::{
    DocumentLimits, MaxDepth, MaxDocumentBytes, Node, read_json_object,
};

use crate::base64url;
use crate::json_web_key::{member, text_member};
use crate::json_web_key_set::{JsonWebKeySet, KeySelection};
use crate::signature_algorithm::SignatureAlgorithm;

/// The largest header read: the 16 KiB of a whole token (SGN-3.9).
const LARGEST_HEADER: u64 = 16 * 1024;

/// The deepest header read.
const DEEPEST_HEADER: u32 = 100;

/// Why a JWS was refused. An outcome, not a failure: the caller names the check in its log
/// (SGN-3.6) and decides the code. None of them holds any part of the token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JwsRefusal {
    /// Not three base64url parts joined by `.`, or a header that is not a JSON object whose
    /// `alg` is a string (RFC 7515, section 7.1; the form of SGN-3.9).
    NotCompact,
    /// The header has `crit`: Ceyx understands no extension, so the JWS is not valid
    /// (RFC 7515, section 4.1.11).
    CriticalHeader,
    /// `alg` is not one the caller accepts: `none`, a symmetric algorithm, or an asymmetric one
    /// outside the configuration (SGN-3.10).
    AlgorithmNotAccepted,
    /// The header has no `kid`, or no signing key of the set has it, or more than one has it
    /// (SGN-3.11).
    UnknownKey,
    /// The key with the `kid` is of another type than `alg`, or its JWK names another `alg`
    /// (SGN-3.11).
    KeyDoesNotFit,
    /// The signature is not valid with the key with the `kid` (SGN-3.11).
    SignatureInvalid,
}

/// A JWS whose signature is valid with a key of the issuer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedJws {
    /// The algorithm it was signed with.
    algorithm: SignatureAlgorithm,
    /// Its header.
    header: Node,
    /// Its payload, decoded.
    payload: Vec<u8>,
}

impl VerifiedJws {
    /// The algorithm it was signed with.
    ///
    /// ```
    /// use ceyx_contracts::document::canonical_bytes;
    /// use ceyx_crypto::{
    ///     JsonWebKeySet, SignatureAlgorithm, SignedContent, SigningKey, public_key_set,
    ///     sign_compact_jws, verify_compact_jws,
    /// };
    ///
    /// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
    /// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
    /// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
    /// # let document = [prefix.as_slice(), seed].concat();
    /// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
    /// let key = SigningKey::from_pkcs8(&document).unwrap();
    /// let jws = sign_compact_jws(&key, SignedContent::DayDigest, b"{}").unwrap();
    /// let keys = JsonWebKeySet::read(&canonical_bytes(&public_key_set(&[key]))).unwrap();
    /// let verified = verify_compact_jws(&jws, &[SignatureAlgorithm::EdDsa], &keys).unwrap();
    /// assert_eq!(verified.algorithm(), SignatureAlgorithm::EdDsa);
    /// ```
    #[must_use]
    pub const fn algorithm(&self) -> SignatureAlgorithm {
        self.algorithm
    }

    /// Its header, the JSON object of its first part.
    ///
    /// ```
    /// use ceyx_contracts::document::{Node, canonical_bytes};
    /// use ceyx_crypto::{
    ///     JsonWebKeySet, SignatureAlgorithm, SignedContent, SigningKey, public_key_set,
    ///     sign_compact_jws, verify_compact_jws,
    /// };
    ///
    /// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
    /// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
    /// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
    /// # let document = [prefix.as_slice(), seed].concat();
    /// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
    /// let key = SigningKey::from_pkcs8(&document).unwrap();
    /// let jws = sign_compact_jws(&key, SignedContent::DayDigest, b"{}").unwrap();
    /// let keys = JsonWebKeySet::read(&canonical_bytes(&public_key_set(&[key]))).unwrap();
    /// let verified = verify_compact_jws(&jws, &[SignatureAlgorithm::EdDsa], &keys).unwrap();
    /// let Node::Object(members) = verified.header() else {
    ///     unreachable!("the header of a verified JWS is an object");
    /// };
    /// assert!(members.contains(&("alg".to_owned(), Node::Text("EdDSA".to_owned()))));
    /// ```
    #[must_use]
    pub const fn header(&self) -> &Node {
        &self.header
    }

    /// Its payload, the bytes of its second part.
    ///
    /// ```
    /// use ceyx_contracts::document::canonical_bytes;
    /// use ceyx_crypto::{
    ///     JsonWebKeySet, SignatureAlgorithm, SignedContent, SigningKey, public_key_set,
    ///     sign_compact_jws, verify_compact_jws,
    /// };
    ///
    /// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
    /// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
    /// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
    /// # let document = [prefix.as_slice(), seed].concat();
    /// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
    /// let key = SigningKey::from_pkcs8(&document).unwrap();
    /// let jws = sign_compact_jws(&key, SignedContent::DayDigest, b"{}").unwrap();
    /// let keys = JsonWebKeySet::read(&canonical_bytes(&public_key_set(&[key]))).unwrap();
    /// let verified = verify_compact_jws(&jws, &[SignatureAlgorithm::EdDsa], &keys).unwrap();
    /// assert_eq!(verified.payload(), b"{}");
    /// ```
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }
}

/// Verifies the JWS `token`, in compact form, against the keys `keys` of its issuer, accepting
/// only the algorithms `accepted` (SGN-3.10, SGN-3.11). The checks run in this order: the
/// compact form, `crit`, `alg`, the key found by `kid`, the signature. The signature is
/// checked only with the key of `keys` found by `kid`: a key the header carries (`jwk`, `jku`,
/// `x5u`, `x5c`) is never read (SGN-3.11). The size of the token (SGN-3.9) is the caller's to
/// check before.
///
/// ```
/// use ceyx_contracts::document::canonical_bytes;
/// use ceyx_crypto::{
///     JsonWebKeySet, JwsRefusal, SignatureAlgorithm, SignedContent, SigningKey, public_key_set,
///     sign_compact_jws, verify_compact_jws,
/// };
///
/// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
/// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
/// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
/// # let document = [prefix.as_slice(), seed].concat();
/// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
/// let key = SigningKey::from_pkcs8(&document).unwrap();
/// let jws = sign_compact_jws(&key, SignedContent::DayDigest, b"{}").unwrap();
/// let keys = JsonWebKeySet::read(&canonical_bytes(&public_key_set(&[key]))).unwrap();
/// let verify = |accepted: &[SignatureAlgorithm]| verify_compact_jws(&jws, accepted, &keys);
/// assert_eq!(verify(&[SignatureAlgorithm::EdDsa]).unwrap().payload(), b"{}");
/// assert_eq!(verify(&[SignatureAlgorithm::Es256]), Err(JwsRefusal::AlgorithmNotAccepted));
/// ```
///
/// # Errors
///
/// The first [`JwsRefusal`] that applies.
pub fn verify_compact_jws(
    token: &str,
    accepted: &[SignatureAlgorithm],
    keys: &JsonWebKeySet,
) -> Result<VerifiedJws, JwsRefusal> {
    let mut parts = token.split('.');
    let (Some(header_part), Some(payload_part), Some(signature_part), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(JwsRefusal::NotCompact);
    };
    let header = read_header(header_part)?;
    let payload = base64url::decode(payload_part).ok_or(JwsRefusal::NotCompact)?;
    let signature = base64url::decode(signature_part).ok_or(JwsRefusal::NotCompact)?;
    let algorithm_name = text_member(&header, "alg").ok_or(JwsRefusal::NotCompact)?;
    if member(&header, "crit").is_some() {
        return Err(JwsRefusal::CriticalHeader);
    }
    let algorithm = SignatureAlgorithm::from_name(algorithm_name)
        .filter(|algorithm| accepted.contains(algorithm))
        .ok_or(JwsRefusal::AlgorithmNotAccepted)?;
    let identifier = text_member(&header, "kid").ok_or(JwsRefusal::UnknownKey)?;
    let key = match keys.select(identifier, algorithm) {
        KeySelection::Unknown => return Err(JwsRefusal::UnknownKey),
        KeySelection::DoesNotFit => return Err(JwsRefusal::KeyDoesNotFit),
        KeySelection::Found(key) => key,
    };
    let signing_input = &token[..header_part.len() + 1 + payload_part.len()];
    if !key.verifies(algorithm, signing_input.as_bytes(), &signature) {
        return Err(JwsRefusal::SignatureInvalid);
    }
    Ok(VerifiedJws {
        algorithm,
        header,
        payload,
    })
}

/// The header of the base64url part `part`: a JSON object.
fn read_header(part: &str) -> Result<Node, JwsRefusal> {
    let bytes = MaxDocumentBytes::new(LARGEST_HEADER).ok_or(JwsRefusal::NotCompact)?;
    let depth = MaxDepth::new(DEEPEST_HEADER).ok_or(JwsRefusal::NotCompact)?;
    let decoded = base64url::decode(part).ok_or(JwsRefusal::NotCompact)?;
    read_json_object(&decoded, DocumentLimits { bytes, depth }).map_err(|_| JwsRefusal::NotCompact)
}
