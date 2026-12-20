//! The keys of Ceyx that sign, `keys.signing` (CFG-3.23, SGN-11.1, SGN-11.2): 1 to 4 PKCS #8
//! keys, Ed25519 or P-256, no two with one `kid`, read in the step `secrets`; a private key is
//! never in a finding nor printed (CFG-1.6, ENG-3.10).

use std::path::PathBuf;

use super::{effective, file, read_0_3_0, value};
use crate::tests::version_0_2_0::secrets::{
    ED25519, ELLIPTIC_CURVE, MemorySource, P256, P384, SESSION_KEY, certificate_file, der, pem,
    pkcs8, rsa_key,
};
use crate::{ConfigurationRefusal, KeyPath, Secrets, read_secrets};

/// The file of the first signing key.
const FIRST: &str = "/run/ceyx/signing.pem";

/// An invented Ed25519 key whose private value is 32 bytes `byte`.
fn ed25519(byte: u8) -> Vec<u8> {
    pkcs8(&der(0x06, ED25519), &der(0x04, &[byte; 32]))
}

/// The Ed25519 key of `ed25519(byte)` written in PKCS #8 version 2 (RFC 5958), with its
/// public key: the same key in other bytes.
fn ed25519_with_public_key(byte: u8) -> Vec<u8> {
    let content = [
        der(0x02, &[1]),
        der(0x30, &der(0x06, ED25519)),
        der(0x04, &der(0x04, &[byte; 32])),
        der(0x81, &[0x00; 32]),
    ]
    .concat();
    der(0x30, &content)
}

/// An invented ECDSA key on `curve`, of `length` bytes `byte`.
fn elliptic_curve(curve: &[u8], length: usize, byte: u8) -> Vec<u8> {
    let key = [der(0x02, &[1]), der(0x04, &vec![byte; length])].concat();
    pkcs8(
        &[der(0x06, ELLIPTIC_CURVE), der(0x06, curve)].concat(),
        &der(0x30, &key),
    )
}

/// The PEM of the private key `key`.
fn private_key(key: &[u8]) -> Vec<u8> {
    pem("PRIVATE KEY", key).into_bytes()
}

/// The line of `keys.signing` naming the files of `count` keys, `/run/ceyx/signing-<n>.pem`.
fn signing_line(count: usize) -> String {
    let items: Vec<String> = (0..count)
        .map(|index| format!("{{ file = \"/run/ceyx/signing-{index}.pem\" }}"))
        .collect();
    format!("signing = [{}]", items.join(", "))
}

/// The secrets of the minimal file of 0.3.0 whose `keys.signing` is the files of `keys`, in
/// their order.
fn secrets(keys: &[Vec<u8>]) -> Result<Secrets, ConfigurationRefusal> {
    let line = signing_line(keys.len());
    let configuration = read_0_3_0(&file(&[("keys", &line)])).unwrap();
    let mut source = MemorySource::default();
    source.files.insert(
        PathBuf::from("/run/ceyx/certificate.pem"),
        certificate_file().into_bytes(),
    );
    source.files.insert(
        PathBuf::from("/run/ceyx/key.pem"),
        private_key(&ed25519(0x22)),
    );
    for (index, key) in keys.iter().enumerate() {
        source.files.insert(
            PathBuf::from(format!("/run/ceyx/signing-{index}.pem")),
            key.clone(),
        );
    }
    source
        .variables
        .insert("CEYX_CLIENT_SECRET".to_owned(), "secret".to_owned());
    source
        .variables
        .insert("CEYX_SESSION_KEY".to_owned(), SESSION_KEY.to_owned());
    read_secrets(&configuration, &source)
}

/// The findings of reading the secrets with the signing keys `keys`, as (code, place); every
/// one has `accepted` empty.
fn findings(keys: &[Vec<u8>]) -> Vec<(String, String)> {
    secrets(keys).map_or_else(
        |refusal| {
            refusal
                .findings()
                .iter()
                .map(|finding| {
                    assert!(finding.accepted().is_empty());
                    (
                        finding.code().as_str().to_owned(),
                        finding.place().to_owned(),
                    )
                })
                .collect()
        },
        |_| Vec::new(),
    )
}

/// The places of the findings `CYX_ADM_CONFIG_INVALID` with the signing keys `keys`.
fn places(keys: &[Vec<u8>]) -> Vec<String> {
    findings(keys)
        .into_iter()
        .map(|(code, place)| {
            assert_eq!(code, "CYX_ADM_CONFIG_INVALID");
            place
        })
        .collect()
}

#[test]
fn cfg_3_23_sgn_11_1_an_ed25519_key_and_a_p256_key_sign_in_their_order() {
    let keys = [
        private_key(&ed25519(0x41)),
        private_key(&elliptic_curve(P256, 32, 0x42)),
    ];
    let read = secrets(&keys).unwrap();
    let signing = read.list(&KeyPath::parse("keys.signing").unwrap()).unwrap();
    let exposed: Vec<&[u8]> = signing.iter().map(crate::SecretValue::expose).collect();
    let without_line_end = |key: &[u8]| key.strip_suffix(b"\n").unwrap().to_vec();
    assert_eq!(
        exposed,
        [without_line_end(&keys[0]), without_line_end(&keys[1])]
    );
}

#[test]
fn cfg_3_23_sgn_11_1_test_case_9q_an_rsa_or_a_p384_key_does_not_sign() {
    assert_eq!(places(&[private_key(&rsa_key(2_048))]), ["/keys/signing/0"]);
    assert_eq!(
        places(&[private_key(&elliptic_curve(P384, 48, 0x43))]),
        ["/keys/signing/0"]
    );
    assert_eq!(
        places(&[
            private_key(&ed25519(0x41)),
            private_key(&elliptic_curve(P384, 48, 0x43)),
        ]),
        ["/keys/signing/1"]
    );
}

#[test]
fn cfg_3_23_sgn_11_1_test_case_9q_the_same_key_twice_is_a_finding_at_the_later_item() {
    let key = private_key(&ed25519(0x41));
    assert_eq!(places(&[key.clone(), key.clone()]), ["/keys/signing/1"]);
    assert_eq!(
        places(&[
            key.clone(),
            private_key(&ed25519(0x44)),
            private_key(&ed25519_with_public_key(0x41)),
        ]),
        ["/keys/signing/2"],
        "the kid is of the key, not of its bytes"
    );
    let p256 = private_key(&elliptic_curve(P256, 32, 0x45));
    assert_eq!(places(&[p256.clone(), p256]), ["/keys/signing/1"]);
    assert!(
        places(&[
            private_key(&ed25519(0x46)),
            private_key(&elliptic_curve(P256, 32, 0x46)),
        ])
        .is_empty(),
        "keys of two curves never have one kid"
    );
}

#[test]
fn cfg_3_23_test_case_9q_at_most_four_keys() {
    assert_eq!(
        super::changed(&[("keys", &signing_line(5))]),
        super::one("/keys/signing", &["4"])
    );
    assert_eq!(
        super::changed(&[("keys", "signing = []")]),
        super::one("/keys/signing", &[])
    );
    let four: Vec<Vec<u8>> = (0..4)
        .map(|byte| private_key(&ed25519(0x50 + byte)))
        .collect();
    assert!(places(&four).is_empty());
}

#[test]
fn cfg_3_23_each_key_is_one_private_key_block_of_at_most_64_kib() {
    let key = private_key(&ed25519(0x41));
    assert_eq!(
        places(&[[key.clone(), key.clone()].concat()]),
        ["/keys/signing/0"]
    );
    assert_eq!(
        places(&[pem("EC PRIVATE KEY", &ed25519(0x41)).into_bytes()]),
        ["/keys/signing/0"]
    );
    let read_length = key.len() - 1;
    let mut padded = vec![b'#'; 64 * 1_024 - read_length - 1];
    padded.push(b'\n');
    padded.extend_from_slice(&key);
    assert!(places(&[padded.clone()]).is_empty());
    padded.insert(0, b'#');
    assert_eq!(places(&[padded]), ["/keys/signing/0"]);
    assert_eq!(places(&[b"0123".to_vec()]), ["/keys/signing/0"]);
}

#[test]
fn cfg_3_23_an_unreadable_signing_key_is_unreadable_at_its_item() {
    let line = signing_line(2);
    let configuration = read_0_3_0(&file(&[("keys", &line)])).unwrap();
    let refusal = read_secrets(&configuration, &MemorySource::default()).unwrap_err();
    let signing: Vec<(&str, &str)> = refusal
        .findings()
        .iter()
        .map(|finding| (finding.code().as_str(), finding.place()))
        .filter(|(_, place)| place.starts_with("/keys/signing"))
        .collect();
    assert_eq!(
        signing,
        [
            ("CYX_ADM_SECRET_UNREADABLE", "/keys/signing/0"),
            ("CYX_ADM_SECRET_UNREADABLE", "/keys/signing/1"),
        ]
    );
}

#[test]
fn cfg_3_23_cfg_1_6_eng_3_10_a_signing_key_is_shown_by_its_reference_never_its_value() {
    assert_eq!(
        effective(&[])["keys"]["signing"],
        value(&format!("[{{ file = \"{FIRST}\" }}]"))
    );
    let key = private_key(&ed25519(0x41));
    let read = secrets(std::slice::from_ref(&key)).unwrap();
    let shown = format!("{read:?}");
    let encoded = String::from_utf8(key).unwrap();
    let body = encoded.lines().nth(1).unwrap();
    assert!(!shown.contains(body), "{shown}");
    let refusal = secrets(&[private_key(&ed25519(0x41)), private_key(&ed25519(0x41))]).unwrap_err();
    let shown = format!("{refusal:?}");
    assert!(!shown.contains(body), "{shown}");
}
