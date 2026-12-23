//! The private key with which Ceyx proves itself to the provider (`private_key_jwt`,
//! SGN-2.12): RSA, P-256 or Ed25519.

use std::fmt;

use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{
    ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, Ed25519KeyPair, KeyPair, RSA_PKCS1_SHA256,
    RsaKeyPair,
};
use ceyx_contracts::document::{Node, canonical_bytes};
use ceyx_contracts::error::Failure;

use crate::base64url;
use crate::digest::sha256;
use crate::json_web_key::PublicKey;
use crate::signature_algorithm::SignatureAlgorithm;

/// The key pair of the library, by type.
enum KeyPairOfType {
    /// An RSA key, which signs `RS256`.
    Rsa(RsaKeyPair),
    /// A P-256 key, which signs `ES256`.
    P256(EcdsaKeyPair),
    /// An Ed25519 key, which signs `EdDSA`.
    Ed25519(Ed25519KeyPair),
}

/// A private key of RSA, P-256 or Ed25519, with the JWK thumbprint of its public key. It holds
/// only the library's key: its private bytes cannot be read back, and its `Debug` never shows
/// anything of it (ENG-3.10, SGN-11.3).
pub struct ClientKey {
    /// The key pair.
    pair: KeyPairOfType,
    /// The public key of the pair.
    public: PublicKey,
    /// The JWK thumbprint of the public key (RFC 7638), in base64url.
    thumbprint: String,
}

/// The document is not the PKCS #8 document of an RSA key of 2048 to 8192 bits, a P-256 key or
/// an Ed25519 key. An outcome, not a failure: the caller decides what it means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyNotAccepted;

impl ClientKey {
    /// The key of the PKCS #8 document `document` (RFC 5208 or RFC 5958, DER).
    ///
    /// ```
    /// use ceyx_crypto::{ClientKey, KeyNotAccepted, SignatureAlgorithm};
    ///
    /// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
    /// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
    /// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
    /// # let document = [prefix.as_slice(), seed].concat();
    /// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
    /// let key = ClientKey::from_pkcs8(&document).unwrap();
    /// assert_eq!(key.algorithm(), SignatureAlgorithm::EdDsa);
    /// assert_eq!(ClientKey::from_pkcs8(b"no key").unwrap_err(), KeyNotAccepted);
    /// ```
    ///
    /// # Errors
    ///
    /// [`KeyNotAccepted`] when `document` is not the document of a key of those types.
    pub fn from_pkcs8(document: &[u8]) -> Result<Self, KeyNotAccepted> {
        let pair = RsaKeyPair::from_pkcs8(document)
            .map(KeyPairOfType::Rsa)
            .or_else(|_| {
                EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, document)
                    .map(KeyPairOfType::P256)
            })
            .or_else(|_| {
                Ed25519KeyPair::from_pkcs8_maybe_unchecked(document).map(KeyPairOfType::Ed25519)
            })
            .map_err(|_| KeyNotAccepted)?;
        Self::of(pair)
    }

    /// The Ed25519 key whose private key is `private_key` (RFC 8032, 5.1.5).
    ///
    /// # Errors
    ///
    /// [`KeyNotAccepted`] when the library does not accept it.
    pub(crate) fn from_ed25519(private_key: &[u8; 32]) -> Result<Self, KeyNotAccepted> {
        let pair = Ed25519KeyPair::from_seed_unchecked(private_key).map_err(|_| KeyNotAccepted)?;
        Self::of(KeyPairOfType::Ed25519(pair))
    }

    /// The key of `pair`, with its public key and its thumbprint.
    ///
    /// # Errors
    ///
    /// [`KeyNotAccepted`] when the library gives a public key of an unexpected form.
    fn of(pair: KeyPairOfType) -> Result<Self, KeyNotAccepted> {
        let public = public_key_of(&pair).ok_or(KeyNotAccepted)?;
        let thumbprint = thumbprint_of(&public);
        Ok(Self {
            pair,
            public,
            thumbprint,
        })
    }

    /// The algorithm the key signs with: `RS256`, `ES256` or `EdDSA` (SGN-2.12).
    ///
    /// ```
    /// use ceyx_crypto::{ClientKey, SignatureAlgorithm};
    ///
    /// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
    /// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
    /// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
    /// # let document = [prefix.as_slice(), seed].concat();
    /// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
    /// let key = ClientKey::from_pkcs8(&document).unwrap();
    /// assert_eq!(key.algorithm(), SignatureAlgorithm::EdDsa);
    /// ```
    #[must_use]
    pub const fn algorithm(&self) -> SignatureAlgorithm {
        match self.pair {
            KeyPairOfType::Rsa(_) => SignatureAlgorithm::Rs256,
            KeyPairOfType::P256(_) => SignatureAlgorithm::Es256,
            KeyPairOfType::Ed25519(_) => SignatureAlgorithm::EdDsa,
        }
    }

    /// The JWK thumbprint of the public key (RFC 7638), with SHA-256, in base64url.
    ///
    /// ```
    /// use ceyx_crypto::ClientKey;
    ///
    /// # let seed = b"\x9d\x61\xb1\x9d\xef\xfd\x5a\x60\xba\x84\x4a\xf4\x92\xec\x2c\xc4\
    /// #     \x44\x49\xc5\x69\x7b\x32\x69\x19\x70\x3b\xac\x03\x1c\xae\x7f\x60";
    /// # let prefix = b"\x30\x2e\x02\x01\x00\x30\x05\x06\x03\x2b\x65\x70\x04\x22\x04\x20";
    /// # let document = [prefix.as_slice(), seed].concat();
    /// // `document` is the PKCS #8 document of the Ed25519 key of RFC 8037, appendix A.1.
    /// let key = ClientKey::from_pkcs8(&document).unwrap();
    /// // The thumbprint of RFC 8037, appendix A.3.
    /// assert_eq!(key.thumbprint(), "kPrK_qmxVWaYVA9wwBF6Iuo3vVzz7TxHCTwXBygrS4k");
    /// ```
    #[must_use]
    pub fn thumbprint(&self) -> &str {
        &self.thumbprint
    }

    /// The public key of the pair.
    pub(crate) const fn public_key(&self) -> &PublicKey {
        &self.public
    }

    /// The signature of `message` with the key, under [`ClientKey::algorithm`]; for `ES256`,
    /// `r` then `s`, 32 bytes each (RFC 7518, section 3.4).
    ///
    /// # Errors
    ///
    /// [`Failure::internal`] when the library fails.
    pub(crate) fn sign(&self, message: &[u8]) -> Result<Vec<u8>, Failure> {
        let randomness = SystemRandom::new();
        match &self.pair {
            KeyPairOfType::Rsa(pair) => {
                let mut signature = vec![0; pair.public_modulus_len()];
                pair.sign(&RSA_PKCS1_SHA256, &randomness, message, &mut signature)
                    .ok()
                    .ok_or_else(Failure::internal)?;
                Ok(signature)
            }
            KeyPairOfType::P256(pair) => pair
                .sign(&randomness, message)
                .map(|signature| signature.as_ref().to_vec())
                .ok()
                .ok_or_else(Failure::internal),
            KeyPairOfType::Ed25519(pair) => Ok(pair.sign(message).as_ref().to_vec()),
        }
    }
}

impl fmt::Debug for ClientKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ClientKey(..)")
    }
}

/// The public key of `pair`, or `None` when the library gives one of an unexpected form.
fn public_key_of(pair: &KeyPairOfType) -> Option<PublicKey> {
    match pair {
        KeyPairOfType::Rsa(pair) => {
            let public = pair.public_key();
            Some(PublicKey::Rsa {
                modulus: public.modulus().big_endian_without_leading_zero().to_vec(),
                exponent: public.exponent().big_endian_without_leading_zero().to_vec(),
            })
        }
        KeyPairOfType::P256(pair) => {
            let point = pair.public_key();
            let coordinates = point.as_ref().strip_prefix(&[0x04]);
            let (x, y) = coordinates.filter(|both| both.len() == 64)?.split_at(32);
            Some(PublicKey::P256 {
                x: x.to_vec(),
                y: y.to_vec(),
            })
        }
        KeyPairOfType::Ed25519(pair) => {
            Some(PublicKey::Ed25519(pair.public_key().as_ref().to_vec()))
        }
    }
}

/// The JWK thumbprint of `key` (RFC 7638): the SHA-256 of the JSON object of its required
/// members, in the lexicographic order of their names and without white space, in base64url.
/// That object is the canonical form of RFC 8785 (CON-1.5), whose order and escaping are
/// those of RFC 7638 for these names and values.
pub(crate) fn thumbprint_of(key: &PublicKey) -> String {
    let members = key
        .required_members()
        .into_iter()
        .map(|(name, value)| (name.to_owned(), Node::Text(value)))
        .collect();
    base64url::encode(&sha256(&canonical_bytes(&Node::Object(members))))
}
