//! What one storage request is, and with which outcome it counts (REL-4.9): each page of a list
//! and each call of a proof; one operation of a folder; a call left; and which step is a conflict.

use std::sync::Arc;

use ceyx_clock_and_randomness::Clock;

use super::s3_list::{contents, page};
use super::s3_neighbor::{Neighbor, START, Script, found, keys, plain_rig, rig, status};
use super::telemetry::{count, counting, integer, requests};
use super::{TestFolder, name, randomness};
use crate::sequence::WriteOutcome;
use crate::sequence::tests::{Ports, sequence, state};
use crate::store::{FolderUse, LocalFolder, ObjectStore, ReadOutcome, prove_store};

#[tokio::test]
async fn rel_4_9_each_page_of_a_list_is_one_request() {
    let first = format!(
        "<IsTruncated>true</IsTruncated><NextContinuationToken>t</NextContinuationToken>{}",
        contents("site/x/1")
    );
    let second = format!("<IsTruncated>false</IsTruncated>{}", contents("site/x/2"));
    let neighbor = Neighbor::start(vec![found(&page(&first)), found(&page(&second))]).await;
    let rig = plain_rig(&neighbor);
    let clock: Arc<dyn Clock> = Arc::new(rig.clock.clone());
    let (export, destination) = counting(&*rig.store, &clock);
    assert_eq!(rig.store.list("x/").await.unwrap().len(), 2);
    export.stop().await;
    assert_eq!(requests(&destination.last("/v1/metrics"), "list", "ok"), 2);
}

#[tokio::test]
async fn rel_4_9_each_call_of_a_proof_is_one_request_and_404_and_412_are_ok() {
    let date = vec![("date", "Thu, 10 Dec 2026 09:00:00 GMT")];
    let mut neighbor = Neighbor::start(vec![
        status(200),
        status(412),
        Script::EchoFirstPut,
        status(404),
        Script::Answer(404, date, Vec::new()),
    ])
    .await;
    let rig = rig(&neighbor, keys(), vec![0; 64], START);
    let clock: Arc<dyn Clock> = Arc::new(rig.clock.clone());
    let (export, destination) = counting(&*rig.store, &clock);
    prove_store(&*rig.store, &*clock, &*randomness())
        .await
        .unwrap();
    rig.store.check_clock().await.unwrap();
    export.stop().await;
    assert_eq!(neighbor.received().len(), 5);
    let body = destination.last("/v1/metrics");
    assert_eq!(requests(&body, "create", "ok"), 2);
    assert_eq!(requests(&body, "read", "ok"), 3);
    assert_eq!(requests(&body, "create", "unavailable"), 0);
    assert_eq!(requests(&body, "read", "unavailable"), 0);
}

#[tokio::test]
async fn rel_4_9_on_a_folder_a_request_is_one_operation() {
    let folder = TestFolder::new(72);
    let store = LocalFolder::open(folder.path(), randomness(), FolderUse::Command).unwrap();
    let clock: Arc<dyn Clock> = Arc::new(Ports::new(1).clock);
    let (export, destination) = counting(&store, &clock);
    for object in ["a/1", "b/2", "b/3", "b/3"] {
        store.create(&name(object), vec![1]).await.unwrap();
    }
    // Every file of every directory is read out in one operation.
    assert_eq!(store.list("").await.unwrap().len(), 3);
    let absent = store.read(&name("absent"), 16).await.unwrap();
    assert_eq!(absent, ReadOutcome::Absent);
    store.delete(&name("a/1")).await.unwrap();
    export.stop().await;
    let body = destination.last("/v1/metrics");
    let counted = ["create", "list", "read", "delete"].map(|of| requests(&body, of, "ok"));
    assert_eq!(counted, [4, 1, 1, 1]);
}

#[tokio::test]
async fn rel_4_9_a_call_left_before_its_answer_is_cancelled() {
    let mut neighbor = Neighbor::start(vec![Script::Silence]).await;
    let rig = plain_rig(&neighbor);
    let clock: Arc<dyn Clock> = Arc::new(rig.clock.clone());
    let (export, destination) = counting(&*rig.store, &clock);
    let object = name("a");
    tokio::select! {
        biased;
        answer = rig.store.read(&object, 16) => panic!("answered: {answer:?}"),
        _ = neighbor.next_request() => {}
    }
    export.stop().await;
    let body = destination.last("/v1/metrics");
    assert_eq!(requests(&body, "read", "cancelled"), 1);
    assert_eq!(requests(&body, "read", "ok"), 0);
    assert_eq!(requests(&body, "read", "unavailable"), 0);
}

#[tokio::test]
async fn rel_4_9_a_step_this_server_finds_its_own_is_no_conflict_and_that_of_another_is() {
    // The first create is made and its answer lost: the step read back is its own.
    let scripts = vec![
        Script::Close,
        Script::EchoFirstPut,
        status(412),
        Script::EchoFirstPut,
    ];
    let neighbor = Neighbor::start(scripts).await;
    let rig = plain_rig(&neighbor);
    let clock: Arc<dyn Clock> = Arc::new(rig.clock.clone());
    let (export, destination) = counting(&*rig.store, &clock);
    let (one, another) = (Ports::new(1), Ports::new(2));
    let items = sequence("items/a");
    let (one, another) = (one.writer(&*rig.store), another.writer(&*rig.store));
    let own = one.write(&items, None, state("1"));
    assert!(matches!(own.await.unwrap(), WriteOutcome::Written(_)));
    let late = another.write(&items, None, state("2"));
    assert!(matches!(late.await.unwrap(), WriteOutcome::Taken(_)));
    export.stop().await;
    let body = destination.last("/v1/metrics");
    let conflicts = b"ceyx_storage_conflicts_total";
    let place = body
        .windows(conflicts.len())
        .position(|window| window == conflicts)
        .unwrap();
    assert_eq!(count(&body[place..place + 80], &integer(1)), 1);
}
