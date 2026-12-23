//! A write of a feed dropped before it ended, at each point it waits at, and the writes after it
//! (STO-3.17, STO-3.9, STO-5.14).

use std::collections::BTreeSet;
use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::Mutex;
use std::task::{Context, Poll, Waker};

use super::{
    Ports, announcement, announcements, body_of, feed_of, large_alive, put_first, records_of,
    sequence, start, steps_of,
};
use crate::feed::{FeedRecord, FeedWriter, read_registry_step};
use crate::sequence::SequenceName;
use crate::sequence::tests::fake_store::FakeStore;
use crate::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

/// More polls than any write of these tests needs.
const MOST_POLLS: usize = 80;

/// Waits once.
#[derive(Default)]
struct Wait(bool);

impl Future for Wait {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if std::mem::replace(&mut self.0, true) {
            return Poll::Ready(());
        }
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

/// The fake store, which waits before it does each thing and before it answers it. It can lose
/// a create on its way: whoever asked for it hears nothing, and the object is written later, just
/// before the next create of its name.
#[derive(Default)]
struct SlowStore {
    /// The fake store.
    inner: FakeStore,
    /// The name whose next create is lost on its way.
    lost: Mutex<Option<String>>,
    /// The create on its way: its name and its body.
    on_its_way: Mutex<Option<(String, Vec<u8>)>>,
}

impl SlowStore {
    /// Loses the create of the step `number` of `feed` on its way.
    fn lose(&self, feed: &SequenceName, number: u64) {
        let object = feed.step_object(super::number(number)).unwrap();
        *self.lost.lock().unwrap() = Some(object.as_str().to_owned());
    }
}

impl ObjectStore for SlowStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        Box::pin(async move {
            let is_it = |lost: &mut String| lost.as_str() == name.as_str();
            if self.lost.lock().unwrap().take_if(is_it).is_some() {
                *self.on_its_way.lock().unwrap() = Some((name.as_str().to_owned(), body));
                return std::future::pending().await;
            }
            Wait::default().await;
            let is_it = |(on_its_way, _): &mut (String, Vec<u8>)| on_its_way == name.as_str();
            let arrived = self.on_its_way.lock().unwrap().take_if(is_it);
            if let Some((name, body)) = arrived {
                self.inner.put(&name, body);
            }
            let outcome = self.inner.create(name, body).await;
            Wait::default().await;
            outcome
        })
    }

    fn read<'a>(
        &'a self,
        name: &'a ObjectName,
        maximum_bytes: u64,
    ) -> StoreFuture<'a, ReadOutcome> {
        Box::pin(async move {
            Wait::default().await;
            self.inner.read(name, maximum_bytes).await
        })
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            Wait::default().await;
            self.inner.list(prefix).await
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.inner.delete(name)
    }
}

/// Polls `future` at most `polls` times, then drops it: whether it ended before.
fn dropped_after<F: Future>(polls: usize, future: F) -> bool {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    (0..polls).any(|_| future.as_mut().poll(&mut context).is_ready())
}

/// Every record of the feeds the registry of `store` names, in the order they were registered.
async fn every_record(store: &FakeStore) -> Vec<FeedRecord> {
    let mut seen = BTreeSet::new();
    let mut records = Vec::new();
    for step in steps_of(store, &sequence("registry")).await {
        let feed = feed_of(&read_registry_step(&step).unwrap());
        if seen.insert(feed.as_str().to_owned()) {
            records.extend(records_of(store, &feed).await.concat());
        }
    }
    records
}

#[tokio::test]
async fn sto_3_17_sto_3_9_a_write_dropped_at_any_point_loses_no_record_and_leaves_the_feed_right() {
    let mut ended = false;
    for polls in 1..MOST_POLLS {
        let store = SlowStore::default();
        let ports = Ports::new(1);
        let mut writer = start(&store, &ports).await;
        assert_eq!(writer.write(announcements(1)).await.failure, None);
        let two_steps: Vec<FeedRecord> = (2..=1_102).map(announcement).collect();
        ended = dropped_after(polls, writer.write(two_steps));
        let report = writer.write(vec![announcement(1_103)]).await;
        assert_eq!((report.written, report.failure), (1, None), "{polls}");
        assert_eq!(every_record(&store.inner).await, announcements(1_103));
        writer.leave().await.unwrap();
        let last = every_record(&store.inner).await.pop();
        assert_eq!(last, Some(FeedRecord::Leaving));
        if ended {
            break;
        }
    }
    assert!(ended, "the last write dropped had ended");
}

/// The writer of a feed whose write of the announcement 1 was dropped after `polls` polls, its
/// feed closed by another server before it, and whether the write had ended.
async fn dropped_on_a_closed_feed<'a>(
    store: &'a SlowStore,
    ports: &'a Ports,
    polls: usize,
) -> (FeedWriter<'a>, bool) {
    let mut writer = start(store, ports).await;
    let old = feed_of(writer.identity());
    put_first(&store.inner, &old, body_of(&[FeedRecord::Closed])).await;
    let ended = dropped_after(polls, writer.write(announcements(1)));
    (writer, ended)
}

#[tokio::test]
async fn sto_3_17_sto_5_9_a_write_dropped_while_the_server_takes_a_new_feed_loses_no_record() {
    let mut ended = false;
    for polls in 1..MOST_POLLS {
        let store = SlowStore::default();
        let ports = Ports::new(1);
        let (mut writer, has_ended) = dropped_on_a_closed_feed(&store, &ports, polls).await;
        ended = has_ended;
        let report = writer.write(vec![announcement(2)]).await;
        assert_eq!((report.written, report.failure), (1, None), "{polls}");
        assert_eq!(report.identity_changed, !ended, "{polls}");
        let expected = [FeedRecord::Closed, announcement(1), announcement(2)];
        assert_eq!(every_record(&store.inner).await, expected, "{polls}");
        if ended {
            break;
        }
    }
    assert!(ended, "the last write dropped had ended");
}

#[tokio::test]
async fn sto_3_17_sto_7_8_leaving_writes_first_the_records_of_a_write_dropped() {
    for polls in 1..MOST_POLLS {
        let store = SlowStore::default();
        let ports = Ports::new(1);
        let mut writer = start(&store, &ports).await;
        dropped_after(polls, writer.write(announcements(2)));
        assert!(writer.sign_of_life_due());
        writer.leave().await.unwrap();
        let mut expected = announcements(2);
        expected.push(FeedRecord::Leaving);
        assert_eq!(every_record(&store.inner).await, expected, "{polls}");
    }
}

#[tokio::test]
async fn sto_3_17_a_step_that_arrives_after_its_write_was_dropped_is_followed_not_damaged() {
    let store = SlowStore::default();
    let ports = Ports::new(1);
    let mut writer = start(&store, &ports).await;
    let feed = feed_of(writer.identity());
    store.lose(&feed, 1);
    assert!(!dropped_after(MOST_POLLS, writer.write(announcements(1))));
    let report = writer.write(vec![announcement(2)]).await;
    assert_eq!((report.written, report.failure), (1, None));
    let last = steps_of(&store.inner, &feed).await.len();
    store.lose(&feed, u64::try_from(last).unwrap() + 1);
    assert!(!dropped_after(
        MOST_POLLS,
        writer.write(vec![announcement(3)])
    ));
    writer.leave().await.unwrap();
    let written = every_record(&store.inner).await;
    for number in 1..=3 {
        assert!(written.contains(&announcement(number)), "{number}");
    }
    assert_eq!(written.last(), Some(&FeedRecord::Leaving));
}

#[tokio::test]
async fn sto_3_17_sto_7_5_a_sign_of_life_dropped_is_due_again_and_not_kept() {
    let store = SlowStore::default();
    let ports = Ports::new(1);
    let mut writer = start(&store, &ports).await;
    dropped_after(1, writer.write(vec![large_alive()]));
    assert!(writer.sign_of_life_due());
    assert_eq!(writer.write(announcements(1)).await.failure, None);
    assert_eq!(every_record(&store.inner).await, announcements(1));
}
