//! Signs of life, closing a stale feed and dropping a feed that ended (STO-5.9, STO-7.5,
//! STO-7.8, storage test case 29).

use ceyx_storage::feed::{FeedRecord, read_feed_step};

use crate::follow::AliveServer;

use super::{
    Handed, MemoryStore, Ports, RecordingSink, alive, configuration, configured, feed_of, living,
    step_at, step_name, uuid, version, write,
};

#[tokio::test]
async fn sto_7_5_a_feed_is_alive_while_its_last_sign_of_life_is_at_most_90_seconds_old() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let mut first = ports.server(&store, 0).await;
    let mut second = ports.server(&store, 1).await;
    write(&mut first, vec![alive("0.1.0")]).await;
    write(&mut second, vec![alive("0.1.0")]).await;
    write(&mut second, vec![alive("0.1.1")]).await;
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    follower.round(&sink).await.unwrap();
    let mut expected = vec![
        (first.identity().clone(), version("0.1.0")),
        (second.identity().clone(), version("0.1.1")),
    ];
    expected.sort_by(|left, right| left.0.as_str().cmp(right.0.as_str()));
    assert_eq!(living(&follower), expected);
    ports.advance(90);
    assert_eq!(living(&follower), expected);
    ports.advance(1);
    assert_eq!(living(&follower), []);
}

#[tokio::test]
async fn sto_5_9_a_feed_silent_for_91_seconds_is_closed_by_this_server_read_to_its_end_and_dropped()
{
    let store = MemoryStore::default();
    let ports = Ports::new();
    let mut writer = ports.server(&store, 0).await;
    write(&mut writer, vec![alive("0.1.0")]).await;
    let identity = writer.identity().clone();
    let feed = feed_of(&identity);
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    follower.round(&sink).await.unwrap();
    sink.take();
    ports.advance(91);
    follower.round(&sink).await.unwrap();
    let closed = step_at(&store, &feed, 2).await.unwrap();
    assert_eq!(read_feed_step(&closed).unwrap(), [FeedRecord::Closed]);
    assert_eq!(closed.document().server, uuid(super::OWN));
    assert_eq!(
        sink.take(),
        [Handed::Records(identity, 2, vec![FeedRecord::Closed])]
    );
    assert_eq!(living(&follower), []);
    store.take_reads();
    follower.round(&sink).await.unwrap();
    assert!(
        store
            .take_reads()
            .iter()
            .all(|read| !read.starts_with("feeds/"))
    );
}

#[tokio::test]
async fn sto_5_9_a_close_taken_by_the_servers_own_sign_of_life_keeps_the_feed_followed_and_alive() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let mut writer = ports.server(&store, 0).await;
    write(&mut writer, vec![alive("0.1.0")]).await;
    let identity = writer.identity().clone();
    let feed = feed_of(&identity);
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    follower.round(&sink).await.unwrap();
    sink.take();
    ports.advance(91);
    store.hold_next_create();
    write(&mut writer, vec![alive("0.1.1")]).await;
    store.create_held_first();
    follower.round(&sink).await.unwrap();
    let step = step_at(&store, &feed, 2).await.unwrap();
    assert_eq!(read_feed_step(&step).unwrap(), [alive("0.1.1")]);
    assert_eq!(
        sink.take(),
        [Handed::Records(identity.clone(), 2, vec![alive("0.1.1")])]
    );
    assert_eq!(living(&follower), [(identity, version("0.1.1"))]);
    store.take_reads();
    follower.round(&sink).await.unwrap();
    assert!(store.take_reads().contains(&step_name(&feed, 3)));
}

#[tokio::test]
async fn sto_7_8_a_feed_read_to_leaving_is_not_alive_and_is_dropped_once_nothing_follows() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let mut leaving = ports.server(&store, 0).await;
    let mut staying = ports.server(&store, 1).await;
    write(&mut leaving, vec![alive("0.1.0")]).await;
    write(&mut staying, vec![alive("0.1.0")]).await;
    let feed = feed_of(leaving.identity());
    leaving.leave().await.unwrap();
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    follower.round(&sink).await.unwrap();
    assert_eq!(
        living(&follower),
        [(staying.identity().clone(), version("0.1.0"))]
    );
    store.take_reads();
    follower.round(&sink).await.unwrap();
    let reads = store.take_reads();
    assert!(reads.iter().all(|read| !read.starts_with(feed.as_str())));
    assert!(reads.contains(&step_name(&feed_of(staying.identity()), 2)));
}

#[tokio::test]
async fn sto_7_5_con_67_5_each_server_alive_gives_its_hash_and_when_its_last_sign_of_life_was_read() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let mut first = ports.server(&store, 0).await;
    let mut second = ports.server(&store, 1).await;
    write(&mut first, vec![configured("0.2.0", '7')]).await;
    write(&mut second, vec![configured("0.2.0", '7')]).await;
    write(&mut second, vec![configured("0.2.0", '8')]).await;
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    follower.round(&sink).await.unwrap();
    let read_at = ceyx_clock_and_randomness::Clock::wall_time(&ports.clock);
    let mut expected = vec![
        AliveServer {
            identity: first.identity().clone(),
            version: version("0.2.0"),
            configuration: configuration('7'),
            last_sign_of_life: read_at,
        },
        AliveServer {
            identity: second.identity().clone(),
            version: version("0.2.0"),
            configuration: configuration('8'),
            last_sign_of_life: read_at,
        },
    ];
    expected.sort_by(|left, right| left.identity.as_str().cmp(right.identity.as_str()));
    assert_eq!(follower.alive(), expected);
}

#[tokio::test]
async fn sto_7_8_a_server_counted_alive_is_not_counted_from_the_round_that_reads_its_leaving() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let mut leaving = ports.server(&store, 0).await;
    write(&mut leaving, vec![alive("0.2.0")]).await;
    let identity = leaving.identity().clone();
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    follower.round(&sink).await.unwrap();
    assert_eq!(living(&follower), [(identity, version("0.2.0"))]);
    leaving.leave().await.unwrap();
    ports.advance(1);
    follower.round(&sink).await.unwrap();
    assert_eq!(follower.alive(), []);
}
