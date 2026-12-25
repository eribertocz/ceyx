//! The tests of the keys with which Ceyx signs, their key set and the JWS of what they sign
//! (SGN-11.1, CFG-3.23, CON-15.12, CON-27.3).
//!
//! Sources of the vectors: the Ed25519 key, its thumbprint and its JWS are those of RFC 8037,
//! appendices A.1, A.3 and A.4; the public P-256 key and its JWS are those of RFC 7515,
//! appendix A.3; the RSA key and its thumbprint are the example of RFC 7638, section 3.1. The
//! P-256 private key that signs and the P-384 key are invented.

use ceyx_contracts::document::{Node, canonical_bytes};

use super::signature_vectors::{P256_PKCS8, P256_X, P256_Y, RSA_PKCS8};
use crate::base64url;
use crate::client_key::thumbprint_of;
use crate::json_web_key::{PublicKey, member, text_member};
use crate::{
    JsonWebKeySet, SignatureAlgorithm, SignedContent, SigningKey, public_key_set, sign_compact_jws,
    verify_compact_jws,
};

/// The private key of the test vector 1 of RFC 8032, section 7.1, in hexadecimal digits: that of
/// RFC 8037, appendix A.1.
const ED25519_DIGITS: &str = "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";

/// The public key of the test vector 1 of RFC 8032, section 7.1.
const RFC_8032_PUBLIC: &str = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a";

/// The signature of the empty message of the test vector 1 of RFC 8032, section 7.1.
const RFC_8032_SIGNATURE: &str = "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b";

/// The PKCS #8 document of the private key of RFC 8037, appendix A.1.
const ED25519_PKCS8: &str = "302e020100300506032b6570042204209d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";

/// The `x` of that key, RFC 8037, appendix A.1.
const ED25519_X: &str = "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo";

/// The thumbprint of that key, RFC 8037, appendix A.3.
const ED25519_THUMBPRINT: &str = "kPrK_qmxVWaYVA9wwBF6Iuo3vVzz7TxHCTwXBygrS4k";

/// The JWS of RFC 8037, appendix A.4, signed with that key.
const RFC_8037_JWS: &str = "eyJhbGciOiJFZERTQSJ9.RXhhbXBsZSBvZiBFZDI1NTE5IHNpZ25pbmc.\
hgyY0il_MGCjP0JzlnLWG1PPOt7-09PGcvMg3AIbQR6dWbhijcNR4ki4iylGjg5BhVsPt9g7sVvpAr_MuM0KAg";

/// The `x` of the P-256 key of RFC 7515, appendix A.3.1.
const RFC_7515_X: &str = "f83OJ3D2xF1Bg8vub9tLe1gHMzV76e8Tus9uPHvRVEU";

/// The `y` of that key, RFC 7515, appendix A.3.1.
const RFC_7515_Y: &str = "x_FEzRu9m36HLN_tue659LNpXW6pCyStikYjKIWI5a0";

/// The JWS of RFC 7515, appendix A.3, signed with that key.
const RFC_7515_JWS: &str = "eyJhbGciOiJFUzI1NiJ9.\
eyJpc3MiOiJqb2UiLA0KICJleHAiOjEzMDA4MTkzODAsDQogImh0dHA6Ly9leGFtcGxlLmNvbS9pc19yb290Ijp0cnVlfQ.\
DtEhU3ljbEg8L38VWAfUAqOyKAM6-Xx-F4GawxaepmXFCgfTjDxw5djxLa8ISlSApmWQxfKTUJqPP3-Kg6NU1Q";

/// The modulus of the RSA key of RFC 7638, section 3.1.
const RFC_7638_N: &str = "0vx7agoebGcQSuuPiLJXZptN9nndrQmbXEps2aiAFbWhM78LhWx4cbbfAAtVT86zwu1RK7aPFFxuhDR1L6tSoc_BJECPebWKRXjBZCiFV4n3oknjhMstn64tZ_2W-5JsGY4Hc5n9yBXArwl93lqt7_RN5w6Cf0h4QyQ5v-65YGjQR0_FDW2QvzqY368QQMicAtaSqzs8KJZgnYb9c7d0zgdAZHzu6qMQvRL5hajrn1n91CbOpbISD08qNLyrdkt-bFTWhAI4vMQFh6WeZu0fM4lFd2NcRwr3XPksINHaQ-G_xBniIqbw0Ls1jF44-csFCur-kEgU8awapJzKnqDKgw";

/// The thumbprint of that key, RFC 7638, section 3.1.
const RFC_7638_THUMBPRINT: &str = "NzbLsXh8uDCcd-6MNwXF4W_7noWXFZAfHkxZsRGC9Xs";

/// An invented P-384 key, PKCS #8.
const P384_PKCS8: &str = "3081b6020100301006072a8648ce3d020106052b8104002204819e30819b0201010430e052cb3970ac996b78f2e0c89f1f7c90a17d84b065709ac2b6de5c1a985df36f4bd6556d6a2d78dfd52503b2f1da0b83a16403620004bd3d373f54e3d39def1d883c883e171f98f604abdb8e2e88bc778dd17dea3b9067b2b1e7afeed1e68c6db996dad271ebe95dcb5d7cc5f8fd0f57893e30005912ce60fd535990fc8d2c72bd3fb0937a78df3a929b5a54124df85b233b93b30d16";

/// An invented payload of a day digest.
const PAYLOAD: &[u8] = br#"{"act":"day_closed","chains":[]}"#;

/// The JWS of `PAYLOAD` with the Ed25519 key, `typ` `ceyx-day-digest+jws`: Ed25519 is
/// deterministic (RFC 8032), so this is the JWS on every platform.
const ED25519_DAY_DIGEST_JWS: &str = "eyJhbGciOiJFZERTQSIsImtpZCI6ImtQcktfcW14VldhWVZBOXd3QkY2SXVvM3ZWeno3VHhIQ1R3WEJ5Z3JTNGsiLCJ0eXAiOiJjZXl4LWRheS1kaWdlc3QrandzIn0.\
eyJhY3QiOiJkYXlfY2xvc2VkIiwiY2hhaW5zIjpbXX0.\
eUexu0CK8fTMtn81YRPBUXeJxMMNN99MEjYnygOCI-2Mcyv6O3dO-nNQhphO77ol0urIRhWIv2JJDz_QEk-iDQ";

fn from_hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|start| u8::from_str_radix(&text[start..start + 2], 16).expect("hexadecimal digits"))
        .collect()
}

fn key_of(pkcs8: &str) -> SigningKey {
    SigningKey::from_pkcs8(&from_hex(pkcs8)).expect("a signing key")
}

fn public_key_of(key: &SigningKey) -> PublicKey {
    PublicKey::from_json(&key.public_json_web_key()).expect("a public key")
}

fn text<'node>(node: &'node Node, name: &str) -> &'node str {
    text_member(node, name).expect("a string member")
}

fn header_of(jws: &str) -> Vec<u8> {
    let header = jws.split('.').next().expect("a header");
    base64url::decode(header).expect("base64url")
}

#[test]
fn rel_3_6_test_case_12_the_digits_of_test_vector_1_of_rfc_8032_give_its_public_key() {
    let key = SigningKey::from_hexadecimal(ED25519_DIGITS.as_bytes()).expect("a signing key");
    assert_eq!(key.algorithm(), SignatureAlgorithm::EdDsa);
    let public = base64url::decode(text(&key.public_json_web_key(), "x")).expect("base64url");
    assert_eq!(public, from_hex(RFC_8032_PUBLIC));
    assert_eq!(key.sign(b"").expect("signed"), from_hex(RFC_8032_SIGNATURE));
}

#[test]
fn rel_3_6_the_kid_of_the_digits_is_that_of_the_same_key_in_pkcs8() {
    let key = SigningKey::from_hexadecimal(ED25519_DIGITS.as_bytes()).expect("a signing key");
    assert_eq!(key.key_identifier(), ED25519_THUMBPRINT);
    assert_eq!(
        canonical_bytes(&public_key_set(&[key])),
        canonical_bytes(&public_key_set(&[key_of(ED25519_PKCS8)]))
    );
}

#[test]
fn rel_3_6_only_64_lowercase_hexadecimal_digits_are_a_key() {
    let upper = ED25519_DIGITS.to_uppercase();
    let longer = format!("{ED25519_DIGITS}0");
    let sign = ED25519_DIGITS.replacen("9d", "+d", 1);
    let two_bytes = ED25519_DIGITS.replacen("9d", "é", 1);
    for refused in [
        "",
        &ED25519_DIGITS[..63],
        &upper,
        &longer,
        &sign,
        &two_bytes,
    ] {
        let key = SigningKey::from_hexadecimal(refused.as_bytes());
        assert!(key.is_err(), "{refused}");
    }
}

#[test]
fn rel_3_6_eng_3_10_a_key_of_digits_never_shows_its_private_value() {
    let key = SigningKey::from_hexadecimal(ED25519_DIGITS.as_bytes()).expect("a signing key");
    assert_eq!(
        format!("{key:?}"),
        format!("SigningKey({ED25519_THUMBPRINT:?})")
    );
}

#[test]
fn sgn_11_1_eddsa_signature_of_rfc_8037() {
    let key = key_of(ED25519_PKCS8);
    let (signing_input, signature) = RFC_8037_JWS.rsplit_once('.').expect("three parts");
    assert_eq!(key.algorithm(), SignatureAlgorithm::EdDsa);
    assert_eq!(
        key.sign(signing_input.as_bytes()).expect("signed"),
        base64url::decode(signature).expect("base64url")
    );
}

#[test]
fn sgn_11_1_kid_of_the_ed25519_key_of_rfc_8037() {
    assert_eq!(key_of(ED25519_PKCS8).key_identifier(), ED25519_THUMBPRINT);
}

#[test]
fn sgn_11_1_thumbprint_of_the_example_of_rfc_7638() {
    let key = PublicKey::Rsa {
        modulus: base64url::decode(RFC_7638_N).expect("base64url"),
        exponent: base64url::decode("AQAB").expect("base64url"),
    };
    assert_eq!(thumbprint_of(&key), RFC_7638_THUMBPRINT);
}

#[test]
fn sgn_11_1_es256_jws_of_rfc_7515_verifies() {
    let public = PublicKey::P256 {
        x: base64url::decode(RFC_7515_X).expect("base64url"),
        y: base64url::decode(RFC_7515_Y).expect("base64url"),
    };
    let (signing_input, signature) = RFC_7515_JWS.rsplit_once('.').expect("three parts");
    let signature = base64url::decode(signature).expect("base64url");
    assert!(public.verifies(
        SignatureAlgorithm::Es256,
        signing_input.as_bytes(),
        &signature
    ));
}

#[test]
fn sgn_11_1_es256_signature_verifies_with_the_public_key() {
    let key = key_of(P256_PKCS8);
    let public = public_key_of(&key);
    let (signing_input, _) = RFC_7515_JWS.rsplit_once('.').expect("three parts");
    let signature = key.sign(signing_input.as_bytes()).expect("signed");
    assert_eq!(key.algorithm(), SignatureAlgorithm::Es256);
    assert_eq!(signature.len(), 64);
    assert!(public.verifies(
        SignatureAlgorithm::Es256,
        signing_input.as_bytes(),
        &signature
    ));
}

#[test]
fn sgn_11_1_public_json_web_key_of_ed25519() {
    let key = key_of(ED25519_PKCS8);
    let expected = format!(
        r#"{{"alg":"EdDSA","crv":"Ed25519","kid":"{ED25519_THUMBPRINT}","kty":"OKP","use":"sig","x":"{ED25519_X}"}}"#
    );
    assert_eq!(
        canonical_bytes(&key.public_json_web_key()),
        expected.as_bytes()
    );
}

#[test]
fn sgn_11_1_public_json_web_key_of_p256() {
    let key = key_of(P256_PKCS8);
    let jwk = key.public_json_web_key();
    assert_eq!(text(&jwk, "kty"), "EC");
    assert_eq!(text(&jwk, "crv"), "P-256");
    assert_eq!(text(&jwk, "x"), P256_X);
    assert_eq!(text(&jwk, "y"), P256_Y);
    assert_eq!(text(&jwk, "alg"), "ES256");
    assert_eq!(text(&jwk, "kid"), key.key_identifier());
    assert_eq!(text(&jwk, "use"), "sig");
    assert!(member(&jwk, "d").is_none());
    let Node::Object(members) = jwk else {
        panic!("an object");
    };
    assert_eq!(members.len(), 7);
}

#[test]
fn sgn_11_1_key_set_in_the_order_given() {
    let keys = [key_of(P256_PKCS8), key_of(ED25519_PKCS8)];
    let set = public_key_set(&keys);
    let Some(Node::List(items)) = member(&set, "keys") else {
        panic!("a list keys");
    };
    let identifiers: Vec<&str> = items.iter().map(|item| text(item, "kid")).collect();
    assert_eq!(
        identifiers,
        [keys[0].key_identifier(), keys[1].key_identifier()]
    );
    assert_eq!(
        items,
        &[keys[0].public_json_web_key(), keys[1].public_json_web_key()]
    );
    let Node::Object(members) = set else {
        panic!("an object");
    };
    assert_eq!(members.len(), 1);
}

#[test]
fn sgn_11_1_rsa_and_p384_keys_are_not_signing_keys() {
    assert!(SigningKey::from_pkcs8(&from_hex(RSA_PKCS8)).is_err());
    assert!(SigningKey::from_pkcs8(&from_hex(P384_PKCS8)).is_err());
    assert!(SigningKey::from_pkcs8(b"not a key").is_err());
}

#[test]
fn sgn_11_1_the_same_key_twice_has_one_kid() {
    assert_eq!(
        key_of(ED25519_PKCS8).key_identifier(),
        key_of(ED25519_PKCS8).key_identifier()
    );
    assert_ne!(
        key_of(ED25519_PKCS8).key_identifier(),
        key_of(P256_PKCS8).key_identifier()
    );
}

#[test]
fn sgn_11_1_day_digest_jws_header() {
    let key = key_of(P256_PKCS8);
    let jws = sign_compact_jws(&key, SignedContent::DayDigest, PAYLOAD).expect("signed");
    let expected = format!(
        r#"{{"alg":"ES256","kid":"{}","typ":"ceyx-day-digest+jws"}}"#,
        key.key_identifier()
    );
    assert_eq!(header_of(&jws), expected.as_bytes());
}

#[test]
fn sgn_11_1_eddsa_day_digest_jws_is_the_same_every_time() {
    let key = key_of(ED25519_PKCS8);
    let first = sign_compact_jws(&key, SignedContent::DayDigest, PAYLOAD).expect("signed");
    let second = sign_compact_jws(&key, SignedContent::DayDigest, PAYLOAD).expect("signed");
    assert_eq!(first, second);
    assert_eq!(first, ED25519_DAY_DIGEST_JWS);
}

#[test]
fn sgn_11_1_day_digest_jws_verifies_with_the_published_key_set() {
    let keys = [key_of(P256_PKCS8), key_of(ED25519_PKCS8)];
    let set = JsonWebKeySet::read(&canonical_bytes(&public_key_set(&keys))).expect("a key set");
    let accepted = [SignatureAlgorithm::Es256, SignatureAlgorithm::EdDsa];
    for key in &keys {
        let jws = sign_compact_jws(key, SignedContent::DayDigest, PAYLOAD).expect("signed");
        let verified = verify_compact_jws(&jws, &accepted, &set).expect("verified");
        assert_eq!(verified.algorithm(), key.algorithm());
        assert_eq!(verified.payload(), PAYLOAD);
        assert_eq!(text(verified.header(), "typ"), "ceyx-day-digest+jws");
    }
}

#[test]
fn sgn_11_1_debug_shows_no_private_key() {
    for (pkcs8, private_key) in [
        (
            ED25519_PKCS8,
            "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60",
        ),
        (
            P256_PKCS8,
            "b853f17e4a7d08763c17e086efb71e00f2707818592789503e57ffa7bdca6826",
        ),
    ] {
        let key = key_of(pkcs8);
        let shown = format!("{key:?}");
        assert_eq!(shown, format!("SigningKey({:?})", key.key_identifier()));
        assert!(!shown.contains(private_key));
        assert!(!shown.contains(&base64url::encode(&from_hex(private_key))));
    }
}
