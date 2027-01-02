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

    /// The header, in base64url, of a JWS of the type `media_type` by this key.
    pub(crate) fn header(&self, media_type: &str) -> String {
        let header = json!({"alg": "EdDSA", "kid": self.identifier, "typ": media_type});
        base64url(header.to_string().as_bytes())
    }

    /// The JWS of `payload`, in compact form, with `header`, one of [`Key::header`].
    pub(crate) fn sign_with(&self, header: &str, payload: &[u8]) -> String {
        let mut jws = String::with_capacity(header.len() + payload.len() * 4 / 3 + 128);
        jws.push_str(header);
        jws.push('.');
        jws.push_str(&base64url(payload));
        let signature = self.pair.sign(jws.as_bytes());
        jws.push('.');
        jws.push_str(&base64url(signature.as_ref()));
        jws
    }

    /// The JWS of `payload` signed by the key itself.
    pub(crate) fn sign(&self, media_type: &str, payload: &Value) -> String {
        // `serde_json` keeps the members in the order of the canonical form (RFC 8785).
        self.sign_with(&self.header(media_type), payload.to_string().as_bytes())
    }
}

/// The public key of `pair`, in base64url.
fn public_text(pair: &Ed25519KeyPair) -> String {
    base64url(pair.public_key().as_ref())
}

/// The digits of base64url (RFC 4648, section 5).
const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// The two digits of each twelve bits, so that three bytes are two reads.
static PAIRS: [[u8; 2]; 4_096] = pairs();

/// The two digits of each twelve bits.
const fn pairs() -> [[u8; 2]; 4_096] {
    let mut pairs = [[0; 2]; 4_096];
    let mut bits = 0;
    while bits < pairs.len() {
        pairs[bits] = [DIGITS[bits >> 6], DIGITS[bits & 0x3F]];
        bits += 1;
    }
    pairs
}

/// `bytes` in base64url without padding.
pub(crate) fn base64url(bytes: &[u8]) -> String {
    let digits = |group: [u8; 3]| {
        let group = u32::from_be_bytes([0, group[0], group[1], group[2]]);
        let first = PAIRS[(group >> 12) as usize];
        let second = PAIRS[(group & 0xFFF) as usize];
        [first[0], first[1], second[0], second[1]]
    };
    let (groups, rest) = bytes.as_chunks::<3>();
    let mut text = vec![0; bytes.len().div_ceil(3) * 4];
    let (written, _) = text.as_chunks_mut::<4>();
    for (group, place) in groups.iter().zip(written.iter_mut()) {
        *place = digits(*group);
    }
    if let (Some(first), Some(last)) = (rest.first(), written.last_mut()) {
        *last = digits([*first, rest.get(1).copied().unwrap_or(0), 0]);
        text.truncate(groups.len() * 4 + rest.len() + 1);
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
