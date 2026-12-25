//! What a page of the log lists (PRF-8.4): the days not joined yet, never one already joined;
//! and that a person receives what a reading of the whole log gives, whatever was joined,
//! written or removed since the page before (CON-15.5, STO-8.2, STO-8.5).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use ceyx_clock_and_randomness::Clock;
use ceyx_contracts::error::Failure;
use ceyx_storage::sequence::{SequenceName, StepNumber};
use ceyx_storage::store::{ObjectName, ObjectStore};

use super::act_of;
use super::reads::CountingStore;
use crate::chain::tests::Ports;
use crate::day::tests::{NothingCondemned, OTHER_SERVER, steps_of};
use crate::day::{close_open_chains, join_day};
use crate::read::{Filters, KeptSteps, Page, read_page, read_page_keeping};
use crate::record::{Ended, RecordedAct, Recorder};

/// One day.
const DAY: Duration = Duration::from_hours(24);

/// A log of 2026-06-30 on, some servers writing it and another one closing its days.
struct Log {
    /// The store.
    store: CountingStore,
    /// The clock and randomness of the server that writes.
    writer: Ports,
    /// Those of the server that closes the days.
    closer: Ports,
    /// How many servers wrote: each writes one chain.
    servers: AtomicUsize,
}

impl Log {
    /// An empty log on 2026-06-30 at 10:00.
    fn new() -> Self {
        Self {
            store: CountingStore::default(),
            writer: Ports::new(1),
            closer: Ports::new(2),
            servers: AtomicUsize::new(0),
        }
    }

    /// The UTC day of the clock.
    fn today(&self) -> String {
        self.writer.clock.wall_time().rfc3339().unwrap()[..10].to_owned()
    }

    /// Signs in `count` times, one a second, by a new server that then stops.
    async fn sign_ins(&self, count: usize) {
        let number = self.servers.fetch_add(1, Ordering::Relaxed);
        let server = format!("01938f2a-0000-7000-8000-1{number:011}");
        let steps = steps_of(&self.writer, &self.store, &server);
        let recorder = Recorder::new(steps, ceyx_telemetry::Metrics::disabled());
        for _ in 0..count {
            self.writer.clock.advance(Duration::from_secs(1));
            let act = act_of(RecordedAct::SignIn, None);
            recorder.ended(&act, Ended::Done).await.unwrap();
        }
        recorder.close().await.unwrap();
    }

    /// Joins `day`.
    async fn join(&self, day: &str) {
        self.closer
            .clock
            .set_wall_time(self.writer.clock.wall_time());
        let steps = steps_of(&self.closer, &self.store, OTHER_SERVER);
        close_open_chains(&steps, day).await.unwrap();
        join_day(&steps, day, &NothingCondemned).await.unwrap();
    }

    /// `count` days with 3 sign-ins each, all joined, and the sign-ins of the day after them;
    /// the days joined.
    async fn joined_days(&self, count: usize) -> Vec<String> {
        let mut days = Vec::new();
        for _ in 0..count {
            let day = self.today();
            self.sign_ins(3).await;
            self.writer.clock.advance(DAY);
            self.join(&day).await;
            days.push(day);
        }
        self.sign_ins(3).await;
        days
    }

    /// The names of the contents of the store.
    async fn contents(&self) -> Vec<ObjectName> {
        self.store.list("content/").await.unwrap()
    }

    /// Deletes the objects of `day`, as cleaning does, then `contents`.
    async fn remove(&self, day: &str, contents: Vec<ObjectName>) {
        let mut names = self.store.list(&format!("activity/{day}/")).await.unwrap();
        names.extend(contents);
        for name in names {
            self.store.delete(&name).await.unwrap();
        }
    }

    /// The page of `limit` records that `kept` reads.
    async fn try_page(&self, kept: &KeptSteps, limit: usize) -> Result<Page, Failure> {
        let now = self.writer.clock.wall_time();
        read_page_keeping(&self.store, kept, now, &Filters::default(), limit).await
    }

    /// As [`Log::try_page`], checked to be the page a reader that keeps nothing receives.
    async fn page(&self, kept: &KeptSteps, limit: usize) -> Page {
        let page = self.try_page(kept, limit).await.unwrap();
        let lists = self.store.take_lists();
        let whole = read_page(&self.store, &Filters::default(), limit).await;
        assert_eq!(page, whole.unwrap());
        self.store.take_lists();
        self.store.lists_were(lists);
        page
    }
}

/// The lists of a page after the first one, on a log with `count` days joined.
async fn lists_of_a_page(count: usize) -> (Vec<(String, usize)>, usize) {
    let log = Log::new();
    log.joined_days(count).await;
    let kept = KeptSteps::default();
    log.store.take_lists();
    log.page(&kept, 200).await;
    let first = log.store.take_lists();
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].0, "activity/");
    log.sign_ins(1).await;
    log.store.take_lists();
    log.store.take_reads();
    log.try_page(&kept, 5).await.unwrap();
    let lists = log.store.take_lists();
    (lists, log.store.take_reads().len())
}

#[tokio::test]
async fn prf_8_4_a_page_lists_as_much_with_10_days_joined_as_with_100() {
    let (few, few_reads) = lists_of_a_page(10).await;
    let (many, many_reads) = lists_of_a_page(100).await;
    let count = |lists: &[(String, usize)]| -> Vec<usize> {
        lists.iter().map(|(_, names)| *names).collect()
    };
    assert_eq!(count(&few), count(&many));
    assert_eq!(few_reads, many_reads);
    assert_eq!(many.len(), 1, "only the day not joined: {many:?}");
    assert!(many[0].0.starts_with("activity/2026-10-08/"), "{many:?}");
}

#[tokio::test]
async fn con_15_5_sto_8_2_a_page_gives_what_was_written_and_joined_since_the_one_before() {
    let log = Log::new();
    let kept = KeptSteps::default();
    assert_eq!(log.page(&kept, 200).await.records.len(), 0);
    for _ in 0..4 {
        let day = log.today();
        log.sign_ins(3).await;
        log.page(&kept, 200).await;
        log.sign_ins(2).await;
        log.page(&kept, 200).await;
        log.writer.clock.advance(DAY);
        log.page(&kept, 200).await;
        log.join(&day).await;
        log.page(&kept, 200).await;
    }
    // More days without a page than are listed one by one.
    log.joined_days(12).await;
    log.page(&kept, 200).await;
    log.store.take_lists();
    log.page(&kept, 200).await;
    assert_eq!(log.store.take_lists().len(), 1);
}

#[tokio::test]
async fn con_15_5_a_server_with_its_clock_ahead_is_read_across_midnight() {
    let log = Log::new();
    let kept = KeptSteps::default();
    // 23:59:57 of 2026-06-30 for the reader; the writer is 5 seconds ahead (STO-4.5).
    log.writer
        .clock
        .advance(Duration::from_secs(13 * 3_600 + 3_597 + 59 * 60));
    log.page(&kept, 200).await;
    let now = log.writer.clock.wall_time();
    log.writer.clock.advance(Duration::from_secs(5));
    log.sign_ins(1).await;
    let page = read_page_keeping(&log.store, &kept, now, &Filters::default(), 200).await;
    assert_eq!(log.today(), "2026-07-01");
    assert_eq!(page.unwrap().records.len(), 3);
}

#[tokio::test]
async fn con_15_5_the_first_record_of_a_day_stored_long_after_midnight_is_on_the_next_page() {
    let log = Log::new();
    let kept = KeptSteps::default();
    log.sign_ins(1).await;
    // 2026-07-01, a day without a record, whose first one is chosen before midnight.
    log.writer.clock.advance(DAY);
    log.page(&kept, 200).await;
    let written_at = log.writer.clock.wall_time();
    // Its page is read ten minutes into 2026-07-02, by a reader that knew the day and by one
    // that listed the whole log then.
    log.writer.clock.advance(Duration::from_mins(14 * 60 + 10));
    assert_eq!(log.today(), "2026-07-02");
    let since = KeptSteps::default();
    for kept in [&kept, &since] {
        assert_eq!(log.page(kept, 200).await.records.len(), 3);
    }
    let read_at = log.writer.clock.wall_time();
    // A slow store takes the record only now.
    log.writer.clock.set_wall_time(written_at);
    log.sign_ins(1).await;
    log.writer.clock.set_wall_time(read_at);
    for kept in [&kept, &since] {
        assert_eq!(log.page(kept, 200).await.records.len(), 6);
    }
}

#[tokio::test]
async fn sto_8_5_a_day_cleaning_removed_is_no_longer_given() {
    let log = Log::new();
    let days = log.joined_days(5).await;
    let kept = KeptSteps::default();
    let all = log.page(&kept, 200).await.records.len();
    log.remove(&days[0], Vec::new()).await;
    log.remove(&days[1], Vec::new()).await;
    let left = log.page(&kept, 200).await.records.len();
    assert_eq!((all, left), (30, 20));
    log.store.take_lists();
    log.page(&kept, 200).await;
    assert_eq!(log.store.take_lists().len(), 1);
}

#[tokio::test]
async fn sto_8_5_sto_9_7_a_day_removed_while_a_page_reads_it_is_not_damaged() {
    let log = Log::new();
    log.joined_days(1).await;
    let of_oldest = log.contents().await;
    let days = log.joined_days(3).await;
    let kept = KeptSteps::default();
    // The page of the newest records keeps those of the two days joined last.
    log.page(&kept, 5).await;
    // The day after the oldest goes with its contents, as when cleaning reaches it after the page
    // looked at the oldest one.
    let mut contents = log.contents().await;
    contents.retain(|name| !of_oldest.contains(name));
    log.remove(&days[0], contents).await;
    let page = log.try_page(&kept, 200).await.unwrap();
    let is_removed = |at: &str| at.starts_with(&days[0]);
    assert!(
        !page
            .records
            .iter()
            .any(|record| is_removed(record.at.as_str()))
    );
    assert!(page.records.len() > 10);
}

#[tokio::test]
async fn sto_3_7_a_part_absent_while_its_day_is_there_is_damaged() {
    let log = Log::new();
    let days = log.joined_days(1).await;
    log.remove("none", log.contents().await).await;
    let failure = log.try_page(&KeptSteps::default(), 200).await.unwrap_err();
    assert_eq!(failure.code_text(), "CYX_STO_CORRUPT");
    let joined = SequenceName::new(&format!("activity/{}/joined", days[0])).unwrap();
    let step = joined.step_object(StepNumber::FIRST).unwrap();
    log.store.delete(&step).await.unwrap();
    log.try_page(&KeptSteps::default(), 200).await.unwrap();
}
