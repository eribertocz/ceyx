//! The names of the sealed sequences (STO-2.3, STO-7.6; test cases 38, 38a, 38c, 38d).

use super::{KEY, Ports, keys, session, session_sequence, write_steps};
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{SequenceName, StepNumber};
use crate::session::{
    AttemptState, KeyIdentifier, TokenGeneration, associated_data, claim_sequence, is_sealed,
};
use ceyx_crypto::sha256;

#[test]
fn sto_7_6_test_case_38a_the_session_is_named_by_the_digest_of_its_identifier() {
    assert_eq!(
        session_sequence().as_str(),
        "sessions/630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd"
    );
}

#[test]
fn sto_7_6_test_case_38c_the_attempt_is_named_by_the_digest_of_its_state() {
    let sequence = AttemptState::from_bytes(b"state-example-1".to_vec())
        .sequence()
        .unwrap();
    assert_eq!(
        sequence.as_str(),
        "sign_in_attempts/8f95ce9d8a8c85faab7b75ea5055c33f356652616943c3073162a6036c2615f1"
    );
    let identifier = KeyIdentifier::of(&std::array::from_fn(|index| {
        0x20 + u8::try_from(index).unwrap()
    }));
    let data = associated_data(&sequence, StepNumber::new(2).unwrap(), identifier).unwrap();
    assert_eq!(data.len(), 99);
    assert_eq!(
        super::hexadecimal(&sha256(&data)),
        "27ede2792e0da78acad668801dde0fddc3f4be806d52e45b3ef73332dc163613"
    );
}

#[test]
fn sto_7_2_sto_7_6_test_case_38d_the_claim_is_named_by_the_session_and_its_generation() {
    let sequence = claim_sequence(&session(), TokenGeneration::new(3).unwrap()).unwrap();
    assert_eq!(
        sequence.as_str(),
        "renewal_claims/630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd/3"
    );
    let second = KeyIdentifier::of(&std::array::from_fn(|index| {
        0x40 + u8::try_from(index).unwrap()
    }));
    assert_eq!(super::hexadecimal(&second.bytes()), "a63219ee96588a82");
    let data = associated_data(&sequence, StepNumber::new(2).unwrap(), second).unwrap();
    assert_eq!(data.len(), 99);
    assert_eq!(
        super::hexadecimal(&sha256(&data)),
        "254db62eac589d8db2fa91c01e577117b1f35908b6b07920fca0471526e84bec"
    );
}

#[test]
fn sto_7_2_token_generations_are_1_to_999_999_999_999() {
    assert_eq!(TokenGeneration::FIRST.get(), 1);
    assert_eq!(TokenGeneration::new(0), None);
    assert_eq!(TokenGeneration::new(1_000_000_000_000), None);
    let last = TokenGeneration::new(999_999_999_999).unwrap();
    assert_eq!(last.next(), None);
    assert_eq!(TokenGeneration::FIRST.next(), TokenGeneration::new(2));
}

#[test]
fn sto_7_6_the_sealed_sequences_are_those_of_sessions_attempts_and_claims() {
    for name in [
        session_sequence().as_str().to_owned(),
        "sign_in_attempts/8f95".to_owned(),
        "renewal_claims/630d/3".to_owned(),
    ] {
        assert!(is_sealed(&SequenceName::new(&name).unwrap()));
    }
    for name in [
        "drafts/d_7k2m",
        "registry",
        "feeds/a",
        "activity/digests",
        "sessions",
    ] {
        assert!(!is_sealed(&SequenceName::new(name).unwrap()));
    }
}

#[tokio::test]
async fn sto_7_6_test_case_38_no_object_name_holds_an_identifier_or_a_state() {
    let store = FakeStore::default();
    let keys = keys(&[KEY]);
    let ports = Ports::new(1);
    let steps = ports.steps(&store, &keys);
    write_steps(&steps, &session_sequence(), 2).await;
    let attempt = AttemptState::from_bytes(b"state-example-1".to_vec());
    write_steps(&steps, &attempt.sequence().unwrap(), 1).await;
    let identifier = super::hexadecimal(&std::array::from_fn::<u8, 32, _>(|index| {
        u8::try_from(index).unwrap()
    }));
    for name in store.names() {
        assert!(!name.contains(&identifier));
        assert!(!name.contains("state-example-1"));
    }
    assert_eq!(store.names().len(), 3);
}
