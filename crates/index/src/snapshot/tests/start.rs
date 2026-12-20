//! A server started from a snapshot or without one (STO-5.5, STO-5.16, CON-54.3, CON-54.4).

use ceyx_storage::sequence::ContentName;

use super::super::{IndexStart, Readiness, SnapshotTaken, Started, take_snapshot};
use super::{content_of, indexed, positions, sessions};
use crate::library::tests::{
    Fresh, NoneCondemned, Person, Ports, done, entry, entry_body, hand, ids, name,
};
use crate::library::{LibraryIndex, TextNameForm};

#[tokio::test]
async fn sto_5_5_con_54_3_a_server_started_from_a_snapshot_has_the_index_of_the_others() {
    let (store, index) = indexed().await;
    let SnapshotTaken::Written(snapshot) =
        take_snapshot(&store, &NoneCondemned, &content_of(&index, positions()))
            .await
            .unwrap()
    else {
        panic!("the snapshot is taken");
    };
    let (start, started) = (IndexStart::new(), LibraryIndex::new());

    let outcome = start
        .start(
            &store,
            &TextNameForm::new().unwrap(),
            &started,
            Some(&snapshot),
        )
        .await
        .unwrap();

    let Started::FromSnapshot(loaded) = outcome else {
        panic!("started from the snapshot");
    };
    assert_eq!(loaded.sessions, sessions());
    assert_eq!(loaded.positions.registry, positions().registry);
    assert_eq!(started.states().unwrap(), index.states().unwrap());
    assert_eq!(
        ids(&started
            .list(&Fresh::default(), &Person::default(), None)
            .unwrap()),
        ids(&index
            .list(&Fresh::default(), &Person::default(), None)
            .unwrap())
    );
    assert_eq!(start.readiness().unwrap(), Readiness::LoadingSnapshot);
    start.loaded().unwrap();
    assert_eq!(start.readiness().unwrap(), Readiness::Ready);
}

#[tokio::test]
async fn sto_5_16_a_server_with_no_snapshot_it_can_verify_builds_the_index_from_storage() {
    let (store, index) = indexed().await;
    let damaged = ContentName::new([7; 32], 0).unwrap();

    for snapshot in [None, Some(&damaged)] {
        let (start, started) = (IndexStart::new(), LibraryIndex::new());
        let outcome = start
            .start(&store, &TextNameForm::new().unwrap(), &started, snapshot)
            .await
            .unwrap();

        assert_eq!(outcome, Started::WithoutSnapshot);
        assert_eq!(start.readiness().unwrap(), Readiness::RebuildingIndex);
        assert_eq!(started.states().unwrap(), index.states().unwrap());
        start.loaded().unwrap();
        assert_eq!(start.readiness().unwrap(), Readiness::Ready);
    }
}

#[tokio::test]
async fn sto_5_5_con_54_4_a_server_started_from_a_snapshot_then_reads_the_feeds_after_it() {
    let (store, index) = indexed().await;
    let SnapshotTaken::Written(snapshot) =
        take_snapshot(&store, &NoneCondemned, &content_of(&index, positions()))
            .await
            .unwrap()
    else {
        panic!("the snapshot is taken");
    };
    let ports = Ports::new();
    let last = ceyx_storage::removal::read_sequence(&store, &name("entries/d_a"))
        .await
        .unwrap();
    let ceyx_storage::removal::SequenceState::Open {
        last: Some(last), ..
    } = last
    else {
        panic!("the entry is open");
    };
    let mut renamed = entry("d_a", "Forecast", "f_sales", &[]);
    renamed.description = Some("Later".to_owned());
    ports
        .state(&store, "entries/d_a", Some(&last), entry_body(&renamed))
        .await;
    ports
        .state(
            &store,
            "entries/d_new",
            None,
            entry_body(&entry("d_new", "New", "f_sales", &[])),
        )
        .await;
    let later = [done("entries/d_a", 3), done("entries/d_new", 1)];
    hand(&index, &store, &later).await;
    let started = LibraryIndex::new();
    IndexStart::new()
        .start(
            &store,
            &TextNameForm::new().unwrap(),
            &started,
            Some(&snapshot),
        )
        .await
        .unwrap();

    hand(&started, &store, &later).await;

    assert_eq!(started.states().unwrap(), index.states().unwrap());
}

#[tokio::test]
async fn sto_5_16_a_store_that_cannot_be_reached_is_no_reason_to_rebuild() {
    let (store, index) = indexed().await;
    let SnapshotTaken::Written(snapshot) =
        take_snapshot(&store, &NoneCondemned, &content_of(&index, positions()))
            .await
            .unwrap()
    else {
        panic!("the snapshot is taken");
    };
    store.fail(true);

    let failure = IndexStart::new()
        .start(
            &store,
            &TextNameForm::new().unwrap(),
            &LibraryIndex::new(),
            Some(&snapshot),
        )
        .await
        .unwrap_err();

    assert!(crate::library::tests::has_code(
        &failure,
        "CYX_STO_UNAVAILABLE"
    ));
}

#[tokio::test]
async fn con_54_3_a_sequence_the_index_does_not_hold_is_left_to_its_owner() {
    let (store, index) = indexed().await;
    let mut content = content_of(&index, positions());
    let mut unknown = content.sequences[0].clone();
    unknown.sequence = name("drafts/d_a");
    let mut attempt = content.sequences[0].clone();
    attempt.sequence = name("sign_in_attempts/00");
    attempt.body = None;
    content.sequences.extend([unknown, attempt]);
    let SnapshotTaken::Written(snapshot) = take_snapshot(&store, &NoneCondemned, &content)
        .await
        .unwrap()
    else {
        panic!("the snapshot is taken");
    };
    let started = LibraryIndex::new();

    let loaded =
        super::super::load_snapshot(&store, &TextNameForm::new().unwrap(), &started, &snapshot)
            .await
            .unwrap();

    assert_eq!(loaded.sessions, sessions());
    assert_eq!(started.states().unwrap(), index.states().unwrap());
}
