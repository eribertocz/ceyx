//! The tests of JSON Web Keys, the verification of a JWS and the client assertion
//! (SGN-2.12, SGN-3.10, SGN-3.11).

use ceyx_clock_and_randomness::{ManualClock, ScriptedRandomness, WallTime};

use super::signature_vectors::{
    ASSERTION_CLAIMS, ED25519_ASSERTION, EMBEDDED_JWK_TOKEN, ES256_TOKEN, HS256_TOKEN, NONE_TOKEN,
    P256_PKCS8, P256_THUMBPRINT, P256_X, P256_Y, PS256_TOKEN, RS256_TOKEN, RSA_ASSERTION, RSA_E,
    RSA_N, RSA_PKCS8, RSA_THUMBPRINT,
};
use ceyx_contracts::document::Node;

use crate::json_web_key::{PublicKey, member};
use crate::{
    ClientKey, JsonWebKeySet, JwsRefusal, SignatureAlgorithm, client_assertion, verify_compact_jws,
};

/// The four algorithms of SGN-2.3, the default of the configuration.
const ALL: [SignatureAlgorithm; 4] = [
    SignatureAlgorithm::Rs256,
    SignatureAlgorithm::Ps256,
    SignatureAlgorithm::Es256,
    SignatureAlgorithm::EdDsa,
];

/// The payload every test token carries.
const PAYLOAD: &[u8] = br#"{"iss":"https://issuer.example","sub":"person-1"}"#;

/// The x of the Ed25519 key of RFC 8037, appendix A.1.
const ED25519_X: &str = "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo";

/// The thumbprint of that key, RFC 8037, appendix A.3.
const ED25519_THUMBPRINT: &str = "kPrK_qmxVWaYVA9wwBF6Iuo3vVzz7TxHCTwXBygrS4k";

/// The JWS of RFC 8037, appendix A.4, signed with that key.
const RFC_8037_JWS: &str = "eyJhbGciOiJFZERTQSJ9.RXhhbXBsZSBvZiBFZDI1NTE5IHNpZ25pbmc.\
hgyY0il_MGCjP0JzlnLWG1PPOt7-09PGcvMg3AIbQR6dWbhijcNR4ki4iylGjg5BhVsPt9g7sVvpAr_MuM0KAg";

/// The PKCS #8 document of the private key of RFC 8037, appendix A.1.
const ED25519_PKCS8: &str = "302e020100300506032b6570042204209d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60";

fn from_hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|start| u8::from_str_radix(&text[start..start + 2], 16).expect("hexadecimal digits"))
        .collect()
}

fn rsa_jwk(kid: &str, extra: &str) -> String {
    format!(r#"{{"kty":"RSA","kid":"{kid}","n":"{RSA_N}","e":"{RSA_E}"{extra}}}"#)
}

fn p256_jwk(kid: &str) -> String {
    format!(r#"{{"kty":"EC","crv":"P-256","kid":"{kid}","x":"{P256_X}","y":"{P256_Y}"}}"#)
}

fn ed25519_jwk(kid: &str) -> String {
    format!(r#"{{"kty":"OKP","crv":"Ed25519","kid":"{kid}","x":"{ED25519_X}"}}"#)
}

fn key_set(keys: &[String]) -> JsonWebKeySet {
    JsonWebKeySet::read(format!(r#"{{"keys":[{}]}}"#, keys.join(",")).as_bytes())
        .expect("a key set")
}

fn issuer_keys() -> JsonWebKeySet {
    key_set(&[rsa_jwk("rsa-1", ""), p256_jwk("p256-1")])
}

fn refusal(token: &str, accepted: &[SignatureAlgorithm], keys: &JsonWebKeySet) -> JwsRefusal {
    verify_compact_jws(token, accepted, keys).expect_err("refused")
}

#[test]
fn sgn_3_10_names_of_the_four_algorithms_and_no_other() {
    for algorithm in ALL {
        assert_eq!(
            SignatureAlgorithm::from_name(algorithm.name()),
            Some(algorithm)
        );
    }
    assert_eq!(
        ALL.map(SignatureAlgorithm::name),
        ["RS256", "PS256", "ES256", "EdDSA"]
    );
    for name in [
        "none", "None", "HS256", "HS512", "RS384", "ES512", "rs256", "",
    ] {
        assert_eq!(SignatureAlgorithm::from_name(name), None, "{name}");
    }
}

#[test]
fn sgn_3_10_a_token_signed_with_none_is_refused() {
    assert_eq!(
        refusal(NONE_TOKEN, &ALL, &issuer_keys()),
        JwsRefusal::AlgorithmNotAccepted
    );
}

#[test]
fn sgn_3_10_a_token_signed_with_a_symmetric_algorithm_is_refused() {
    assert_eq!(
        refusal(HS256_TOKEN, &ALL, &issuer_keys()),
        JwsRefusal::AlgorithmNotAccepted
    );
}

#[test]
fn sgn_3_10_an_algorithm_the_configuration_does_not_accept_is_refused() {
    let only_es256 = [SignatureAlgorithm::Es256];
    assert_eq!(
        refusal(RS256_TOKEN, &only_es256, &issuer_keys()),
        JwsRefusal::AlgorithmNotAccepted
    );
    assert_eq!(
        refusal(RS256_TOKEN, &[], &issuer_keys()),
        JwsRefusal::AlgorithmNotAccepted
    );
    assert!(verify_compact_jws(ES256_TOKEN, &only_es256, &issuer_keys()).is_ok());
}

#[test]
fn sgn_3_11_rs256_ps256_es256_and_eddsa_are_verified_with_the_key_found_by_kid() {
    for (token, algorithm) in [
        (RS256_TOKEN, SignatureAlgorithm::Rs256),
        (PS256_TOKEN, SignatureAlgorithm::Ps256),
        (ES256_TOKEN, SignatureAlgorithm::Es256),
    ] {
        let verified = verify_compact_jws(token, &ALL, &issuer_keys()).expect("verified");
        assert_eq!(verified.algorithm(), algorithm);
        assert_eq!(verified.payload(), PAYLOAD);
        let named = member(verified.header(), "alg");
        assert_eq!(named, Some(&Node::Text(algorithm.name().to_owned())));
    }
}

#[test]
fn sgn_3_11_eddsa_with_the_key_of_rfc_8037() {
    let keys = key_set(&[ed25519_jwk(ED25519_THUMBPRINT)]);
    let verified = verify_compact_jws(ED25519_ASSERTION, &ALL, &keys).expect("verified");
    assert_eq!(verified.algorithm(), SignatureAlgorithm::EdDsa);
    assert_eq!(
        refusal(RFC_8037_JWS, &ALL, &keys),
        JwsRefusal::UnknownKey,
        "the example of RFC 8037 has no kid, so it finds no key"
    );
    let header = crate::base64url::encode(
        format!(r#"{{"alg":"EdDSA","kid":"{ED25519_THUMBPRINT}"}}"#).as_bytes(),
    );
    let with_kid = format!(
        "{header}{}",
        &RFC_8037_JWS[RFC_8037_JWS.find('.').expect("a dot")..]
    );
    assert_eq!(
        refusal(&with_kid, &ALL, &keys),
        JwsRefusal::SignatureInvalid,
        "the signature covers the header"
    );
}

#[test]
fn sgn_3_11_a_key_carried_in_the_token_is_never_used() {
    assert_eq!(
        refusal(EMBEDDED_JWK_TOKEN, &ALL, &issuer_keys()),
        JwsRefusal::SignatureInvalid
    );
    assert_eq!(
        refusal(EMBEDDED_JWK_TOKEN, &ALL, &key_set(&[])),
        JwsRefusal::UnknownKey
    );
}

#[test]
fn sgn_3_11_an_unknown_or_absent_kid_finds_no_key() {
    let other = key_set(&[rsa_jwk("rsa-2", "")]);
    assert_eq!(refusal(RS256_TOKEN, &ALL, &other), JwsRefusal::UnknownKey);
    let twice = key_set(&[rsa_jwk("rsa-1", ""), rsa_jwk("rsa-1", "")]);
    assert_eq!(refusal(RS256_TOKEN, &ALL, &twice), JwsRefusal::UnknownKey);
}

#[test]
fn sgn_3_11_a_changed_payload_or_signature_is_refused() {
    let parts: Vec<&str> = RS256_TOKEN.split('.').collect();
    let other_payload =
        crate::base64url::encode(br#"{"iss":"https://issuer.example","sub":"person-2"}"#);
    let changed = format!("{}.{other_payload}.{}", parts[0], parts[2]);
    assert_eq!(
        refusal(&changed, &ALL, &issuer_keys()),
        JwsRefusal::SignatureInvalid
    );
    let first = if parts[2].starts_with('A') { 'B' } else { 'A' };
    let other_signature = format!("{}.{}.{first}{}", parts[0], parts[1], &parts[2][1..]);
    assert_eq!(
        refusal(&other_signature, &ALL, &issuer_keys()),
        JwsRefusal::SignatureInvalid
    );
}

#[test]
fn sgn_3_11_a_key_that_does_not_fit_the_algorithm_is_refused() {
    let p256_under_rsa_kid = key_set(&[p256_jwk("rsa-1")]);
    assert_eq!(
        refusal(RS256_TOKEN, &ALL, &p256_under_rsa_kid),
        JwsRefusal::KeyDoesNotFit
    );
    let rs256_only = key_set(&[rsa_jwk("rsa-1", r#","alg":"RS256""#)]);
    assert!(verify_compact_jws(RS256_TOKEN, &ALL, &rs256_only).is_ok());
    assert_eq!(
        refusal(PS256_TOKEN, &ALL, &rs256_only),
        JwsRefusal::KeyDoesNotFit
    );
}

#[test]
fn sgn_3_11_a_key_for_encryption_is_never_used() {
    let encryption = key_set(&[rsa_jwk("rsa-1", r#","use":"enc""#)]);
    assert_eq!(
        refusal(RS256_TOKEN, &ALL, &encryption),
        JwsRefusal::UnknownKey
    );
    let signing = key_set(&[rsa_jwk("rsa-1", r#","use":"sig""#)]);
    assert!(verify_compact_jws(RS256_TOKEN, &ALL, &signing).is_ok());
}

#[test]
fn sgn_3_11_a_key_whose_alg_is_not_a_text_is_left_out_of_the_set() {
    let keys = key_set(&[rsa_jwk("rsa-1", r#","alg":256"#)]);
    assert_eq!(refusal(RS256_TOKEN, &ALL, &keys), JwsRefusal::UnknownKey);
}

#[test]
fn sgn_3_11_keys_of_other_types_and_curves_are_left_out_of_the_set() {
    let keys = key_set(&[
        r#"{"kty":"oct","kid":"rsa-1","k":"c2VjcmV0"}"#.to_owned(),
        format!(r#"{{"kty":"EC","crv":"P-384","kid":"rsa-1","x":"{P256_X}","y":"{P256_Y}"}}"#),
        r#"{"kty":"RSA","kid":"rsa-1","n":"bad=","e":"AQAB"}"#.to_owned(),
        rsa_jwk("rsa-1", ""),
    ]);
    assert!(verify_compact_jws(RS256_TOKEN, &ALL, &keys).is_ok());
}

#[test]
fn sgn_3_11_a_document_that_is_not_a_key_set_is_refused() {
    for document in [
        &b"[]"[..],
        b"{}",
        br#"{"keys":{}}"#,
        br#"{"keys":[1]}"#,
        b"not json",
    ] {
        assert!(JsonWebKeySet::read(document).is_err());
    }
}

#[test]
fn sgn_3_11_a_critical_header_is_refused() {
    let header = crate::base64url::encode(br#"{"alg":"RS256","kid":"rsa-1","crit":["exp"]}"#);
    let rest = &RS256_TOKEN[RS256_TOKEN.find('.').expect("a dot")..];
    assert_eq!(
        refusal(&format!("{header}{rest}"), &ALL, &issuer_keys()),
        JwsRefusal::CriticalHeader
    );
}

#[test]
fn sgn_3_9_a_token_not_in_compact_form_is_refused() {
    let parts: Vec<&str> = RS256_TOKEN.split('.').collect();
    for token in [
        String::new(),
        format!("{}.{}", parts[0], parts[1]),
        format!("{RS256_TOKEN}.{}", parts[2]),
        format!("{}=.{}.{}", parts[0], parts[1], parts[2]),
        format!("{}.{}.{}+", parts[0], parts[1], parts[2]),
        format!(
            "{}.{}.{}",
            crate::base64url::encode(b"[]"),
            parts[1],
            parts[2]
        ),
        format!(
            "{}.{}.{}",
            crate::base64url::encode(b"{\"alg\":1}"),
            parts[1],
            parts[2]
        ),
    ] {
        assert_eq!(
            refusal(&token, &ALL, &issuer_keys()),
            JwsRefusal::NotCompact,
            "{token}"
        );
    }
}

#[test]
fn sgn_3_11_the_base64url_of_the_parts_round_trips_and_is_strict() {
    for length in 0..40_u8 {
        let bytes: Vec<u8> = (0..length).map(|byte| byte.wrapping_mul(37)).collect();
        let text = crate::base64url::encode(&bytes);
        assert!(!text.contains('='));
        assert_eq!(crate::base64url::decode(&text), Some(bytes));
    }
    assert_eq!(crate::base64url::encode(b"\xfb\xff"), "-_8");
    for text in ["A", "AB=", "AB==", "A/", "A+", "AB.", "-_9"] {
        assert_eq!(crate::base64url::decode(text), None, "{text}");
    }
}

fn assertion_clock() -> ManualClock {
    ManualClock::new(WallTime::from_unix_nanoseconds(1_800_000_000_500_000_000))
}

fn jti_randomness() -> ScriptedRandomness {
    ScriptedRandomness::new((0..16).collect())
}

fn assertion_of(key: &ClientKey) -> String {
    client_assertion(
        key,
        "ceyx-client",
        "https://issuer.example/token",
        &assertion_clock(),
        &jti_randomness(),
    )
    .expect("an assertion")
    .as_str()
    .to_owned()
}

#[test]
fn sgn_2_12_the_kid_is_the_rfc_7638_thumbprint_of_the_public_key() {
    let keys = [
        (ED25519_PKCS8, ED25519_THUMBPRINT, SignatureAlgorithm::EdDsa),
        (RSA_PKCS8, RSA_THUMBPRINT, SignatureAlgorithm::Rs256),
        (P256_PKCS8, P256_THUMBPRINT, SignatureAlgorithm::Es256),
    ];
    for (document, thumbprint, algorithm) in keys {
        let key = ClientKey::from_pkcs8(&from_hex(document)).expect("a key");
        assert_eq!(key.thumbprint(), thumbprint);
        assert_eq!(key.algorithm(), algorithm);
    }
}

#[test]
fn sgn_2_12_the_ed25519_and_rsa_assertions_are_exact() {
    let ed25519 = ClientKey::from_pkcs8(&from_hex(ED25519_PKCS8)).expect("a key");
    assert_eq!(assertion_of(&ed25519), ED25519_ASSERTION);
    let rsa = ClientKey::from_pkcs8(&from_hex(RSA_PKCS8)).expect("a key");
    assert_eq!(assertion_of(&rsa), RSA_ASSERTION);
}

#[test]
fn sgn_2_12_the_es256_assertion_has_the_header_the_claims_and_a_valid_signature() {
    let key = ClientKey::from_pkcs8(&from_hex(P256_PKCS8)).expect("a key");
    let assertion = assertion_of(&key);
    let parts: Vec<&str> = assertion.split('.').collect();
    assert_eq!(parts.len(), 3);
    assert_eq!(
        crate::base64url::decode(parts[0]).expect("base64url"),
        format!(r#"{{"alg":"ES256","kid":"{P256_THUMBPRINT}","typ":"JWT"}}"#).into_bytes()
    );
    assert_eq!(parts[1], ASSERTION_CLAIMS);
    let keys = key_set(&[p256_jwk(P256_THUMBPRINT)]);
    let verified = verify_compact_jws(&assertion, &ALL, &keys).expect("verified");
    assert_eq!(verified.algorithm(), SignatureAlgorithm::Es256);
}

#[test]
fn sgn_2_12_each_assertion_is_new() {
    let key = ClientKey::from_pkcs8(&from_hex(ED25519_PKCS8)).expect("a key");
    let randomness = ScriptedRandomness::new((0..32).collect());
    let clock = assertion_clock();
    let endpoint = "https://issuer.example/token";
    let first = client_assertion(&key, "ceyx-client", endpoint, &clock, &randomness).expect("one");
    let second = client_assertion(&key, "ceyx-client", endpoint, &clock, &randomness).expect("two");
    assert_ne!(first.as_str(), second.as_str());
    let claims = crate::base64url::decode(second.as_str().split('.').nth(1).expect("claims"))
        .expect("base64url");
    assert!(
        String::from_utf8(claims)
            .expect("text")
            .contains(r#""jti":"101112131415161718191a1b1c1d1e1f""#)
    );
}

#[test]
fn sgn_2_12_without_random_bytes_there_is_no_assertion() {
    let key = ClientKey::from_pkcs8(&from_hex(ED25519_PKCS8)).expect("a key");
    let few = ScriptedRandomness::new(vec![0; 15]);
    assert!(
        client_assertion(
            &key,
            "ceyx-client",
            "https://issuer.example/token",
            &assertion_clock(),
            &few
        )
        .is_err()
    );
}

#[test]
fn sgn_2_12_a_time_past_the_range_of_iat_gives_no_assertion() {
    let key = ClientKey::from_pkcs8(&from_hex(ED25519_PKCS8)).expect("a key");
    let randomness = ScriptedRandomness::new(vec![0; 32]);
    for seconds in [i128::from(i64::MAX) + 1, i128::from(i64::MAX)] {
        let clock = ManualClock::new(WallTime::from_unix_nanoseconds(seconds * 1_000_000_000));
        let assertion = client_assertion(
            &key,
            "ceyx-client",
            "https://issuer.example/token",
            &clock,
            &randomness,
        );
        assert_eq!(assertion.unwrap_err().code_text(), "CYX_INTERNAL");
    }
}

#[test]
fn sgn_2_12_a_key_or_an_assertion_prints_nothing() {
    let key = ClientKey::from_pkcs8(&from_hex(RSA_PKCS8)).expect("a key");
    let assertion = client_assertion(
        &key,
        "ceyx-client",
        "https://issuer.example/token",
        &assertion_clock(),
        &jti_randomness(),
    )
    .expect("an assertion");
    assert_eq!(format!("{key:?}"), "ClientKey(..)");
    assert_eq!(format!("{assertion:?}"), "ClientAssertion(..)");
}

#[test]
fn sgn_2_12_a_document_that_is_no_accepted_key_is_refused() {
    for document in [&b""[..], b"not a key", &from_hex(ED25519_PKCS8)[..20]] {
        assert!(ClientKey::from_pkcs8(document).is_err());
    }
}

#[test]
fn sgn_3_11_a_key_that_does_not_fit_the_algorithm_never_verifies() {
    let key = PublicKey::Ed25519(vec![0; 32]);
    for algorithm in [SignatureAlgorithm::Rs256, SignatureAlgorithm::Es256] {
        assert!(!key.verifies(algorithm, PAYLOAD, &[0; 64]));
    }
}

#[test]
fn sgn_3_11_a_value_that_is_not_an_object_has_no_member() {
    assert_eq!(member(&Node::Text("kid".to_owned()), "kid"), None);
}
