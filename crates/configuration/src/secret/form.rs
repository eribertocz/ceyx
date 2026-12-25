//! The forms of the secrets of 0.2.0 to 0.4.0, checked in the step `secrets` once each is
//! read (CFG-2.14, CFG-3.23, CFG-3.24, CFG-3.25, REL-3.6, SGN-4.12): the TLS certificate and
//! key, the
//! client key, the keys that protect stored sessions and the keys that sign. A secret that
//! fails its form is a finding `CYX_ADM_CONFIG_INVALID` at its key or item, with `accepted`
//! empty; it never holds the value (CFG-1.2).

use super::der::{KeyType, is_one_sequence, private_key, private_key_type};
use super::pem::blocks;
use crate::finding::{ConfigurationCode, Finding};
use crate::key::KeyPath;

/// The largest TLS certificate or private key file, in bytes: 64 KiB (CFG-2.14, CFG-3.25).
const LARGEST_FILE: usize = 64 * 1_024;
/// The most blocks of a certificate file (CFG-2.14).
const MOST_CERTIFICATES: usize = 10;
/// The label of a certificate block.
const CERTIFICATE: &[u8] = b"CERTIFICATE";
/// The label of a PKCS #8 private key block.
const PRIVATE_KEY: &[u8] = b"PRIVATE KEY";
/// The fewest bits of an RSA key (CFG-2.14, CFG-3.25).
const FEWEST_RSA_BITS: u32 = 2_048;
/// The most bits of an RSA key (CFG-2.14, CFG-3.25).
const MOST_RSA_BITS: u32 = 8_192;
/// The digits of a key written in hexadecimal, of `keys.sessions` (SGN-4.12) or of `keys.signing`
/// (REL-3.6): 32 bytes, two digits each.
const KEY_DIGITS: usize = 64;

/// The secret a key of the registry holds, by the form it must have.
#[derive(Clone, Copy)]
enum Form {
    /// `server.tls_certificate` (CFG-2.14).
    Certificate,
    /// `server.tls_key` (CFG-2.14): RSA, P-256, P-384 or Ed25519.
    TlsKey,
    /// `identity.client_key` (CFG-3.25): RSA, P-256 or Ed25519.
    ClientKey,
}

/// The form the secret of the key `path` must have, if its key has one.
fn form_of(path: &KeyPath) -> Option<Form> {
    match (path.table(), path.key()) {
        ("server", "tls_certificate") => Some(Form::Certificate),
        ("server", "tls_key") => Some(Form::TlsKey),
        ("identity", "client_key") => Some(Form::ClientKey),
        _ => None,
    }
}

/// The finding of the secret of `path` when it does not have the form of its key; `None`
/// when it has it or its key has no form.
pub(super) fn secret_finding(path: &KeyPath, value: &[u8]) -> Option<Finding> {
    let accepted = match form_of(path)? {
        Form::Certificate => is_certificate_chain(value),
        Form::TlsKey => is_private_key(value, |_| true),
        Form::ClientKey => is_client_key(value),
    };
    (!accepted).then(|| invalid(path.pointer()))
}

/// The finding at `place`, the client key of an issuer entry, when `value` does not have the form
/// of CFG-3.25.
pub(super) fn client_key_finding(place: String, value: &[u8]) -> Option<Finding> {
    (!is_client_key(value)).then(|| invalid(place))
}

/// The findings of the items `values` of the list of `path`: when it is `keys.sessions`
/// (SGN-4.12), one at each item that is not 64 lowercase hexadecimal digits and one at each
/// item that repeats an earlier key; when it is `keys.signing` (CFG-3.23), one at each item
/// that is not a signing key and one at each that has the `kid` of an earlier one.
pub(super) fn list_findings(path: &KeyPath, values: &[&[u8]]) -> Vec<Finding> {
    let identities: Vec<Option<KeyIdentity>> = match (path.table(), path.key()) {
        ("keys", "sessions") => values
            .iter()
            .map(|value| key_of_digits(value).map(KeyIdentity::Session))
            .collect(),
        ("keys", "signing") => values.iter().map(|value| signing_key(value)).collect(),
        _ => return Vec::new(),
    };
    let mut findings = Vec::new();
    for (index, identity) in identities.iter().enumerate() {
        let repeated = identity.as_ref().is_some_and(|identity| {
            identities
                .iter()
                .take(index)
                .flatten()
                .any(|earlier| earlier == identity)
        });
        if identity.is_none() || repeated {
            findings.push(invalid(format!("{}/{index}", path.pointer())));
        }
    }
    findings
}

/// What makes two keys of a list one key. It may hold a private key, so it is never printed
/// (ENG-3.10).
#[derive(PartialEq, Eq)]
enum KeyIdentity {
    /// A key of `keys.sessions`, by its bytes (SGN-4.12).
    Session(Vec<u8>),
    /// A key of `keys.signing`, by its curve and its private value. The `kid` is the
    /// thumbprint of the public key (CFG-3.23), and on one curve one private value gives one
    /// public key and two give two, so two keys have one `kid` exactly when they have one
    /// curve and one private value.
    Signing(KeyType, Vec<u8>),
}

/// The identity of `value` when it is a signing key: one private key block of Ed25519 or P-256
/// (CFG-3.23), or the 32 bytes of an Ed25519 private key in hexadecimal (REL-3.6).
fn signing_key(value: &[u8]) -> Option<KeyIdentity> {
    if let Some(key) = key_of_digits(value) {
        return Some(KeyIdentity::Signing(KeyType::Ed25519, key));
    }
    let content = private_key_block(value)?;
    let key = private_key(&content)?;
    matches!(key.key_type, KeyType::Ed25519 | KeyType::P256)
        .then(|| KeyIdentity::Signing(key.key_type, key.secret.to_vec()))
}

/// The 32 bytes `value` writes as 64 lowercase hexadecimal digits, or `None` when it does not.
fn key_of_digits(value: &[u8]) -> Option<Vec<u8>> {
    let digit = |byte: u8| match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    };
    if value.len() != KEY_DIGITS {
        return None;
    }
    value
        .chunks_exact(2)
        .map(|pair| Some(digit(pair[0])? << 4 | digit(pair[1])?))
        .collect()
}

/// Whether `value` is a certificate file: at most 64 KiB, PEM with 1 to 10 certificates.
fn is_certificate_chain(value: &[u8]) -> bool {
    certificates(value, LARGEST_FILE, MOST_CERTIFICATES).is_some()
}

/// The certificates of `value`, each as DER, when it is of at most `largest` bytes, PEM with 1 to
/// `most` blocks, each a `CERTIFICATE` whose content is one DER `SEQUENCE`; `None` otherwise.
pub(super) fn certificates(value: &[u8], largest: usize, most: usize) -> Option<Vec<Vec<u8>>> {
    if value.len() > largest {
        return None;
    }
    let blocks = blocks(value).filter(|blocks| (1..=most).contains(&blocks.len()))?;
    blocks
        .into_iter()
        .map(|block| {
            (block.is_labeled(CERTIFICATE) && is_one_sequence(block.content()))
                .then(|| block.into_content())
        })
        .collect()
}

/// Whether `value` is a client key file: a private key of RSA, P-256 or Ed25519 (CFG-3.25).
fn is_client_key(value: &[u8]) -> bool {
    is_private_key(value, |key_type| key_type != KeyType::P384)
}

/// Whether `value` is a private key file: at most 64 KiB, PEM with exactly one block, a
/// `PRIVATE KEY` (PKCS #8) of RSA of 2 048 to 8 192 bits, P-256, P-384 or Ed25519 whose type
/// `allowed` accepts.
fn is_private_key(value: &[u8], allowed: fn(KeyType) -> bool) -> bool {
    private_key_block(value).is_some_and(|content| {
        private_key_type(&content).is_some_and(|key_type| {
            allowed(key_type)
                && match key_type {
                    KeyType::Rsa(bits) => (FEWEST_RSA_BITS..=MOST_RSA_BITS).contains(&bits),
                    KeyType::P256 | KeyType::P384 | KeyType::Ed25519 => true,
                }
        })
    })
}

/// The bytes of the block of `value` when it is a private key file: at most 64 KiB, PEM with
/// exactly one block, a `PRIVATE KEY`.
fn private_key_block(value: &[u8]) -> Option<Vec<u8>> {
    if value.len() > LARGEST_FILE {
        return None;
    }
    let mut blocks = blocks(value)?;
    match (blocks.pop(), blocks.is_empty()) {
        (Some(block), true) if block.is_labeled(PRIVATE_KEY) => Some(block.into_content()),
        _ => None,
    }
}

/// The finding `CYX_ADM_CONFIG_INVALID` at `place`, with `accepted` empty.
const fn invalid(place: String) -> Finding {
    Finding::new(ConfigurationCode::ConfigInvalid, place, Vec::new())
}
