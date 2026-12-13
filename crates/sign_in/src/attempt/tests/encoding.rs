//! The encodings and the random values of an attempt (SGN-3.1, SGN-3.2).

use ceyx_clock_and_randomness::ScriptedRandomness;

use crate::attempt::SecretText;
use crate::attempt::encoding::{base64, base64url, form, hexadecimal};
use crate::attempt::values::{AttemptValues, challenge_of};

#[test]
fn sgn_1_1_base64_and_base64url_follow_the_vectors_of_rfc_4648() {
    let vectors = [
        ("", "", ""),
        ("f", "Zg==", "Zg"),
        ("fo", "Zm8=", "Zm8"),
        ("foo", "Zm9v", "Zm9v"),
        ("foob", "Zm9vYg==", "Zm9vYg"),
        ("fooba", "Zm9vYmE=", "Zm9vYmE"),
        ("foobar", "Zm9vYmFy", "Zm9vYmFy"),
    ];
    for (bytes, padded, url) in vectors {
        assert_eq!(base64(bytes.as_bytes()), padded);
        assert_eq!(base64url(bytes.as_bytes()), url);
    }
    assert_eq!(base64url(&[0xfb, 0xff]), "-_8");
    assert_eq!(base64(&[0xfb, 0xff]), "+/8=");
}

#[test]
fn sgn_3_1_the_challenge_is_the_s256_of_the_verifier_of_rfc_7636_appendix_b() {
    let verifier = SecretText::new("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk".to_owned());
    assert_eq!(
        challenge_of(&verifier),
        "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    );
}

#[test]
fn sgn_1_1_the_form_encoding_keeps_unreserved_bytes_and_escapes_the_others() {
    assert_eq!(
        form(&[
            ("scope", "openid a:b"),
            ("redirect_uri", "https://x.test/a?b=c&d")
        ]),
        "scope=openid+a%3Ab&redirect_uri=https%3A%2F%2Fx.test%2Fa%3Fb%3Dc%26d"
    );
    assert_eq!(form(&[("a", "-._*~é")]), "a=-._*%7E%C3%A9");
    assert_eq!(hexadecimal(&[0x00, 0x0f, 0xa0, 0xff]), "000fa0ff");
}

#[test]
fn sgn_3_2_each_value_is_256_random_bits_in_base64url() {
    let randomness = ScriptedRandomness::new((0..96).collect());
    let values = AttemptValues::new(&randomness).unwrap();
    let expected = |start: u8| base64url(&(start..start + 32).collect::<Vec<u8>>());
    assert_eq!(values.state.expose(), expected(0));
    assert_eq!(values.nonce.expose(), expected(32));
    assert_eq!(values.verifier.expose(), expected(64));
    assert_eq!(values.verifier.expose().len(), 43);
    assert_eq!(values.challenge(), challenge_of(&values.verifier));
}

#[test]
fn sgn_3_2_values_fail_without_random_bytes() {
    let randomness = ScriptedRandomness::new(vec![0; 40]);
    assert!(AttemptValues::new(&randomness).is_err());
}

#[test]
fn eng_3_10_a_secret_text_is_never_printed() {
    let secret = SecretText::new("token-value".to_owned());
    assert_eq!(format!("{secret:?}"), "SecretText(..)");
}
