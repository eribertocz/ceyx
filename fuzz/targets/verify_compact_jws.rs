//! `verify_compact_jws` of Crypto: the JWS reader of an ID token (SGN-3.9 to SGN-3.11),
//! against an invented set of one key of each type, accepting every algorithm.
#![no_main]

use ceyx_crypto::{JsonWebKeySet, SignatureAlgorithm, verify_compact_jws};
use libfuzzer_sys::fuzz_target;

/// The keys the tests of Crypto verify with: RSA (`kid` "rsa-1"), P-256 (`kid` "p256-1") and
/// Ed25519 of RFC 8037, appendix A (`kid` "ed-1").
const KEYS: &str = concat!(
    r#"{"keys":[{"kty":"RSA","kid":"rsa-1","n":"umj12kzmyMgOHErdk6Lj1QCXS8n1NQIb5p4-n3LFN9FGKVZ"#,
    r#"_q4RWtLNfr5avO_8nuEjvFmhRj1fJFRpXMsN509DCAB72x6OT6ISQ5Q8G5ACN9w-4sc1eCqpvJSxsIB8hym9CNRR"#,
    r#"z0g9TIrpo3WKxghSA-RyGzss1PigQQCssRR4f5_WRleQQW2b120THE_z-AQPS9eAS0tIJ1Mqmk5McRkKcsYDu2kA"#,
    r#"959aY1hvbZxk1QhMeCmuJDWzIDQyUz-Ax75OLG7LX47fwFXHSWLqPfoXSXHYETwTnpkf-vqQrFGs3poxqkUEwjFd"#,
    r#"Wk38dWgxwfWLd9gSdFv-9ZMbBNEc1dQ","e":"AQAB"},{"kty":"EC","crv":"P-256","kid":"p256-1","x"#,
    r#"":"joqQ7RZFYrYWAcbNCQRbsuFumV0kaaurOuCQ0Ogiqgs","y":"_9nSZ8z02Gz2_hM5BHmqtadVA_2leiTydbs"#,
    r#"MP0XICUY"},{"kty":"OKP","crv":"Ed25519","kid":"ed-1","x":"11qYAYKxCrfVS_7TyWQHOg7hcvPapi"#,
    r#"MlrwIaaPcHURo"}]}"#,
);

/// Every algorithm.
const ALGORITHMS: [SignatureAlgorithm; 4] = [
    SignatureAlgorithm::Rs256,
    SignatureAlgorithm::Ps256,
    SignatureAlgorithm::Es256,
    SignatureAlgorithm::EdDsa,
];

fuzz_target!(|input: &[u8]| {
    let (Ok(token), Ok(keys)) = (
        std::str::from_utf8(input),
        JsonWebKeySet::read(KEYS.as_bytes()),
    ) else {
        return;
    };
    let _ = verify_compact_jws(token, &ALGORITHMS, &keys);
});
