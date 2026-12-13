//! Sealed steps in the check of a store (STO-11.19, STO-11.13, STO-11.14; storage-upkeep test
//! case 34).

use super::{Ports, checked, listed, new_store, repaired, step_object};

/// The session of the test.
const SESSION: &str = "sessions/630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd";

/// The attempt of the test.
const ATTEMPT: &str =
    "sign_in_attempts/8f95ce9d8a8c85faab7b75ea5055c33f356652616943c3073162a6036c2615f1";

/// The claim of the test.
const CLAIM: &str =
    "renewal_claims/630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd/1";

/// `length` bytes of noise.
fn noise(length: usize, seed: u8) -> Vec<u8> {
    (0..length)
        .map(|index| u8::try_from(index % 251).unwrap() ^ seed)
        .collect()
}

/// The store of test case 34: a session of 3 steps whose step 2 is 36 bytes, an attempt whose
/// step 1 is absent and step 2 present, and a claim of one step of 37 bytes of noise.
fn case_34() -> super::memory_store::MemoryStore {
    let store = new_store();
    store.put(&step_object(SESSION, 1), noise(120, 1));
    store.put(&step_object(SESSION, 2), noise(36, 2));
    store.put(&step_object(SESSION, 3), noise(140, 3));
    store.put(&step_object(ATTEMPT, 2), noise(90, 4));
    store.put(&step_object(CLAIM, 1), noise(37, 5));
    store
}

#[tokio::test]
async fn sto_11_19_test_case_34_sealed_steps_are_checked_by_length_and_gaps_only() {
    let store = case_34();
    let (damaged, dropped) = listed(&checked(&store).await);
    assert!(damaged.is_empty());
    assert_eq!(
        dropped,
        vec![
            step_object(SESSION, 2),
            step_object(SESSION, 3),
            step_object(ATTEMPT, 2),
        ]
    );
    assert_eq!(store.take_writes(), (0, Vec::new()));
}

#[tokio::test]
async fn sto_11_19_a_sealed_step_longer_than_5_000_036_bytes_is_damaged() {
    let store = new_store();
    store.put(&step_object(SESSION, 1), noise(5_000_036, 1));
    store.put(&step_object(CLAIM, 1), noise(5_000_037, 2));
    let (_, dropped) = listed(&checked(&store).await);
    assert_eq!(dropped, vec![step_object(CLAIM, 1)]);
}

#[tokio::test]
async fn sto_11_19_repair_deletes_in_a_sealed_sequence_only_from_a_gap_or_a_wrong_length_on() {
    let store = case_34();
    let ports = Ports::new(1);
    let report = checked(&store).await;
    assert_eq!(repaired(&store, &report, &ports).await, Ok(()));
    let (_, deleted) = store.take_writes();
    assert_eq!(
        deleted,
        vec![
            step_object(SESSION, 2),
            step_object(SESSION, 3),
            step_object(ATTEMPT, 2),
        ]
    );
    assert_eq!(
        store.names(),
        vec![step_object(CLAIM, 1), step_object(SESSION, 1)]
    );
}
