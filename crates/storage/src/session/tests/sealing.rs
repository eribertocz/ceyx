//! Sealed steps, their bytes and their opening (STO-7.6; test cases 38, 38a, 38b, 38e, 38g).

use ceyx_clock_and_randomness::ScriptedRandomness;
use ceyx_contracts::error::{ErrorCode, Failure};

use super::{KEY, Ports, found, hexadecimal, keys, object, session, session_sequence, write_steps};
use crate::sequence::StepNumber;
use crate::sequence::tests::fake_store::{FakeStore, ScriptedCreate};
use crate::session::{KeyIdentifier, SealedRead, associated_data, open_step, seal_step};

/// The object of test case 38b.
const OBJECT_38B: &str =
    "212112aa83f9d24b000102030405060708090a0b272fd2b3ffaa78bff484c91db4657f02d90b";

/// The identifier of the key of 38a.
fn identifier() -> KeyIdentifier {
    KeyIdentifier::of(&std::array::from_fn(|index| {
        0x20 + u8::try_from(index).unwrap()
    }))
}

#[test]
fn sto_7_6_test_case_38a_the_associated_data_of_step_1_of_the_session() {
    let data = associated_data(&session_sequence(), StepNumber::FIRST, identifier()).unwrap();
    assert_eq!(data.len(), 91);
    assert_eq!(
        hexadecimal(&data),
        "004973657373696f6e732f36333064636432393636633433333636393131323534343862626232356234\
         6666343132613439633733326462326338616263316238353831626437313064640000000000000001\
         212112aa83f9d24b"
    );
}

#[test]
fn sto_7_6_test_case_38b_the_object_of_two_bytes_sealed_with_a_known_nonce() {
    let nonce = ScriptedRandomness::new((0..12).collect());
    let sealed = seal_step(
        &keys(&[KEY]),
        &nonce,
        &session_sequence(),
        StepNumber::FIRST,
        b"{}",
    )
    .unwrap();
    assert_eq!(sealed.len(), 38);
    assert_eq!(hexadecimal(&sealed), OBJECT_38B);
    let opened = open_step(
        &keys(&[KEY]),
        &session_sequence(),
        StepNumber::FIRST,
        &sealed,
    );
    assert_eq!(opened.unwrap(), b"{}");
}

#[tokio::test]
async fn sto_7_6_test_case_38b_what_opens_to_an_empty_object_is_a_damaged_step() {
    let store = FakeStore::default();
    let keys = keys(&[KEY]);
    let ports = Ports::new(1);
    let nonce = ScriptedRandomness::new((0..12).collect());
    let sealed = seal_step(&keys, &nonce, &session_sequence(), StepNumber::FIRST, b"{}").unwrap();
    store.put(&object(&session_sequence(), 1), sealed);
    let read = ports
        .steps(&store, &keys)
        .read(&session_sequence(), StepNumber::FIRST)
        .await;
    assert_eq!(read, Err(Failure::new(ErrorCode::STO_CORRUPT)));
}

#[tokio::test]
async fn sto_7_6_test_case_38e_a_step_moved_altered_or_cut_does_not_open() {
    let keys = keys(&[KEY]);
    let ports = Ports::new(1);
    let sealed: Vec<u8> = (0..OBJECT_38B.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&OBJECT_38B[index..index + 2], 16).unwrap())
        .collect();
    let mut first_byte = sealed.clone();
    first_byte[0] ^= 0x01;
    let mut tag_byte = sealed.clone();
    tag_byte[37] ^= 0x01;
    let cut = sealed[..36].to_vec();
    let cases = [
        (2, sealed.clone()),
        (1, first_byte),
        (1, tag_byte),
        (1, cut),
    ];
    for (number, bytes) in cases {
        let store = FakeStore::default();
        store.put(&object(&session_sequence(), number), bytes);
        let read = ports
            .steps(&store, &keys)
            .read(&session_sequence(), StepNumber::new(number).unwrap())
            .await
            .unwrap();
        assert_eq!(read, SealedRead::NotOpened);
    }
}

#[tokio::test]
async fn sto_7_6_test_case_38_a_session_step_copied_under_another_name_does_not_open() {
    let store = FakeStore::default();
    let keys = keys(&[KEY]);
    let ports = Ports::new(1);
    let steps = ports.steps(&store, &keys);
    write_steps(&steps, &session_sequence(), 1).await;
    let bytes = store.take_sent().pop().unwrap();
    let other = crate::session::SessionIdentifier::from_bytes([9; 32])
        .sequence()
        .unwrap();
    store.put(&object(&other, 1), bytes);
    let read = steps.read(&other, StepNumber::FIRST).await.unwrap();
    assert_eq!(read, SealedRead::NotOpened);
    let own = steps
        .read(&session_sequence(), StepNumber::FIRST)
        .await
        .unwrap();
    assert!(found(&own));
}

#[tokio::test]
async fn sto_7_6_a_sealed_step_is_the_identifier_the_nonce_and_the_ciphertext_and_opens_back() {
    let store = FakeStore::default();
    let keys = keys(&[KEY]);
    let ports = Ports::new(1);
    let steps = ports.steps(&store, &keys);
    let written = write_steps(&steps, &session_sequence(), 1).await;
    let stored = store.take_sent().pop().unwrap();
    assert_eq!(hexadecimal(&stored[..8]), "212112aa83f9d24b");
    let plaintext = open_step(&keys, &session_sequence(), StepNumber::FIRST, &stored).unwrap();
    assert_eq!(stored.len(), plaintext.len() + 36);
    assert!(plaintext.starts_with(b"{\"at\":"));
    let read = steps
        .read(&session_sequence(), StepNumber::FIRST)
        .await
        .unwrap();
    assert_eq!(read, SealedRead::Found(written));
    assert_eq!(session().sequence().unwrap(), session_sequence());
}

#[test]
fn sto_7_6_a_step_shorter_than_37_or_longer_than_5_000_036_bytes_does_not_open() {
    let keys = keys(&[KEY]);
    let identifier = [0x21, 0x21, 0x12, 0xaa, 0x83, 0xf9, 0xd2, 0x4b];
    for length in [0, 36, 5_000_037] {
        let mut bytes = vec![0; length];
        let start = 8.min(length);
        bytes[..start].copy_from_slice(&identifier[..start]);
        assert!(open_step(&keys, &session_sequence(), StepNumber::FIRST, &bytes).is_err());
    }
}

#[tokio::test]
async fn sto_7_6_sto_3_8_test_case_38g_a_step_sent_again_after_an_unclear_create_is_the_same_bytes()
{
    let store = FakeStore::default();
    let keys = keys(&[KEY]);
    let ports = Ports::new(1);
    store.script(&[
        ScriptedCreate::UnclearWithoutWrite,
        ScriptedCreate::UnclearWithoutWrite,
    ]);
    let written = write_steps(&ports.steps(&store, &keys), &session_sequence(), 1).await;
    let sent = store.take_sent();
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[0], sent[1]);
    assert_eq!(sent[1], sent[2]);
    assert_eq!(written.number(), StepNumber::FIRST);
    let other = write_steps(&Ports::new(2).steps(&store, &keys), &other_sequence(), 1).await;
    assert_ne!(store.take_sent()[0][8..20], sent[0][8..20]);
    assert_eq!(other.number(), StepNumber::FIRST);
}

/// Another session's sequence.
fn other_sequence() -> crate::sequence::SequenceName {
    crate::session::SessionIdentifier::from_bytes([5; 32])
        .sequence()
        .unwrap()
}
