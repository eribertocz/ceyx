//! Where a follower begins: after the positions of a snapshot, or at the ends of the feeds; and
//! the positions it reached (STO-5.5, STO-5.16, CON-54.2).

use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use super::{
    Handed, MemoryStore, OWN, Ports, RecordingSink, alive, announcement, feed_of, living, settled,
    step_at, step_name, uuid, write,
};
use crate::follow::Follower;
use crate::snapshot::Positions;

/// Deletes the steps 1 to `last` of the sequence `name`, as cleaning does.
async fn cleaned(store: &MemoryStore, name: &str, last: u64) {
    for number in 1..=last {
        let object = step_name(&super::sequence(name), number);
        store
            .delete(&ObjectName::new(&object).unwrap())
            .await
            .unwrap();
    }
}

/// The follower of the server [`OWN`] on `store`, begun after `positions`.
fn after<'a>(store: &'a MemoryStore, ports: &'a Ports, positions: &Positions) -> Follower<'a> {
    Follower::after(store, &ports.clock, &ports.follower, uuid(OWN), positions).unwrap()
}

#[tokio::test]
async fn sto_5_5_con_54_2_a_follower_begins_after_the_positions_another_reached() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    ports.server(&store, 1).await.leave().await.unwrap();
    let mut writer = ports.server(&store, 0).await;
    let identity = writer.identity().clone();
    write(&mut writer, vec![alive("0.3.0")]).await;
    write(&mut writer, vec![announcement(2)]).await;
    ports.item_step(&store, 1, None).await;
    let mut first = ports.follower(&store);
    assert_eq!(first.positions(), Positions::default());
    first.round(&RecordingSink::default()).await.unwrap();
    let positions = first.positions();
    assert_eq!(positions.registry, 2);
    assert_eq!(positions.feeds.len(), 1);
    assert_eq!(positions.feeds[0].server, identity);
    assert_eq!(positions.feeds[0].number, 2);
    assert_eq!(positions.unsettled.len(), 1);
    assert_eq!(after(&store, &ports, &positions).positions(), positions);

    cleaned(&store, "registry", 1).await;
    cleaned(&store, feed_of(&identity).as_str(), 2).await;
    write(&mut writer, vec![alive("0.3.1")]).await;
    let mut late = ports.server(&store, 1).await;
    write(&mut late, vec![alive("0.3.1")]).await;
    let sink = RecordingSink::default();
    let mut second = after(&store, &ports, &positions);
    second.round(&sink).await.unwrap();
    assert_eq!(
        sink.take(),
        [
            Handed::Records(identity, 3, vec![alive("0.3.1")]),
            Handed::Records(late.identity().clone(), 1, vec![alive("0.3.1")]),
        ]
    );
    assert_eq!(living(&second).len(), 2);
    assert_eq!(second.positions().registry, 3);
    ports.advance(30);
    second.round(&sink).await.unwrap();
    assert!(sink.take().contains(&settled(2)));
    assert!(second.positions().unsettled.is_empty());
}

#[tokio::test]
async fn sto_5_9_a_feed_silent_since_the_snapshot_is_closed_after_its_last_step() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let mut writer = ports.server(&store, 0).await;
    let feed = feed_of(writer.identity());
    write(&mut writer, vec![alive("0.3.0")]).await;
    let sink = RecordingSink::default();
    let mut first = ports.follower(&store);
    first.round(&sink).await.unwrap();
    let positions = first.positions();

    let mut second = after(&store, &ports, &positions);
    ports.advance(91);
    second.round(&sink).await.unwrap();
    assert!(step_at(&store, &feed, 2).await.is_some());
    assert!(second.positions().feeds.is_empty());

    let mut gone = after(&store, &ports, &positions);
    cleaned(&store, feed.as_str(), 2).await;
    ports.advance(91);
    gone.round(&sink).await.unwrap();
    assert!(gone.positions().feeds.is_empty());
    assert!(step_at(&store, &feed, 2).await.is_none());
}

#[tokio::test]
async fn sto_5_9_a_feed_whose_end_the_snapshot_had_read_gets_no_step_more() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let mut writer = ports.server(&store, 0).await;
    let feed = feed_of(writer.identity());
    write(&mut writer, vec![alive("0.3.0")]).await;
    let mut first = ports.follower(&store);
    first.round(&RecordingSink::default()).await.unwrap();
    let mut positions = first.positions();
    writer.leave().await.unwrap();
    positions.feeds[0].number = 2;

    let mut second = after(&store, &ports, &positions);
    ports.advance(91);
    second.round(&RecordingSink::default()).await.unwrap();
    assert!(second.positions().feeds.is_empty());
    assert!(step_at(&store, &feed, 3).await.is_none());
}

/// A store where the object `late` comes when names are first listed.
struct LateObject<'a> {
    /// The store.
    store: &'a MemoryStore,
    /// The name and the bytes of the object.
    late: (String, Vec<u8>),
}

impl ObjectStore for LateObject<'_> {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        self.store.create(name, body)
    }

    fn read<'a>(&'a self, name: &'a ObjectName, maximum: u64) -> StoreFuture<'a, ReadOutcome> {
        self.store.read(name, maximum)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        self.store.put(&self.late.0, self.late.1.clone());
        self.store.list(prefix)
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.store.delete(name)
    }
}

#[tokio::test]
async fn sto_5_9_a_step_that_comes_while_its_feed_is_being_closed_is_read_first() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let mut writer = ports.server(&store, 0).await;
    let identity = writer.identity().clone();
    write(&mut writer, vec![alive("0.3.0")]).await;
    let mut first = ports.follower(&store);
    first.round(&RecordingSink::default()).await.unwrap();
    let positions = first.positions();
    write(&mut writer, vec![alive("0.3.1")]).await;
    let name = step_name(&feed_of(&identity), 2);
    let object = ObjectName::new(&name).unwrap();
    let ReadOutcome::Found(bytes) = store.read(&object, 1_000_000).await.unwrap() else {
        panic!("the step was not written");
    };
    store.delete(&object).await.unwrap();

    let late = LateObject {
        store: &store,
        late: (name, bytes),
    };
    let mut second =
        Follower::after(&late, &ports.clock, &ports.follower, uuid(OWN), &positions).unwrap();
    ports.advance(91);
    let sink = RecordingSink::default();
    second.round(&sink).await.unwrap();
    assert!(step_at(&store, &feed_of(&identity), 3).await.is_none());
    second.round(&sink).await.unwrap();
    assert_eq!(
        sink.take(),
        [Handed::Records(identity, 2, vec![alive("0.3.1")])]
    );
}

#[tokio::test]
async fn sto_5_16_without_a_snapshot_a_follower_begins_at_the_ends_of_the_feeds() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let mut writer = ports.server(&store, 0).await;
    let identity = writer.identity().clone();
    for _ in 0..3 {
        write(&mut writer, vec![alive("0.3.0")]).await;
        ports.advance(40);
    }
    let mut stopped = ports.server(&store, 1).await;
    write(&mut stopped, vec![alive("0.3.0")]).await;
    stopped.leave().await.unwrap();
    cleaned(&store, feed_of(&identity).as_str(), 1).await;

    let own = uuid(OWN);
    let mut follower = Follower::from_ends(&store, &ports.clock, &ports.follower, own)
        .await
        .unwrap();
    let begun = follower.positions();
    assert_eq!(begun.registry, 2);
    assert_eq!(begun.feeds.len(), 1);
    assert_eq!(begun.feeds[0].number, 2);
    let sink = RecordingSink::default();
    follower.round(&sink).await.unwrap();
    let read = vec![alive("0.3.0")];
    assert_eq!(sink.take(), [Handed::Records(identity, 3, read)]);
}

#[tokio::test]
async fn sto_5_16_the_end_of_an_empty_store_is_the_beginning() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let own = uuid(OWN);
    let follower = Follower::from_ends(&store, &ports.clock, &ports.follower, own)
        .await
        .unwrap();
    assert_eq!(follower.positions(), Positions::default());
}
