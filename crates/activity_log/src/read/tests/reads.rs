//! What a page of the log reads from the store (PRF-8.4): neither the acts of the day outside
//! the page nor the acts made on folders before it cost a read more.

use std::sync::Mutex;
use std::time::Duration;

use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::generated::{ActivityRecordAct, ActivityRecordOutcome};
use ceyx_storage::store::{CreateOutcome, ObjectName, ObjectStore, ReadOutcome, StoreFuture};

use super::{act_of, recorder};
use crate::chain::tests::{MemoryStore, Ports};
use crate::day::tests::{NothingCondemned, OTHER_SERVER, item_step, steps_of};
use crate::day::{close_open_chains, join_day};
use crate::read::{Delivered, Filters, KeptSteps, Page, read_page, read_page_keeping};
use crate::record::{RecordedAct, Recorder};

/// A store in memory that notes the names read and the lists.
#[derive(Default)]
pub(super) struct CountingStore {
    /// The store.
    pub(super) inner: MemoryStore,
    /// The names read, in order.
    reads: Mutex<Vec<String>>,
    /// The prefix of each list, with how many names it gave.
    lists: Mutex<Vec<(String, usize)>>,
}

impl CountingStore {
    /// The names read since the last call.
    pub(super) fn take_reads(&self) -> Vec<String> {
        std::mem::take(&mut self.reads.lock().unwrap())
    }

    /// Notes `lists` again, taken before.
    pub(super) fn lists_were(&self, lists: Vec<(String, usize)>) {
        self.lists.lock().unwrap().extend(lists);
    }

    /// The lists since the last call.
    pub(super) fn take_lists(&self) -> Vec<(String, usize)> {
        std::mem::take(&mut self.lists.lock().unwrap())
    }
}

impl ObjectStore for CountingStore {
    fn create<'a>(&'a self, name: &'a ObjectName, body: Vec<u8>) -> StoreFuture<'a, CreateOutcome> {
        self.inner.create(name, body)
    }

    fn read<'a>(&'a self, name: &'a ObjectName, maximum: u64) -> StoreFuture<'a, ReadOutcome> {
        self.reads.lock().unwrap().push(name.as_str().to_owned());
        self.inner.read(name, maximum)
    }

    fn list<'a>(&'a self, prefix: &'a str) -> StoreFuture<'a, Vec<ObjectName>> {
        Box::pin(async move {
            let names = self.inner.list(prefix).await?;
            let listed = (prefix.to_owned(), names.len());
            self.lists.lock().unwrap().push(listed);
            Ok(names)
        })
    }

    fn delete<'a>(&'a self, name: &'a ObjectName) -> StoreFuture<'a, ()> {
        self.inner.delete(name)
    }
}

/// Makes `count` acts on folders, each recorded and then done, one every 5 seconds.
async fn acts_on_folders(
    store: &CountingStore,
    (ports, recorder): (&Ports, &Recorder<'_>),
    count: usize,
) {
    let folder = Some("01938f2a-0000-7000-8000-0000000000f1");
    for _ in 0..count {
        ports.clock.advance(Duration::from_secs(5));
        let done = recorder
            .attempted(&act_of(RecordedAct::RenameFolder, folder))
            .await
            .unwrap();
        item_step(&store.inner, ports, "folders", done.as_str()).await;
    }
}

/// The page of the 5 newest records on 2026-07-01, with what `kept` holds.
async fn page(store: &CountingStore, kept: &KeptSteps) -> Page {
    let clock = Ports::new(1);
    clock.to_july_1();
    read_page_keeping(store, kept, clock.clock.wall_time(), &Filters::default(), 5)
        .await
        .unwrap()
}

/// The names read by the first page of a server after `count` acts on folders, by the page
/// after one act more, and by the same page again.
async fn reads_after(count: usize) -> [Vec<String>; 3] {
    let store = CountingStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let kept = KeptSteps::default();
    acts_on_folders(&store, (&ports, &recorder), count).await;
    store.take_reads();
    let first = page(&store, &kept).await;
    assert!(first.records.iter().all(|record| {
        (record.act, record.outcome)
            == (ActivityRecordAct::RenameFolder, ActivityRecordOutcome::Done)
    }));
    let of_first = store.take_reads();
    acts_on_folders(&store, (&ports, &recorder), 1).await;
    store.take_reads();
    let second = page(&store, &kept).await;
    assert_eq!(second.records[1..], first.records[..4]);
    assert_eq!(second.records[0].outcome, ActivityRecordOutcome::Done);
    let of_second = store.take_reads();
    assert_eq!(page(&store, &kept).await, second);
    [of_first, of_second, store.take_reads()]
}

/// How many of `reads` are of `folders`.
fn of_folders(reads: &[String]) -> usize {
    reads
        .iter()
        .filter(|name| name.starts_with("folders/"))
        .count()
}

#[tokio::test]
async fn prf_8_4_con_15_4_the_reads_of_a_page_do_not_grow_with_the_acts_outside_it() {
    let few = reads_after(40).await;
    let many = reads_after(400).await;
    assert_eq!(of_folders(&few[0]), of_folders(&many[0]));
    assert!(of_folders(&many[0]) <= 20, "{}", of_folders(&many[0]));
    for page in [1, 2] {
        assert_eq!(few[page].len(), many[page].len());
    }
    assert_eq!(many[1].len(), 5, "{:?}", many[1]);
    assert_eq!(many[2].len(), 3, "{:?}", many[2]);
}

/// A store whose one day, 2026-06-30, is joined and holds `count` sign-ins, one every second,
/// with its number of parts.
async fn joined_day(count: usize) -> (CountingStore, usize) {
    let store = CountingStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    for _ in 0..count {
        ports.clock.advance(Duration::from_secs(1));
        let done = crate::record::Ended::Done;
        recorder
            .ended(&act_of(RecordedAct::SignIn, None), done)
            .await
            .unwrap();
    }
    let closer = Ports::new(2);
    closer.to_july_1();
    let steps = steps_of(&closer, &store, OTHER_SERVER);
    close_open_chains(&steps, "2026-06-30").await.unwrap();
    let joined = join_day(&steps, "2026-06-30", &NothingCondemned)
        .await
        .unwrap();
    store.take_reads();
    (store, joined.parts.len())
}

#[tokio::test]
async fn prf_8_4_sto_8_2_a_page_reads_as_much_of_a_joined_day_however_long_it_is() {
    let (few, few_parts) = joined_day(2_000).await;
    let (many, many_parts) = joined_day(10_000).await;
    assert_eq!((few_parts, many_parts), (3, 11));
    for store in [&few, &many] {
        let kept = KeptSteps::default();
        let newest = page(store, &kept).await;
        assert_eq!(newest.records.len(), 5);
        // The step of the joined day, its last part, which holds 2 records, and the one before.
        assert_eq!(store.take_reads().len(), 3);
        assert_eq!(page(store, &kept).await, newest);
        // Whether cleaning removed the oldest day.
        let step = "activity/2026-06-30/joined/";
        let reads = store.take_reads();
        assert!(reads.len() == 1 && reads[0].starts_with(step), "{reads:?}");
    }
}

#[tokio::test]
async fn con_15_15_a_page_reads_no_part_of_a_joined_day_older_than_from() {
    let (store, parts) = joined_day(4_500).await;
    assert_eq!(parts, 5);
    let all = Filters {
        act: Some(ActivityRecordAct::SignIn),
        ..Filters::default()
    };
    let newest = read_page(&store, &all, 20).await.unwrap();
    store.take_reads();
    let since = Filters {
        from: Some(newest.records[19].at.clone()),
        ..all
    };
    let page = read_page(&store, &since, 200).await.unwrap();
    assert_eq!((page.records, page.next), (newest.records, None));
    assert_eq!(store.take_reads().len(), 2);
}

#[tokio::test]
async fn con_15_5_the_pages_of_a_joined_day_hold_each_record_once_newest_first() {
    let (store, _) = joined_day(2_100).await;
    let mut filters = Filters::default();
    let mut read = Vec::new();
    loop {
        let page = read_page(&store, &filters, 200).await.unwrap();
        read.extend(
            page.records
                .iter()
                .map(|record| (record.at.clone(), record.record_id.clone())),
        );
        filters.after = page.next;
        if filters.after.is_none() {
            break;
        }
    }
    assert_eq!(read.len(), 2_102);
    assert!(read.windows(2).all(|pair| {
        (pair[0].0.as_str(), pair[0].1.as_str()) > (pair[1].0.as_str(), pair[1].1.as_str())
    }));
}

/// How many reads joining a day of `count` acts on folders takes.
async fn reads_of_a_join(count: usize) -> usize {
    let store = CountingStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    acts_on_folders(&store, (&ports, &recorder), count).await;
    recorder.close().await.unwrap();
    let closer = Ports::new(2);
    closer.to_july_1();
    store.take_reads();
    let steps = steps_of(&closer, &store, OTHER_SERVER);
    join_day(&steps, "2026-06-30", &NothingCondemned)
        .await
        .unwrap();
    store.take_reads().len()
}

#[tokio::test]
async fn prf_1_15_sto_8_2_the_reads_of_the_join_of_a_day_grow_as_its_acts_on_folders() {
    let once = reads_of_a_join(100).await;
    let twice = reads_of_a_join(200).await;
    assert!(once >= 100, "{once}");
    assert!(twice <= 2 * once, "{once} reads, then {twice}");
}

#[tokio::test]
async fn con_15_15_an_outcome_asked_is_derived_from_the_newest_record_on() {
    let store = CountingStore::default();
    let ports = Ports::new(1);
    let recorder = recorder(&ports, &store);
    let folder = Some("01938f2a-0000-7000-8000-0000000000f1");
    let lost = recorder
        .attempted(&act_of(RecordedAct::MoveFolder, folder))
        .await
        .unwrap();
    acts_on_folders(&store, (&ports, &recorder), 250).await;
    let of = |outcome| Filters {
        outcome: Some(outcome),
        ..Filters::default()
    };
    let not_done = read_page(&store, &of(Delivered::NotDone), 5).await.unwrap();
    assert_eq!(not_done.records.len(), 1);
    assert_eq!(not_done.records[0].record_id, lost);
    let done = read_page(&store, &of(Delivered::Done), 5).await.unwrap();
    assert_eq!((done.records.len(), done.next.is_some()), (5, true));
    assert!(
        done.records
            .iter()
            .all(|record| record.act == ActivityRecordAct::RenameFolder)
    );
}
