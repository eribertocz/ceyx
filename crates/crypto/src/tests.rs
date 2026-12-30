//! The unit tests of the door Crypto (ENG-4.2, ENG-7.2, SGN-4.2, STO-7.6).
//!
//! The vectors of AES-256-GCM are the test cases 13, 14 and 16 of NIST SP 800-38D.

use ceyx_clock_and_randomness::{Randomness, ScriptedRandomness};
use ceyx_contracts::error::Failure;

mod key_derivation;
mod signature_vectors;
mod signatures;
mod signing_keys;

use crate::{NotOpened, SealingKey, SystemRandomness, open, seal, sha256};

/// The bytes written by the hexadecimal literal `text`.
fn from_hex(text: &str) -> Vec<u8> {
    assert_eq!(
        text.len() % 2,
        0,
        "a hexadecimal literal has an even length"
    );
    (0..text.len())
        .step_by(2)
        .map(|start| u8::from_str_radix(&text[start..start + 2], 16).expect("hexadecimal digits"))
        .collect()
}

fn key_of(text: &str) -> SealingKey {
    let bytes: [u8; 32] = from_hex(text).try_into().expect("32 bytes");
    SealingKey::from_bytes(bytes).expect("an AES-256 key")
}

fn zero_key() -> SealingKey {
    SealingKey::from_bytes([0; 32]).expect("an AES-256 key")
}

const CASE_16_KEY: &str = "feffe9928665731c6d6a8f9467308308feffe9928665731c6d6a8f9467308308";
const CASE_16_NONCE: &str = "cafebabefacedbaddecaf888";
const CASE_16_ASSOCIATED_DATA: &str = "feedfacedeadbeeffeedfacedeadbeefabaddad2";
const CASE_16_PLAINTEXT: &str = "d9313225f88406e5a55909c5aff5269a86a7a9531534f7da2e4c303d8a318a72\
1c3c0c95956809532fcf0e2449a6b525b16aedf5aa0de657ba637b39";
const CASE_16_CIPHERTEXT: &str = "522dc1f099567d07f47f37a32a84427d643a8cdcbfe5c0c97598a2bd2555d1aa\
8cb08e48590dbb3da7b08b1056828838c5f61e6393ba7a0abcc9f662";
const CASE_16_TAG: &str = "76fc6ece0f4e1768cddf8853bb2d551b";

fn case_16_sealed() -> Vec<u8> {
    let randomness = ScriptedRandomness::new(from_hex(CASE_16_NONCE));
    seal(
        &key_of(CASE_16_KEY),
        &randomness,
        &from_hex(CASE_16_ASSOCIATED_DATA),
        &from_hex(CASE_16_PLAINTEXT),
    )
    .expect("sealed")
}

fn case_13_sealed() -> Vec<u8> {
    seal(&zero_key(), &ScriptedRandomness::new(vec![0; 12]), &[], &[]).expect("sealed")
}

#[test]
fn eng_7_2_sha256_of_abc() {
    assert_eq!(
        sha256(b"abc").to_vec(),
        from_hex("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
    );
}

#[test]
fn sgn_4_2_seal_of_the_empty_plaintext_is_the_nonce_and_the_tag() {
    let expected = [vec![0; 12], from_hex("530f8afbc74536b9a963b4f1c4cb738b")].concat();
    assert_eq!(case_13_sealed(), expected);
}

#[test]
fn sgn_4_2_seal_of_sixteen_zero_bytes() {
    let sealed = seal(
        &zero_key(),
        &ScriptedRandomness::new(vec![0; 12]),
        &[],
        &[0; 16],
    )
    .expect("sealed");
    let expected = [
        vec![0; 12],
        from_hex("cea7403d4d606b6e074ec5d3baf39d18"),
        from_hex("d0d1c8a799996bf0265b98b5d48ab919"),
    ]
    .concat();
    assert_eq!(sealed, expected);
}

#[test]
fn sto_7_6_sealed_bytes_are_nonce_ciphertext_and_tag() {
    let expected = [
        from_hex(CASE_16_NONCE),
        from_hex(CASE_16_CIPHERTEXT),
        from_hex(CASE_16_TAG),
    ]
    .concat();
    let sealed = case_16_sealed();
    assert_eq!(sealed, expected);
    assert_eq!(sealed.len(), from_hex(CASE_16_PLAINTEXT).len() + 28);
}

#[test]
fn sgn_4_2_open_gives_the_plaintext_back() {
    let opened = open(
        &key_of(CASE_16_KEY),
        &from_hex(CASE_16_ASSOCIATED_DATA),
        &case_16_sealed(),
    );
    assert_eq!(opened, Ok(from_hex(CASE_16_PLAINTEXT)));
}

#[test]
fn sgn_4_2_any_changed_byte_does_not_open() {
    let key = key_of(CASE_16_KEY);
    let associated_data = from_hex(CASE_16_ASSOCIATED_DATA);
    let sealed = case_16_sealed();
    for position in 0..sealed.len() {
        let mut changed = sealed.clone();
        changed[position] ^= 0x01;
        assert_eq!(
            open(&key, &associated_data, &changed),
            Err(NotOpened),
            "byte {position}"
        );
    }
}

#[test]
fn sgn_4_2_other_associated_data_does_not_open() {
    let mut associated_data = from_hex(CASE_16_ASSOCIATED_DATA);
    if let Some(last) = associated_data.last_mut() {
        *last ^= 0x01;
    }
    assert_eq!(
        open(&key_of(CASE_16_KEY), &associated_data, &case_16_sealed()),
        Err(NotOpened)
    );
}

#[test]
fn sgn_4_2_other_key_does_not_open() {
    let mut key_bytes = from_hex(CASE_16_KEY);
    if let Some(last) = key_bytes.last_mut() {
        *last ^= 0x01;
    }
    let other_key = SealingKey::from_bytes(key_bytes.try_into().expect("32 bytes")).expect("key");
    assert_eq!(
        open(
            &other_key,
            &from_hex(CASE_16_ASSOCIATED_DATA),
            &case_16_sealed()
        ),
        Err(NotOpened)
    );
}

#[test]
fn sto_7_6_shorter_than_28_bytes_does_not_open() {
    let key = zero_key();
    let sealed = case_13_sealed();
    assert_eq!(open(&key, &[], &sealed[..27]), Err(NotOpened));
    assert_eq!(open(&key, &[], &[]), Err(NotOpened));
}

#[test]
fn sto_7_6_exactly_28_bytes_open_to_the_empty_plaintext() {
    let sealed = case_13_sealed();
    assert_eq!(sealed.len(), 28);
    assert_eq!(open(&zero_key(), &[], &sealed), Ok(Vec::new()));
}

#[test]
fn sgn_4_2_seal_fails_with_the_failure_of_the_port() {
    let randomness = ScriptedRandomness::new(vec![7; 11]);
    let failure = seal(&zero_key(), &randomness, b"data", b"plaintext");
    assert_eq!(failure, Err(Failure::internal()));
    assert_eq!(
        failure.err().map(|failure| failure.code_text()),
        Some("CYX_INTERNAL")
    );
}

#[test]
fn sgn_4_2_each_seal_takes_its_own_nonce() {
    let key = zero_key();
    let scripted: Vec<u8> = (1..=24).collect();
    let randomness = ScriptedRandomness::new(scripted.clone());
    let first = seal(&key, &randomness, b"name", b"step").expect("sealed");
    let second = seal(&key, &randomness, b"name", b"step").expect("sealed");
    assert_ne!(first, second);
    assert_eq!(first[..12], scripted[..12]);
    assert_eq!(second[..12], scripted[12..]);
    assert_eq!(open(&key, b"name", &first), Ok(b"step".to_vec()));
    assert_eq!(open(&key, b"name", &second), Ok(b"step".to_vec()));
}

#[test]
fn sgn_4_2_same_key_randomness_and_input_give_the_same_bytes() {
    let key = zero_key();
    let sealed_with_fresh_source = || {
        let randomness = ScriptedRandomness::new((0x10..0x1c).collect());
        seal(&key, &randomness, b"name", b"step").expect("sealed")
    };
    assert_eq!(sealed_with_fresh_source(), sealed_with_fresh_source());
}

#[test]
fn sgn_4_2_the_key_never_shows_its_bytes() {
    assert_eq!(format!("{:?}", key_of(CASE_16_KEY)), "SealingKey(..)");
}

#[test]
fn eng_4_2_system_randomness_gives_different_bytes() {
    let randomness = SystemRandomness;
    let mut first = [0; 32];
    let mut second = [0; 32];
    assert_eq!(randomness.fill(&mut first), Ok(()));
    assert_eq!(randomness.fill(&mut second), Ok(()));
    assert_ne!(first, second);
}

#[test]
fn eng_4_2_seal_with_system_randomness_opens() {
    let key = key_of(CASE_16_KEY);
    let sealed = seal(&key, &SystemRandomness, b"name", b"step").expect("sealed");
    assert_eq!(open(&key, b"name", &sealed), Ok(b"step".to_vec()));
}
