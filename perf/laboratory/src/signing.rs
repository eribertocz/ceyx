//! What the laboratory signs, as Accipiter does: receipts (Accipiter RCP-4) and session tickets.
//! The keys are test keys, made from texts everybody can read: no other installation trusts one.

use aws_lc_rs::digest::{SHA256, digest};
use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair};
use serde_json::{Value, json};

/// A test key.
pub(crate) struct Key {
    /// The pair.
    pair: Ed25519KeyPair,
    /// Its identifier: the thumbprint of its public key (RFC 7638).
    pub(crate) identifier: String,
}

impl Key {
    /// The test key made from `text`; nothing when the library refuses.
    pub(crate) fn of(text: &str) -> Option<Self> {
        let seed = digest(&SHA256, text.as_bytes());
        let pair = Ed25519KeyPair::from_seed_unchecked(seed.as_ref()).ok()?;
        let public = json!({"crv": "Ed25519", "kty": "OKP", "x": public_text(&pair)});
        let identifier = base64url(digest(&SHA256, public.to_string().as_bytes()).as_ref());
        Some(Self { pair, identifier })
    }

    /// The members of its public JWK.
    pub(crate) fn public(&self) -> Value {
        json!({
            "alg": "EdDSA",
            "crv": "Ed25519",
            "kid": self.identifier,
            "kty": "OKP",
            "use": "sig",
            "x": public_text(&self.pair),
        })
    }

    /// The JWS of `payload`, in compact form, whose header says `media_type` and that the key
    /// `identifier` signed it.
    pub(crate) fn sign_as(&self, identifier: &str, media_type: &str, payload: &Value) -> String {
        let header = json!({"alg": "EdDSA", "kid": identifier, "typ": media_type});
        // `serde_json` keeps the members in the order of the canonical form (RFC 8785).
        let mut jws = base64url(header.to_string().as_bytes());
        jws.push('.');
        jws.push_str(&base64url(payload.to_string().as_bytes()));
        let signature = self.pair.sign(jws.as_bytes());
        jws.push('.');
        jws.push_str(&base64url(signature.as_ref()));
        jws
    }

    /// The JWS of `payload` signed by the key itself.
    pub(crate) fn sign(&self, media_type: &str, payload: &Value) -> String {
        self.sign_as(&self.identifier, media_type, payload)
    }
}

/// The public key of `pair`, in base64url.
fn public_text(pair: &Ed25519KeyPair) -> String {
    base64url(pair.public_key().as_ref())
}

/// The digits of base64url (RFC 4648, section 5).
const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// `bytes` in base64url without padding.
pub(crate) fn base64url(bytes: &[u8]) -> String {
    // The digits of three bytes, each of six bits.
    let digits = |group: [u8; 3]| {
        let group = u32::from_be_bytes([0, group[0], group[1], group[2]]);
        [18, 12, 6, 0].map(|shift| DIGITS[(group >> shift & 0x3F) as usize])
    };
    let mut text = Vec::with_capacity(bytes.len().div_ceil(3) * 4);
    let (groups, rest) = bytes.as_chunks::<3>();
    for group in groups {
        text.extend_from_slice(&digits(*group));
    }
    if let Some(first) = rest.first() {
        let written = digits([*first, rest.get(1).copied().unwrap_or(0), 0]);
        text.extend(written.into_iter().take(rest.len() + 1));
    }
    // Every digit is ASCII.
    String::from_utf8(text).unwrap_or_default()
}

/// The bytes that `text`, in base64url without padding, writes; nothing when it is not one.
pub(crate) fn from_base64url(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len() * 3 / 4);
    let (mut group, mut bits) = (0_u32, 0_u32);
    for character in text.bytes() {
        let value = DIGITS.iter().position(|digit| *digit == character)?;
        group = group << 6 | u32::try_from(value).ok()?;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push(u8::try_from(group >> bits & 0xFF).ok()?);
        }
    }
    Some(bytes)
}
