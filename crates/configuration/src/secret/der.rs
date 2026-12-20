//! The DER (X.690) of a certificate and of a PKCS #8 private key (RFC 5208, RFC 5958), read
//! without cryptography: the form, the algorithm, the curve and the size (CFG-2.14,
//! CFG-3.25). Whether a key is the key of a certificate is checked by Crypto.

/// The tag of an `INTEGER`.
const INTEGER: u8 = 0x02;
/// The tag of an `OCTET STRING`.
const OCTET_STRING: u8 = 0x04;
/// The tag of a `NULL`.
const NULL: u8 = 0x05;
/// The tag of an `OBJECT IDENTIFIER`.
const OBJECT_IDENTIFIER: u8 = 0x06;
/// The tag of a `SEQUENCE`.
const SEQUENCE: u8 = 0x30;
/// The tag of the attributes of a PKCS #8 key, `[0]`.
const ATTRIBUTES: u8 = 0xA0;
/// The tags of the public key of a PKCS #8 key, `[1]`, primitive or constructed.
const PUBLIC_KEY: [u8; 2] = [0x81, 0xA1];
/// The tags of the optional parts of an `ECPrivateKey` (RFC 5915), `[0]` and `[1]`.
const EC_OPTIONAL: [u8; 2] = [0xA0, 0xA1];
/// The identifier `rsaEncryption`, 1.2.840.113549.1.1.1.
const RSA: &[u8] = &[0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x01, 0x01];
/// The identifier `id-ecPublicKey`, 1.2.840.10045.2.1.
const ELLIPTIC_CURVE: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x02, 0x01];
/// The identifier of the curve P-256, 1.2.840.10045.3.1.7.
const P256: &[u8] = &[0x2A, 0x86, 0x48, 0xCE, 0x3D, 0x03, 0x01, 0x07];
/// The identifier of the curve P-384, 1.3.132.0.34.
const P384: &[u8] = &[0x2B, 0x81, 0x04, 0x00, 0x22];
/// The identifier `id-Ed25519`, 1.3.101.112.
const ED25519: &[u8] = &[0x2B, 0x65, 0x70];
/// The length of an Ed25519 private key, in bytes.
const ED25519_LENGTH: usize = 32;

/// The type of a private key, with the size of an RSA key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum KeyType {
    /// RSA, with the bits of its modulus.
    Rsa(u32),
    /// ECDSA on the curve P-256.
    P256,
    /// ECDSA on the curve P-384.
    P384,
    /// Ed25519.
    Ed25519,
}

/// A private key read from PKCS #8: its type and the bytes of its secret, which name the key.
/// It may hold a private key, so it is never printed (ENG-3.10).
pub(super) struct PrivateKey<'bytes> {
    /// The type of the key.
    pub(super) key_type: KeyType,
    /// The secret of the key: the private value of a curve (RFC 5915, RFC 8410), or the
    /// `RSAPrivateKey` of RSA (RFC 8017).
    pub(super) secret: &'bytes [u8],
}

/// Reads the elements of DER one by one.
struct Reader<'bytes>(&'bytes [u8]);

impl<'bytes> Reader<'bytes> {
    /// Whether every byte was read.
    const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The tag of the next element, without reading it.
    fn next_tag(&self) -> Option<u8> {
        self.0.first().copied()
    }

    /// The tag and the content of the next element, with its length in the shortest form;
    /// `None` when the bytes are not one.
    fn element(&mut self) -> Option<(u8, &'bytes [u8])> {
        let (&tag, rest) = self.0.split_first()?;
        let (&first, rest) = rest.split_first()?;
        let (length, rest) = if first < 0x80 {
            (usize::from(first), rest)
        } else {
            long_length(first, rest)?
        };
        if length > rest.len() {
            return None;
        }
        let (content, rest) = rest.split_at(length);
        self.0 = rest;
        Some((tag, content))
    }

    /// The content of the next element, when its tag is `tag`.
    fn take(&mut self, tag: u8) -> Option<&'bytes [u8]> {
        self.element()
            .and_then(|(read, content)| (read == tag).then_some(content))
    }
}

/// The length written in the long form, whose first byte is `first`, and the bytes after it;
/// `None` unless it is the shortest form: of 1 to 4 bytes, without a leading zero, and at
/// least 128.
fn long_length(first: u8, rest: &[u8]) -> Option<(usize, &[u8])> {
    let count = usize::from(first & 0x7F);
    if !(1..=4).contains(&count) || count > rest.len() {
        return None;
    }
    let (digits, rest) = rest.split_at(count);
    if digits.first() == Some(&0) {
        return None;
    }
    let length = digits
        .iter()
        .fold(0_usize, |length, digit| (length << 8) | usize::from(*digit));
    (length >= 0x80).then_some((length, rest))
}

/// Whether `bytes` are exactly one `SEQUENCE`, as the DER of a certificate is.
pub(super) fn is_one_sequence(bytes: &[u8]) -> bool {
    let mut reader = Reader(bytes);
    reader.take(SEQUENCE).is_some() && reader.is_empty()
}

/// The type of the PKCS #8 private key `bytes`, or `None` when they are not one of RSA,
/// P-256, P-384 or Ed25519.
pub(super) fn private_key_type(bytes: &[u8]) -> Option<KeyType> {
    private_key(bytes).map(|key| key.key_type)
}

/// The PKCS #8 private key `bytes`, or `None` when they are not one of RSA, P-256, P-384 or
/// Ed25519.
pub(super) fn private_key(bytes: &[u8]) -> Option<PrivateKey<'_>> {
    let mut outer = Reader(bytes);
    let mut info = Reader(outer.take(SEQUENCE)?);
    if !outer.is_empty() || !matches!(info.take(INTEGER)?, [0 | 1]) {
        return None;
    }
    let mut algorithm = Reader(info.take(SEQUENCE)?);
    let identifier = algorithm.take(OBJECT_IDENTIFIER)?;
    let private_key = info.take(OCTET_STRING)?;
    if info.next_tag() == Some(ATTRIBUTES) {
        info.element()?;
    }
    if info.next_tag().is_some_and(|tag| PUBLIC_KEY.contains(&tag)) {
        info.element()?;
    }
    if !info.is_empty() {
        return None;
    }
    match identifier {
        RSA => rsa_key(&mut algorithm, private_key),
        ELLIPTIC_CURVE => elliptic_curve_key(&mut algorithm, private_key),
        ED25519 if algorithm.is_empty() => ed25519_key(private_key),
        _ => None,
    }
}

/// The RSA key whose parameters are left in `algorithm` and whose `RSAPrivateKey` (RFC 8017)
/// is `private_key`: the parameters are `NULL`, the version 0 and the modulus positive.
fn rsa_key<'bytes>(
    algorithm: &mut Reader<'_>,
    private_key: &'bytes [u8],
) -> Option<PrivateKey<'bytes>> {
    if !algorithm.take(NULL)?.is_empty() || !algorithm.is_empty() {
        return None;
    }
    let mut key = Reader(Reader(private_key).take(SEQUENCE)?);
    if key.take(INTEGER)? != [0] {
        return None;
    }
    positive_bits(key.take(INTEGER)?).map(|bits| PrivateKey {
        key_type: KeyType::Rsa(bits),
        secret: private_key,
    })
}

/// The bits of the positive DER integer `content`, or `None` when it is not positive or not
/// in the shortest form.
fn positive_bits(content: &[u8]) -> Option<u32> {
    let (&first, rest) = content.split_first()?;
    let digits = if first == 0 {
        rest.first().filter(|second| **second >= 0x80)?;
        rest
    } else if first < 0x80 {
        content
    } else {
        return None;
    };
    let (&leading, _) = digits.split_first()?;
    let whole_bytes = u32::try_from(digits.len() - 1).ok()?;
    whole_bytes
        .checked_mul(8)?
        .checked_add(u8::BITS - leading.leading_zeros())
}

/// The key of a curve named in `algorithm`, whose `ECPrivateKey` (RFC 5915) is
/// `private_key`: version 1 and a private key of the length of the curve.
fn elliptic_curve_key<'bytes>(
    algorithm: &mut Reader<'_>,
    private_key: &'bytes [u8],
) -> Option<PrivateKey<'bytes>> {
    let curve = algorithm.take(OBJECT_IDENTIFIER)?;
    let (key_type, length) = match curve {
        P256 => (KeyType::P256, 32),
        P384 => (KeyType::P384, 48),
        _ => return None,
    };
    if !algorithm.is_empty() {
        return None;
    }
    let mut key = Reader(Reader(private_key).take(SEQUENCE)?);
    if key.take(INTEGER)? != [1] {
        return None;
    }
    let secret = key.take(OCTET_STRING)?;
    if secret.len() != length {
        return None;
    }
    while let Some(tag) = key.next_tag() {
        if !EC_OPTIONAL.contains(&tag) {
            return None;
        }
        key.element()?;
    }
    Some(PrivateKey { key_type, secret })
}

/// The Ed25519 key whose `CurvePrivateKey` (RFC 8410) is `private_key`: an `OCTET STRING`
/// of 32 bytes.
fn ed25519_key(private_key: &[u8]) -> Option<PrivateKey<'_>> {
    let mut key = Reader(private_key);
    let secret = key.take(OCTET_STRING)?;
    (secret.len() == ED25519_LENGTH && key.is_empty()).then_some(PrivateKey {
        key_type: KeyType::Ed25519,
        secret,
    })
}
