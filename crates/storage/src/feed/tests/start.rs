//! Starting a feed: a new identity, registered before the server serves (STO-2.3, STO-5.1,
//! STO-5.9, CON-40.1).

use ceyx_contracts::generated::StepKind;

use super::{Ports, TestStore, feed_of, sequence, start, steps_of};
use crate::feed::read_registry_step;

#[tokio::test]
async fn sto_5_9_two_writers_register_in_steps_1_and_2_the_second_after_a_taken_step() {
    let store = TestStore::default();
    let (first_ports, second_ports) = (Ports::new(1), Ports::new(2));
    let first = start(&store, &first_ports).await;
    store.read_registry_late();
    let second = start(&store, &second_ports).await;
    let registry = steps_of(&store.inner, &sequence("registry")).await;
    let registered: Vec<_> = registry
        .iter()
        .map(|step| read_registry_step(step).unwrap())
        .collect();
    assert_eq!(
        registered,
        [first.identity().clone(), second.identity().clone()]
    );
    assert_ne!(first.identity(), second.identity());
    for step in &registry {
        assert_eq!(step.document().kind, StepKind::Change);
        let body = step.document().body.as_ref().unwrap();
        assert_eq!(body.contract, "ceyx.server_registration");
    }
    let second_sends = store.inner.take_sent();
    assert_eq!(
        second_sends.len(),
        3,
        "step 1 of the first, then step 1 and 2 of the second"
    );
}

#[tokio::test]
async fn sto_5_1_start_writes_nothing_to_the_feed_and_its_identity_is_a_new_uuid() {
    let store = TestStore::default();
    let ports = Ports::new(3);
    let writer = start(&store, &ports).await;
    assert!(
        steps_of(&store.inner, &feed_of(writer.identity()))
            .await
            .is_empty()
    );
    assert!(
        store
            .inner
            .names()
            .iter()
            .all(|name| name.starts_with("registry/"))
    );
    let other = Ports::new(4);
    assert_ne!(start(&store, &other).await.identity(), writer.identity());
}

#[tokio::test]
async fn sto_2_3_the_sequences_are_registry_and_feeds_of_the_identity() {
    let store = TestStore::default();
    let ports = Ports::new(5);
    let mut writer = start(&store, &ports).await;
    writer.write(super::announcements(2)).await;
    let feed = format!("feeds/{}/", writer.identity().as_str());
    assert!(
        store
            .inner
            .names()
            .iter()
            .all(|name| name.starts_with("registry/") || name.starts_with(&feed))
    );
    assert_eq!(store.inner.names().len(), 2);
}

#[tokio::test]
async fn adm_7_13_sto_5_9_start_as_registers_the_identity_drawn_before() {
    let store = TestStore::default();
    let ports = Ports::new(6);
    let identity =
        ceyx_contracts::generated::Uuid::parse("01938f2a-0000-7000-8000-000000000006").unwrap();
    let writer = crate::feed::FeedWriter::start_as(
        &store,
        &ports.clock,
        &ports.randomness,
        super::version("0.2.0"),
        identity.clone(),
    )
    .await
    .unwrap();
    assert_eq!(writer.identity(), &identity);
    let registry = steps_of(&store.inner, &sequence("registry")).await;
    assert_eq!(registry.len(), 1);
    assert_eq!(read_registry_step(&registry[0]).unwrap(), identity);
    assert_eq!(registry[0].document().server, identity);
    assert!(steps_of(&store.inner, &feed_of(&identity)).await.is_empty());
}

#[tokio::test]
async fn adm_7_13_sto_5_9_start_as_fails_when_the_registry_cannot_be_written() {
    let store = crate::sequence::tests::fake_store::FakeStore::default();
    store.script(&[crate::sequence::tests::fake_store::ScriptedCreate::UnclearWithoutWrite; 8]);
    let ports = Ports::new(7);
    let identity =
        ceyx_contracts::generated::Uuid::parse("01938f2a-0000-7000-8000-000000000007").unwrap();
    let started = crate::feed::FeedWriter::start_as(
        &store,
        &ports.clock,
        &ports.randomness,
        super::version("0.2.0"),
        identity,
    )
    .await;
    assert!(started.is_err());
}
