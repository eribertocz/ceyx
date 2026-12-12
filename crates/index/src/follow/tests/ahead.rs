//! Reading the feeds of a round at the same time, each ahead by batches (STO-5.3, STO-5.13,
//! STO-3.7).

use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ScriptedRandomness};
use ceyx_contracts::generated::Uuid;
use ceyx_storage::feed::{FeedRecord, FeedWriter};

use super::{
    DelayedStore, Handed, MemoryStore, Ports, RecordingSink, alive, code, feed_of, follower_on,
    randomness, step_name, timed_round, version, write,
};

/// The records of step `number` of a feed: a sign of life whose version names the step.
fn records_of(number: u64) -> Vec<FeedRecord> {
    vec![alive(&format!("0.1.{number}"))]
}

/// Three servers registered on a store, with the randomness each writes with.
struct Servers {
    /// The randomness of each server.
    randomness: [ScriptedRandomness; 3],
}

impl Servers {
    /// The randomness of three servers.
    fn new() -> Self {
        Self {
            randomness: [randomness(11), randomness(12), randomness(13)],
        }
    }

    /// The three feed writers, started on `store` in order.
    async fn start<'a>(&'a self, store: &'a MemoryStore, ports: &'a Ports) -> Vec<FeedWriter<'a>> {
        let mut writers = Vec::new();
        for randomness in &self.randomness {
            let writer = FeedWriter::start(store, &ports.clock, randomness, version("0.1.0"))
                .await
                .unwrap();
            writers.push(writer);
        }
        writers
    }
}

/// Writes the steps `from` to `to` of `writer`'s feed, each of [`records_of`] its number.
async fn steps(writer: &mut FeedWriter<'_>, from: u64, to: u64) {
    for number in from..=to {
        write(writer, records_of(number)).await;
    }
}

/// What a follower hands of steps `from` to `to` of the feed of `identity`.
fn handed(identity: &Uuid, from: u64, to: u64) -> Vec<Handed> {
    (from..=to)
        .map(|number| Handed::Records(identity.clone(), number, records_of(number)))
        .collect()
}

/// The reads of feed steps among `reads`.
fn feed_reads(reads: &[String]) -> usize {
    reads
        .iter()
        .filter(|read| read.starts_with("feeds/"))
        .count()
}

#[tokio::test]
async fn sto_5_3_three_feeds_of_200_new_steps_are_read_at_the_same_time_and_ahead() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let servers = Servers::new();
    let mut writers = servers.start(&store, &ports).await;
    for writer in &mut writers {
        steps(writer, 1, 200).await;
    }
    let delayed = DelayedStore::new(&store, &ports, 1, None);
    let sink = RecordingSink::default();
    let mut follower = follower_on(&delayed, &ports);
    let started = ports.clock.monotonic();
    timed_round(&mut follower, &sink, &ports.clock)
        .await
        .unwrap();
    let took = ports.clock.monotonic().duration_since(started).unwrap();
    let expected: Vec<Handed> = writers
        .iter()
        .flat_map(|writer| handed(writer.identity(), 1, 200))
        .collect();
    assert_eq!(sink.take(), expected);
    assert_eq!(delayed.most_in_flight(), 24);
    assert!(took < Duration::from_secs(1), "{took:?}");
}

#[tokio::test]
async fn sto_5_13_reading_ahead_adds_no_read_at_rest_nor_for_one_or_two_steps() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let servers = Servers::new();
    let mut writers = servers.start(&store, &ports).await;
    for writer in &mut writers {
        steps(writer, 1, 3).await;
    }
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    follower.round(&sink).await.unwrap();
    store.take_reads();
    follower.round(&sink).await.unwrap();
    assert_eq!(feed_reads(&store.take_reads()), 3);
    steps(&mut writers[0], 4, 4).await;
    steps(&mut writers[1], 4, 5).await;
    sink.take();
    follower.round(&sink).await.unwrap();
    let reads = store.take_reads();
    assert_eq!(feed_reads(&reads), 2 + 3 + 1);
    let mut expected = handed(writers[0].identity(), 4, 4);
    expected.extend(handed(writers[1].identity(), 4, 5));
    assert_eq!(sink.take(), expected);
}

#[tokio::test]
async fn sto_5_3_a_damaged_step_read_ahead_stops_its_feed_and_is_read_again() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let mut writer = ports.server(&store, 0).await;
    steps(&mut writer, 1, 20).await;
    let feed = feed_of(writer.identity());
    store.put(&step_name(&feed, 13), b"{\"damaged\":true}".to_vec());
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    let failure = follower.round(&sink).await.unwrap_err();
    assert_eq!(code(&failure), ("CYX_STO_CORRUPT", None));
    assert_eq!(sink.take(), handed(writer.identity(), 1, 12));
    store.take_reads();
    let failure = follower.round(&sink).await.unwrap_err();
    assert_eq!(code(&failure), ("CYX_STO_CORRUPT", None));
    let reads = store.take_reads();
    assert!(reads.contains(&step_name(&feed, 13)));
    assert_eq!(feed_reads(&reads), 1);
    assert_eq!(sink.take(), []);
}

#[tokio::test]
async fn sto_5_3_a_follower_on_a_delayed_store_hands_what_one_without_delay_hands() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let servers = Servers::new();
    let mut writers = servers.start(&store, &ports).await;
    for (writer, last) in writers.iter_mut().zip([37, 5, 64]) {
        steps(writer, 1, last).await;
    }
    let delayed = DelayedStore::new(&store, &ports, 3, None);
    let delayed_sink = RecordingSink::default();
    let mut delayed_follower = follower_on(&delayed, &ports);
    timed_round(&mut delayed_follower, &delayed_sink, &ports.clock)
        .await
        .unwrap();
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    follower.round(&sink).await.unwrap();
    let handed_once = sink.take();
    assert_eq!(handed_once.len(), 37 + 5 + 64);
    assert_eq!(delayed_sink.take(), handed_once);
}

#[tokio::test]
async fn sto_5_3_a_store_failing_on_the_second_feed_hands_the_first_and_the_second_to_it() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let servers = Servers::new();
    let mut writers = servers.start(&store, &ports).await;
    for writer in &mut writers {
        steps(writer, 1, 50).await;
    }
    let second = feed_of(writers[1].identity()).as_str().to_owned();
    let delayed = DelayedStore::new(&store, &ports, 3, Some((second, 20)));
    let sink = RecordingSink::default();
    let mut follower = follower_on(&delayed, &ports);
    let failure = timed_round(&mut follower, &sink, &ports.clock)
        .await
        .unwrap_err();
    assert_eq!(code(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    let mut expected = handed(writers[0].identity(), 1, 50);
    expected.extend(handed(writers[1].identity(), 1, 19));
    assert_eq!(sink.take(), expected);
    timed_round(&mut follower, &sink, &ports.clock)
        .await
        .unwrap();
    let mut expected = handed(writers[1].identity(), 20, 50);
    expected.extend(handed(writers[2].identity(), 1, 50));
    assert_eq!(sink.take(), expected);
}
