//! One renewal at a time (STO-7.2; test cases 35, 38f).

use ceyx_clock_and_randomness::Clock;

use super::{KEY, Ports, keys, object, session, state};
use crate::sequence::tests::fake_store::FakeStore;
use crate::sequence::{Step, StepNumber};
use crate::session::{
    ClaimOutcome, RENEWAL_WAIT, SessionKeys, TokenGeneration, claim_renewal, claim_sequence,
    takes_over,
};

/// The claim of generation 1 of the session by the server `ports`, after `after`.
async fn claim(
    ports: &Ports,
    store: &FakeStore,
    keys: &SessionKeys,
    after: Option<&Step>,
) -> ClaimOutcome {
    let steps = ports.steps(store, keys);
    claim_renewal(
        &steps,
        &session(),
        TokenGeneration::FIRST,
        after,
        state("claim"),
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn sto_7_2_test_case_35_one_renewal_and_another_server_renews_after_30_seconds() {
    let store = FakeStore::default();
    let keys = keys(&[KEY]);
    let (first, second) = (Ports::new(1), Ports::new(2));
    assert!(matches!(
        claim(&first, &store, &keys, None).await,
        ClaimOutcome::Renew(_)
    ));
    let ClaimOutcome::Watch(taken) = claim(&second, &store, &keys, None).await else {
        panic!("two renewals");
    };
    let since = second.clock.monotonic();
    second.wait(29);
    assert!(!takes_over(since, second.clock.monotonic()));
    second.wait(1);
    assert!(takes_over(since, second.clock.monotonic()));
    assert_eq!(RENEWAL_WAIT.as_secs(), 30);
    let ClaimOutcome::Renew(step) = claim(&second, &store, &keys, Some(&taken)).await else {
        panic!("not taken over");
    };
    assert_eq!(step.number(), StepNumber::new(2).unwrap());
    let third = claim(&first, &store, &keys, Some(&taken)).await;
    assert!(matches!(third, ClaimOutcome::Watch(_)));
}

#[tokio::test]
async fn sto_7_2_sto_7_6_test_case_38f_a_claim_step_that_does_not_open_ends_its_session() {
    let store = FakeStore::default();
    let keys = keys(&[KEY]);
    let ports = Ports::new(1);
    let sequence = claim_sequence(&session(), TokenGeneration::FIRST).unwrap();
    store.put(&object(&sequence, 1), vec![0x5a; 37]);
    let outcome = claim_renewal(
        &ports.steps(&store, &keys),
        &session(),
        TokenGeneration::FIRST,
        None,
        state("a"),
    )
    .await
    .unwrap();
    assert_eq!(outcome, ClaimOutcome::NotOpened);
}
