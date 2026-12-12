//! Settling announcements: by their step, by "done" `abandoned`, or by a void step after 30
//! seconds (STO-5.8, STO-3.11, storage test cases 15 and 16).

use std::future::{Future, poll_fn};
use std::sync::Mutex;
use std::task::Poll;
use std::time::Duration;

use ceyx_clock_and_randomness::{Clock, ManualClock};
use ceyx_contracts::error::Failure;
use ceyx_contracts::generated::StepKind;
use ceyx_storage::sequence::Step;
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use super::{
    FeedSink, Follower, Handed, MemoryStore, OWN, Ports, RecordingSink, abandoned, announcement,
    code, item, settled, step_at, unreachable_store, uuid, write,
};

/// Only the settled places handed.
fn settled_only(handed: Vec<Handed>) -> Vec<Handed> {
    handed
        .into_iter()
        .filter(|handed| matches!(handed, Handed::Settled(..)))
        .collect()
}

#[tokio::test]
async fn sto_5_8_an_announcement_whose_step_exists_is_settled_in_the_round_that_read_it() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let first = ports.item_step(&store, 1, None).await;
    ports.item_step(&store, 1, Some(&first)).await;
    let mut writer = ports.server(&store, 0).await;
    write(&mut writer, vec![announcement(2)]).await;
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    follower.round(&sink).await.unwrap();
    assert_eq!(settled_only(sink.take()), [settled(2)]);
    assert!(!follower.is_unsettled(&item()));
}

#[tokio::test]
async fn sto_5_8_an_announcement_stays_unsettled_until_a_round_finds_its_step() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let first = ports.item_step(&store, 1, None).await;
    let mut writer = ports.server(&store, 0).await;
    write(&mut writer, vec![announcement(2)]).await;
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    for _ in 0..5 {
        follower.round(&sink).await.unwrap();
        assert!(follower.is_unsettled(&item()));
        ports.advance(2);
    }
    ports.item_step(&store, 1, Some(&first)).await;
    assert!(follower.is_unsettled(&item()));
    follower.round(&sink).await.unwrap();
    assert!(!follower.is_unsettled(&item()));
    assert_eq!(settled_only(sink.take()), [settled(2)]);
}

/// An item with step 1, an announcement of step 2 never followed by it, and a follower that
/// went round every 2 seconds for 28 seconds.
async fn announced_and_waited<'a>(
    store: &'a MemoryStore,
    ports: &'a Ports,
    sink: &RecordingSink,
) -> crate::follow::Follower<'a> {
    ports.item_step(store, 1, None).await;
    let mut writer = ports.server(store, 0).await;
    write(&mut writer, vec![announcement(2)]).await;
    let mut follower = ports.follower(store);
    for _ in 0..15 {
        follower.round(sink).await.unwrap();
        assert!(follower.is_unsettled(&item()));
        ports.advance(2);
    }
    assert_eq!(settled_only(sink.take()), []);
    assert_eq!(step_at(store, &item(), 2).await, None);
    follower
}

#[tokio::test]
async fn sto_5_8_an_announcement_unsettled_for_30_seconds_is_settled_by_a_void_step() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let sink = RecordingSink::default();
    let mut follower = announced_and_waited(&store, &ports, &sink).await;
    follower.round(&sink).await.unwrap();
    let void = step_at(&store, &item(), 2).await.unwrap();
    let document = void.document();
    assert_eq!(document.kind, StepKind::Void);
    let settles = document.settles.as_ref().unwrap();
    assert_eq!(
        (settles.sequence.as_str(), settles.number.get()),
        (item().as_str(), 2)
    );
    assert_eq!(document.server, uuid(super::OWN));
    assert!(!follower.is_unsettled(&item()));
    assert_eq!(settled_only(sink.take()), [settled(2)]);
    ports.advance(2);
    follower.round(&sink).await.unwrap();
    assert_eq!(settled_only(sink.take()), []);
}

#[tokio::test]
async fn sto_5_8_a_void_step_taken_by_the_late_step_of_the_act_still_settles_it() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    let sink = RecordingSink::default();
    let mut follower = announced_and_waited(&store, &ports, &sink).await;
    let first = step_at(&store, &item(), 1).await.unwrap();
    store.hold_next_create();
    let late = ports.item_step(&store, 1, Some(&first)).await;
    store.create_held_first();
    let names = store.names();
    follower.round(&sink).await.unwrap();
    assert_eq!(step_at(&store, &item(), 2).await, Some(late));
    assert_eq!(store.names().len(), names.len() + 1);
    assert_eq!(step_at(&store, &item(), 3).await, None);
    assert!(!follower.is_unsettled(&item()));
    assert_eq!(settled_only(sink.take()), [settled(2)]);
}

#[tokio::test]
async fn sto_5_8_an_announcement_followed_by_done_abandoned_is_settled_without_a_void_step() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    ports.item_step(&store, 1, None).await;
    let mut writer = ports.server(&store, 0).await;
    write(&mut writer, vec![announcement(2)]).await;
    write(&mut writer, vec![abandoned(2)]).await;
    let sink = RecordingSink::default();
    let mut follower = ports.follower(&store);
    follower.round(&sink).await.unwrap();
    assert!(!follower.is_unsettled(&item()));
    assert_eq!(settled_only(sink.take()), [settled(2)]);
    ports.advance(32);
    follower.round(&sink).await.unwrap();
    assert_eq!(step_at(&store, &item(), 2).await, None);
    assert_eq!(settled_only(sink.take()), []);
}

/// What a [`DelayedStore`] counts.
#[derive(Default)]
struct Counts {
    /// The reads started and not answered.
    in_flight: usize,
    /// The most reads in flight at once.
    most: usize,
    /// The reads started.
    started: u64,
    /// The reads of steps of the item started.
    item_reads: usize,
}

/// A store in memory whose reads each take time on the manual clock, counting the reads in
/// flight; it can fail one read of a step of the item.
struct DelayedStore<'a> {
    /// The store answering.
    inner: &'a MemoryStore,
    /// The clock the delays are measured on.
    clock: &'a ManualClock,
    /// Read `n` takes 10 ms times `1 + n % spread`.
    spread: u64,
    /// The read of a step of the item, counted from 1, that fails.
    fail_at: Option<usize>,
    /// What it counts.
    counts: Mutex<Counts>,
}

impl<'a> DelayedStore<'a> {
    /// The store over `inner` whose reads are delayed on `clock`.
    fn new(inner: &'a MemoryStore, ports: &'a Ports, spread: u64, fail_at: Option<usize>) -> Self {
        Self {
            inner,
            clock: &ports.clock,
            spread,
            fail_at,
            counts: Mutex::default(),
        }
    }

    /// The most reads that were in flight at once.
    fn most_in_flight(&self) -> usize {
        self.counts.lock().unwrap().most
    }

    /// Notes a read of `name` started: its delay, or the failure it answers.
    fn start(&self, name: &ObjectName) -> Result<Duration, Failure> {
        let mut counts = self.counts.lock().unwrap();
        counts.started += 1;
        if name.as_str().starts_with(item().as_str()) {
            counts.item_reads += 1;
            if Some(counts.item_reads) == self.fail_at {
                return Err(unreachable_store());
            }
        }
        counts.in_flight += 1;
        counts.most = counts.most.max(counts.in_flight);
        Ok(Duration::from_millis(
            10 * (1 + counts.started % self.spread),
        ))
    }
}

impl ObjectStore for DelayedStore<'_> {
    fn create<'b>(&'b self, name: &'b ObjectName, body: Vec<u8>) -> StoreFuture<'b, CreateOutcome> {
        self.inner.create(name, body)
    }

    fn read<'b>(&'b self, name: &'b ObjectName, maximum: u64) -> StoreFuture<'b, ReadOutcome> {
        Box::pin(async move {
            let delay = self.start(name)?;
            let started = self.clock.monotonic();
            poll_fn(|context| {
                if self.clock.monotonic().duration_since(started) >= Some(delay) {
                    Poll::Ready(())
                } else {
                    context.waker().wake_by_ref();
                    Poll::Pending
                }
            })
            .await;
            self.counts.lock().unwrap().in_flight -= 1;
            self.inner.read(name, maximum).await
        })
    }

    fn list<'b>(&'b self, prefix: &'b str) -> StoreFuture<'b, Vec<ObjectName>> {
        self.inner.list(prefix)
    }

    fn delete<'b>(&'b self, name: &'b ObjectName) -> StoreFuture<'b, ()> {
        self.inner.delete(name)
    }
}

/// Steps `from` to `to` of the item, after those before `from`.
async fn item_steps(store: &MemoryStore, ports: &Ports, from: u64, to: u64) {
    let mut last: Option<Step> = match from - 1 {
        0 => None,
        before => step_at(store, &item(), before).await,
    };
    for _ in from..=to {
        last = Some(ports.item_step(store, 1, last.as_ref()).await);
    }
}

/// The announcements of steps `numbers` of the item, in one feed step.
async fn announce(store: &MemoryStore, ports: &Ports, numbers: &[u64]) {
    let mut writer = ports.server(store, 0).await;
    write(
        &mut writer,
        numbers.iter().copied().map(announcement).collect(),
    )
    .await;
}

/// The follower on `store`.
fn follower_on<'a>(store: &'a DelayedStore<'a>, ports: &'a Ports) -> Follower<'a> {
    Follower::new(store, &ports.clock, &ports.follower, uuid(OWN))
}

/// One round of `follower` while the clock moves forward by 1 ms at every yield.
async fn timed_round(
    follower: &mut Follower<'_>,
    sink: &dyn FeedSink,
    clock: &ManualClock,
) -> Result<(), Failure> {
    let mut round = Box::pin(follower.round(sink));
    poll_fn(|context| {
        let outcome = round.as_mut().poll(context);
        if outcome.is_pending() {
            clock.advance(Duration::from_millis(1));
            context.waker().wake_by_ref();
        }
        outcome
    })
    .await
}

/// The settled places of `numbers` of the item, in that order.
fn settled_all(numbers: impl IntoIterator<Item = u64>) -> Vec<Handed> {
    numbers.into_iter().map(settled).collect()
}

/// Checks STO-5.8 too: every one is checked and settled in the round.
#[tokio::test]
async fn sto_5_3_five_hundred_unsettled_announcements_are_read_at_most_64_at_once() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    item_steps(&store, &ports, 1, 500).await;
    announce(&store, &ports, &(1..=500).collect::<Vec<_>>()).await;
    let delayed = DelayedStore::new(&store, &ports, 1, None);
    let sink = RecordingSink::default();
    let mut follower = follower_on(&delayed, &ports);
    timed_round(&mut follower, &sink, &ports.clock)
        .await
        .unwrap();
    assert_eq!(settled_only(sink.take()), settled_all(1..=500));
    assert!(!follower.is_unsettled(&item()));
    assert_eq!(delayed.most_in_flight(), 64);
}

#[tokio::test]
async fn sto_5_8_announcements_read_at_once_are_settled_in_the_order_first_read() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    item_steps(&store, &ports, 1, 100).await;
    let order: Vec<u64> = (0..100)
        .flat_map(|index| [200 - index, 100 - index])
        .collect();
    announce(&store, &ports, &order).await;
    let delayed = DelayedStore::new(&store, &ports, 4, None);
    let sink = RecordingSink::default();
    let mut follower = follower_on(&delayed, &ports);
    timed_round(&mut follower, &sink, &ports.clock)
        .await
        .unwrap();
    assert_eq!(settled_only(sink.take()), settled_all((1..=100).rev()));
    assert!(follower.is_unsettled(&item()));
    timed_round(&mut follower, &sink, &ports.clock)
        .await
        .unwrap();
    assert_eq!(settled_only(sink.take()), []);
    item_steps(&store, &ports, 101, 200).await;
    timed_round(&mut follower, &sink, &ports.clock)
        .await
        .unwrap();
    assert_eq!(settled_only(sink.take()), settled_all((101..=200).rev()));
    assert!(!follower.is_unsettled(&item()));
}

#[tokio::test]
async fn sto_5_8_a_store_failing_amid_the_checks_loses_no_announcement() {
    let store = MemoryStore::default();
    let ports = Ports::new();
    item_steps(&store, &ports, 1, 100).await;
    announce(&store, &ports, &(1..=100).collect::<Vec<_>>()).await;
    let delayed = DelayedStore::new(&store, &ports, 3, Some(50));
    let sink = RecordingSink::default();
    let mut follower = follower_on(&delayed, &ports);
    let failure = timed_round(&mut follower, &sink, &ports.clock)
        .await
        .unwrap_err();
    assert_eq!(code(&failure), ("CYX_STO_UNAVAILABLE", Some(5)));
    let first = settled_only(sink.take());
    assert!(first.len() < 100);
    assert!(follower.is_unsettled(&item()));
    timed_round(&mut follower, &sink, &ports.clock)
        .await
        .unwrap();
    let mut all = first;
    all.extend(settled_only(sink.take()));
    all.sort_by_key(|handed| match handed {
        Handed::Settled(_, number) => *number,
        Handed::Records(..) => 0,
    });
    assert_eq!(all, settled_all(1..=100));
    assert!(!follower.is_unsettled(&item()));
}
