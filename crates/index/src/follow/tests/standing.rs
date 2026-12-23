//! A feed that cannot be followed past a step (STO-5.17).

use std::time::Duration;

use ceyx_clock_and_randomness::Clock;

use super::{MemoryStore, Ports, RecordingSink, alive, announcement, feed_of, step_name, write};
use crate::follow::Follower;

/// The names and the numbers of the steps `follower` stands at, with how long ago each feed was
/// last read to its end.
fn stopped(follower: &Follower<'_>, ports: &Ports) -> Vec<(String, u64, Duration)> {
    follower
        .stopped_feeds()
        .unwrap()
        .into_iter()
        .map(|feed| {
            (
                feed.place.sequence.as_str().to_owned(),
                feed.place.number.get(),
                ports.clock.monotonic().duration_since(feed.since).unwrap(),
            )
        })
        .collect()
}

#[tokio::test]
async fn sto_5_17_a_feed_stands_at_its_damaged_step_from_the_last_round_that_read_it_whole() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let mut damaged = ports.server(&store, 0).await;
    let mut whole = ports.server(&store, 1).await;
    write(&mut damaged, vec![alive("0.4.0")]).await;
    write(&mut whole, vec![alive("0.4.0")]).await;
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    follower.round(&sink).await.unwrap();
    assert_eq!(stopped(&follower, &ports), []);
    ports.advance(1);
    let feed = feed_of(damaged.identity());
    let step = step_name(&feed, 2);
    store.put(&step, b"{\"damaged\":true}".to_vec());
    ports.advance(1);
    let failure = follower.round(&sink).await.unwrap_err();
    assert_eq!(failure.code_text(), "CYX_STO_CORRUPT");
    let stands = |seconds| [(feed.as_str().to_owned(), 2, Duration::from_secs(seconds))];
    assert_eq!(stopped(&follower, &ports), stands(2));
    write(&mut whole, vec![announcement(1)]).await;
    ports.advance(9);
    follower.round(&sink).await.unwrap_err();
    assert_eq!(stopped(&follower, &ports), stands(11));
    assert!(
        follower.behind().is_ok(),
        "the round is complete for the others"
    );

    store.remove(&step);
    follower.round(&sink).await.unwrap();
    assert_eq!(stopped(&follower, &ports), [], "the feed is followed again");
}

#[tokio::test]
async fn sto_5_17_a_step_of_a_form_this_server_does_not_know_stops_the_feed_too() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let mut writer = ports.server(&store, 0).await;
    write(&mut writer, vec![alive("0.4.0")]).await;
    let feed = feed_of(writer.identity());
    // A whole step of another sequence is not one of this feed.
    let other = store.get(&step_name(&super::sequence("registry"), 1));
    store.put(&step_name(&feed, 2), other);
    let mut follower = ports.follower(&store);
    follower.round(&RecordingSink::default()).await.unwrap_err();
    let stands = stopped(&follower, &ports);
    assert_eq!(stands.len(), 1);
    assert_eq!((stands[0].0.as_str(), stands[0].1), (feed.as_str(), 2));
}

#[tokio::test]
async fn sto_5_17_the_registry_stands_at_its_damaged_step() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let mut writer = ports.server(&store, 0).await;
    write(&mut writer, vec![alive("0.4.0")]).await;
    store.put(
        &step_name(&super::sequence("registry"), 2),
        b"{\"damaged\":true}".to_vec(),
    );
    let mut follower = ports.follower(&store);
    follower.round(&RecordingSink::default()).await.unwrap_err();
    assert_eq!(
        stopped(&follower, &ports),
        [("registry".to_owned(), 2, Duration::ZERO)]
    );
}
