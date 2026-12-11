//! The read and the delete of the S3 store (STO-4.12) and their retries (PRF-5.4, PRF-5.5,
//! PRF-5.7).

use std::sync::Arc;
use std::time::Duration;

use super::s3_neighbor::{
    Neighbor, Rig, START, found, found_times, keys, next_pause, plain_rig, rig, status, warm,
    yield_a_few_times,
};
use super::{code_and_wait, name};
use crate::store::{ObjectStore, ReadOutcome};

#[tokio::test]
async fn sto_4_12_the_answers_of_a_read() {
    let mut neighbor =
        Neighbor::start(vec![found(&[1, 2, 3]), status(404), found(&[1, 2, 3])]).await;
    let rig = plain_rig(&neighbor);
    let object = name("a/b");
    let first = rig.store.read(&object, 3).await.unwrap();
    assert_eq!(first, ReadOutcome::Found(vec![1, 2, 3]));
    assert_eq!(
        rig.store.read(&object, 3).await.unwrap(),
        ReadOutcome::Absent
    );
    let failure = rig.store.read(&object, 2).await.err().unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_CORRUPT", None));
    let request = neighbor.next_request().await;
    assert_eq!(
        (request.method.as_str(), request.path.as_str()),
        ("GET", "/ceyx/site/a/b")
    );
    assert!(
        request
            .header("authorization")
            .unwrap()
            .contains("SignedHeaders=host;x-amz-content-sha256;x-amz-date,")
    );
}

/// A store on a neighbor scripted with 20 reads found, then `then`, whose randomness gives
/// `random`.
async fn after_twenty(then: Vec<super::s3_neighbor::Script>, random: Vec<u8>) -> (Neighbor, Rig) {
    let mut scripts = found_times(20);
    scripts.extend(then);
    let mut neighbor = Neighbor::start(scripts).await;
    let rig = rig(&neighbor, keys(), random, START);
    warm(&rig, 20).await;
    assert_eq!(neighbor.received().len(), 20);
    (neighbor, rig)
}

/// Runs a read of `a` in its own task.
fn spawn_read(
    rig: &Rig,
) -> tokio::task::JoinHandle<Result<ReadOutcome, ceyx_contracts::error::Failure>> {
    let store = Arc::clone(&rig.store);
    tokio::spawn(async move { store.read(&name("a"), 16).await })
}

/// Checks that the next pause is `expected`, that no request comes before it ends, and lets it
/// end.
async fn pause_of(neighbor: &mut Neighbor, rig: &mut Rig, expected: Duration) {
    assert_eq!(next_pause(rig).await, expected);
    rig.clock
        .advance(expected.checked_sub(Duration::from_millis(1)).unwrap());
    yield_a_few_times().await;
    assert!(neighbor.received().is_empty());
    rig.clock.advance(Duration::from_millis(1));
    neighbor.next_request().await;
}

#[tokio::test]
async fn prf_5_7_a_read_answered_503_is_retried_after_200_then_400_ms() {
    let scripts = vec![status(503), status(503), found(&[1])];
    let (mut neighbor, mut rig) = after_twenty(scripts, vec![0, 0, 0, 0]).await;
    let read = spawn_read(&rig);
    neighbor.next_request().await;
    pause_of(&mut neighbor, &mut rig, Duration::from_millis(200)).await;
    pause_of(&mut neighbor, &mut rig, Duration::from_millis(400)).await;
    assert_eq!(read.await.unwrap().unwrap(), ReadOutcome::Found(vec![1]));
}

#[tokio::test]
async fn prf_5_7_prf_5_5_the_random_part_of_a_pause_comes_from_the_port() {
    let scripts = vec![status(503), status(429), found(&[1])];
    let (mut neighbor, mut rig) = after_twenty(scripts, vec![0xff; 4]).await;
    let read = spawn_read(&rig);
    neighbor.next_request().await;
    pause_of(&mut neighbor, &mut rig, Duration::from_millis(299)).await;
    pause_of(&mut neighbor, &mut rig, Duration::from_millis(599)).await;
    assert_eq!(read.await.unwrap().unwrap(), ReadOutcome::Found(vec![1]));
}

#[tokio::test]
async fn prf_5_7_a_read_is_retried_at_most_two_times() {
    let scripts = vec![status(503), status(503), status(503), found(&[1])];
    let (mut neighbor, mut rig) = after_twenty(scripts, vec![0; 4]).await;
    let read = spawn_read(&rig);
    neighbor.next_request().await;
    pause_of(&mut neighbor, &mut rig, Duration::from_millis(200)).await;
    pause_of(&mut neighbor, &mut rig, Duration::from_millis(400)).await;
    let failure = read.await.unwrap().err().unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    yield_a_few_times().await;
    assert!(neighbor.received().is_empty());
}

#[tokio::test]
async fn prf_5_4_the_first_read_of_a_new_store_is_not_retried() {
    let mut neighbor = Neighbor::start(vec![status(503), found(&[1])]).await;
    let rig = plain_rig(&neighbor);
    let failure = rig.store.read(&name("a"), 16).await.err().unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    yield_a_few_times().await;
    assert_eq!(neighbor.received().len(), 1);
}

#[tokio::test]
async fn sto_4_12_the_answers_of_a_delete() {
    let mut neighbor = Neighbor::start(vec![status(204), status(404)]).await;
    let rig = plain_rig(&neighbor);
    rig.store.delete(&name("a/b")).await.unwrap();
    rig.store.delete(&name("a/b")).await.unwrap();
    let request = neighbor.next_request().await;
    assert_eq!(
        (request.method.as_str(), request.path.as_str()),
        ("DELETE", "/ceyx/site/a/b")
    );
}

#[tokio::test]
async fn sto_4_12_a_delete_answered_500_three_times_is_unavailable() {
    let scripts = vec![status(500), status(500), status(500)];
    let (mut neighbor, mut rig) = after_twenty(scripts, vec![0; 4]).await;
    let store = Arc::clone(&rig.store);
    let delete = tokio::spawn(async move { store.delete(&name("a")).await });
    neighbor.next_request().await;
    pause_of(&mut neighbor, &mut rig, Duration::from_millis(200)).await;
    pause_of(&mut neighbor, &mut rig, Duration::from_millis(400)).await;
    let failure = delete.await.unwrap().err().unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
}

#[tokio::test]
async fn sto_4_12_a_404_with_an_error_body_is_absent_within_64_kib() {
    let error_body = vec![b'x'; 300];
    let too_large = vec![b'x'; 65_537];
    let scripts = vec![
        super::s3_neighbor::Script::Answer(404, Vec::new(), error_body),
        super::s3_neighbor::Script::Answer(404, Vec::new(), too_large),
    ];
    let mut neighbor = Neighbor::start(scripts).await;
    let rig = plain_rig(&neighbor);
    let object = name("a");
    assert_eq!(
        rig.store.read(&object, 16).await.unwrap(),
        ReadOutcome::Absent
    );
    let failure = rig.store.read(&object, 16).await.err().unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_CORRUPT", None));
    assert_eq!(neighbor.received().len(), 2);
}

#[tokio::test]
async fn sto_4_12_a_delete_whose_answer_passes_64_kib_is_unavailable() {
    let neighbor = Neighbor::start(vec![found(&vec![b'x'; 65_537])]).await;
    let rig = plain_rig(&neighbor);
    let failure = rig.store.delete(&name("a")).await.err().unwrap();
    assert_eq!(code_and_wait(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
}
