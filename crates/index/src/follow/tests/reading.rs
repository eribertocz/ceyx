//! Reading the registry and the feeds, in order and never twice (STO-5.3, STO-3.7).

use super::{
    Handed, MemoryStore, Ports, RecordingSink, SECOND, alive, announcement, code, feed_of,
    sequence, step_name, uuid, write,
};
use crate::follow::Follower;
use ceyx_contracts::generated::Uuid;
use ceyx_storage::feed::FeedRecord;

/// The records each server writes in its three steps.
fn steps_of(server: usize) -> [Vec<FeedRecord>; 3] {
    let base = u64::try_from(server).unwrap() * 10;
    [
        vec![alive("0.1.0")],
        vec![announcement(base + 1), announcement(base + 2)],
        vec![announcement(base + 3)],
    ]
}

/// Two servers registered, each with three steps in its feed; their identities.
async fn two_servers(store: &MemoryStore, ports: &Ports) -> [Uuid; 2] {
    let mut first = ports.server(store, 0).await;
    let mut second = ports.server(store, 1).await;
    for (server, writer) in [&mut first, &mut second].into_iter().enumerate() {
        for records in steps_of(server) {
            write(writer, records).await;
        }
    }
    [first.identity().clone(), second.identity().clone()]
}

/// What a round over [`two_servers`] hands, per feed in step order.
fn expected(identities: &[Uuid; 2]) -> Vec<Handed> {
    identities
        .iter()
        .enumerate()
        .flat_map(|(server, identity)| {
            steps_of(server)
                .into_iter()
                .zip(1_u64..)
                .map(|(records, number)| Handed::Records(identity.clone(), number, records))
        })
        .collect()
}

/// Only the records handed, without the settled places.
fn records_only(handed: Vec<Handed>) -> Vec<Handed> {
    handed
        .into_iter()
        .filter(|handed| matches!(handed, Handed::Records(..)))
        .collect()
}

#[tokio::test]
async fn sto_5_3_one_round_hands_every_feed_step_once_in_order_from_step_one() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let identities = two_servers(&store, &ports).await;
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    follower.round(&sink).await.unwrap();
    assert_eq!(records_only(sink.take()), expected(&identities));
}

#[tokio::test]
async fn sto_5_3_a_round_with_nothing_new_hands_nothing_and_reads_the_next_number_of_each() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let identities = two_servers(&store, &ports).await;
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    follower.round(&sink).await.unwrap();
    sink.take();
    store.take_reads();
    follower.round(&sink).await.unwrap();
    assert_eq!(records_only(sink.take()), []);
    let reads = store.take_reads();
    let next = [
        step_name(&sequence("registry"), 3),
        step_name(&feed_of(&identities[0]), 4),
        step_name(&feed_of(&identities[1]), 4),
    ];
    for name in &next {
        assert_eq!(
            reads.iter().filter(|read| *read == name).count(),
            1,
            "{name}"
        );
    }
    let feed_reads = reads
        .iter()
        .filter(|read| read.starts_with("feeds/") || read.starts_with("registry/"))
        .count();
    assert_eq!(feed_reads, 3);
}

#[tokio::test]
async fn sto_5_3_a_damaged_feed_step_is_corrupt_read_again_and_never_skipped() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let mut writer = ports.server(&store, 0).await;
    for records in steps_of(0) {
        write(&mut writer, records).await;
    }
    let feed = feed_of(writer.identity());
    store.put(&step_name(&feed, 2), b"{\"damaged\":true}".to_vec());
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    let failure = follower.round(&sink).await.unwrap_err();
    assert_eq!(code(&failure), ("CYX_STO_CORRUPT", None));
    let first = Handed::Records(writer.identity().clone(), 1, steps_of(0)[0].clone());
    assert_eq!(records_only(sink.take()), [first]);
    store.take_reads();
    let failure = follower.round(&sink).await.unwrap_err();
    assert_eq!(code(&failure), ("CYX_STO_CORRUPT", None));
    assert!(store.take_reads().contains(&step_name(&feed, 2)));
    assert_eq!(records_only(sink.take()), []);
}

#[tokio::test]
async fn sto_5_3_two_followers_of_the_same_feeds_hand_the_same_records_in_the_same_order() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let identities = two_servers(&store, &ports).await;
    let first_sink = RecordingSink::default();
    let second_sink = RecordingSink::default();
    let mut first = ports.follower(&store);
    let mut second = Follower::new(&store, &ports.clock, &ports.follower, uuid(SECOND));
    first.round(&first_sink).await.unwrap();
    second.round(&second_sink).await.unwrap();
    let first_handed = records_only(first_sink.take());
    assert_eq!(first_handed, expected(&identities));
    assert_eq!(records_only(second_sink.take()), first_handed);
}
