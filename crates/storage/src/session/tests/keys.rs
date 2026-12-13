//! The keys of `keys.sessions` and their replacement (SGN-4.12; test cases 19, 46, 48).

use super::{KEY, Ports, SECOND_KEY, found, hexadecimal, keys, session_sequence, write_steps};
use crate::sequence::StepNumber;
use crate::sequence::tests::fake_store::FakeStore;
use crate::session::{KeyIdentifier, SealedRead, SessionKeys};

#[test]
fn sgn_4_12_test_case_46_the_identifier_of_a_key_is_never_configured() {
    let key: [u8; 32] = std::array::from_fn(|index| 0x20 + u8::try_from(index).unwrap());
    assert_eq!(
        hexadecimal(&KeyIdentifier::of(&key).bytes()),
        "212112aa83f9d24b"
    );
}

#[test]
fn sgn_4_12_a_value_of_another_form_or_no_value_is_a_defect_and_keys_print_no_key() {
    for wrong in [&KEY.to_uppercase(), &KEY[..63], &format!("{KEY} ")] {
        assert!(SessionKeys::from_configured(&[wrong.as_bytes()]).is_err());
    }
    assert!(SessionKeys::from_configured(&[]).is_err());
    let printed = format!("{:?}", keys(&[KEY, SECOND_KEY]));
    assert!(!printed.contains("2021"));
    assert!(!printed.contains("4041"));
}

#[tokio::test]
async fn sgn_4_12_sto_7_6_test_case_48_and_19_the_key_is_replaced_without_stopping() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    let before = keys(&[KEY]);
    let sequence = session_sequence();
    write_steps(&ports.steps(&store, &before), &sequence, 1).await;
    let first = store.take_sent().pop().unwrap();
    assert_eq!(hexadecimal(&first[..8]), "212112aa83f9d24b");

    let replaced = keys(&[SECOND_KEY, KEY]);
    let steps = ports.steps(&store, &replaced);
    let SealedRead::Found(last) = steps.read(&sequence, StepNumber::FIRST).await.unwrap() else {
        panic!("the step sealed before does not open with K");
    };
    let outcome = steps
        .write(&sequence, Some(&last), super::state("renewed"))
        .await;
    assert!(outcome.unwrap().is_ok());
    let second = store.take_sent().pop().unwrap();
    assert_eq!(hexadecimal(&second[..8]), "a63219ee96588a82");
    assert!(found(&steps.end(&sequence, None).await.unwrap()));

    let only_new = keys(&[SECOND_KEY]);
    let steps = ports.steps(&store, &only_new);
    let first_step = steps.read(&sequence, StepNumber::FIRST).await.unwrap();
    assert_eq!(first_step, SealedRead::NotOpened);
    let renewed = steps
        .read(&sequence, StepNumber::new(2).unwrap())
        .await
        .unwrap();
    assert!(found(&renewed));
}

#[tokio::test]
async fn sgn_4_12_a_step_whose_key_is_no_longer_configured_does_not_open() {
    let store = FakeStore::default();
    let ports = Ports::new(1);
    write_steps(&ports.steps(&store, &keys(&[KEY])), &session_sequence(), 1).await;
    let read = ports
        .steps(&store, &keys(&[SECOND_KEY]))
        .read(&session_sequence(), StepNumber::FIRST)
        .await
        .unwrap();
    assert_eq!(read, SealedRead::NotOpened);
}
