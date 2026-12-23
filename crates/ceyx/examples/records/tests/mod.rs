//! The tests of the records (PRF-8): the data and the counts, on data small enough for a test,
//! and how a value is made of its runs and printed.

use std::sync::Arc;
use std::time::Duration;

use ceyx_clock_and_randomness::{SystemClock, new_identifier};
use ceyx_crypto::SystemRandomness;
use ceyx_index::library::LibraryIndex;
use ceyx_library::entry::read_entry;
use ceyx_storage::store::ObjectStore;

use crate::counts::{count_requests, memory_per_item};
use crate::data::DataSize;
use crate::day::day_closes;
use crate::heaviest::heaviest_word;
use crate::library_data::LibraryData;
use crate::measured::{Measured, RUNS, percentile_95};
use crate::opened::{Ports, open_server};
use crate::store_copy::copy;

/// Data of the form of the records, small: 3 personal folders and 40 shared ones of 5 items, 10
/// of them in one.
async fn small() -> LibraryData {
    let size = DataSize {
        people: 3,
        shared: 40,
        in_each: 5,
    };
    LibraryData::of(size, 10).await.unwrap()
}

/// How many objects `data` holds under `prefix`.
async fn objects(data: &LibraryData, prefix: &str) -> usize {
    data.store.list(prefix).await.unwrap().len()
}

/// A new folder of this machine.
fn new_folder() -> std::path::PathBuf {
    let name = new_identifier(&SystemClock, &SystemRandomness).unwrap();
    let folder = std::env::temp_dir().join(format!("records-test-{}", name.hyphenated()));
    std::fs::create_dir(&folder).unwrap();
    folder
}

#[tokio::test]
async fn prf_8_4_the_data_has_its_items_and_one_large_folder() {
    let data = small().await;
    assert_eq!((data.items, data.entries.len()), (3 * 5 + 40 * 5, 190));
    // The acts write 3 steps of a personal item: its import, its description and its tags.
    assert_eq!(objects(&data, "entries/").await, 3 * 5 * 3 + 200);
    assert_eq!(data.folders.len(), 38);
    assert!(!data.folders.contains(&data.large));
    let mut in_large = 0;
    for name in data.store.list("entries/").await.unwrap() {
        let id = name.as_str().split('/').nth(1).unwrap();
        let id = ceyx_contracts::document::Identifier::parse(id).unwrap();
        let state = read_entry(data.store, &id).await.unwrap().unwrap().state;
        in_large += usize::from(state.folder == data.large);
    }
    assert_eq!(in_large, 10);
}

#[tokio::test(flavor = "multi_thread")]
async fn prf_8_2_without_a_store_the_data_is_copied_to_a_folder() {
    let data = small().await;
    let folder = new_folder();
    let ports = Ports {
        clock: Arc::new(SystemClock),
        randomness: Arc::new(SystemRandomness),
    };
    let text = format!("[storage]\nfolder = '{}'\n", folder.display());
    let opened = open_server(&text, &ports, &|_| None).await.unwrap();
    let entries = objects(&data, "entries/").await;
    copy(data.store, &opened.store).await.unwrap();
    let copied = opened.store.list("entries/").await.unwrap();
    assert_eq!(copied.len(), entries);
    std::fs::remove_dir_all(folder).unwrap();
}

#[tokio::test]
async fn prf_1_15_the_day_of_the_data_is_closed_once_in_each_run() {
    let data = small().await;
    let measured = day_closes(data.store, &SystemClock, &SystemRandomness).await;
    let line = measured.unwrap().line();
    assert!(line.starts_with("activity.day_close "), "{line}");
    assert_eq!(
        line.split_once(" runs ").unwrap().1.split(' ').count(),
        RUNS
    );
    // Only what the last run wrote is left.
    assert_eq!(objects(&data, "activity/digests/").await, 1);
    assert_eq!(objects(&data, "work/day_close/").await, 1);
}

#[tokio::test]
async fn prf_8_2_prf_8_3_the_counts_are_the_same_on_every_run() {
    let mut runs = Vec::new();
    for _ in 0..2 {
        let data = small().await;
        let index = LibraryIndex::new();
        index.rebuild(data.store, data.server.forms).await.unwrap();
        let memory = memory_per_item("index.memory_per_item", &data, &index);
        let mut lines = vec![memory.unwrap().line()];
        let requests = count_requests(&data).await.unwrap();
        assert!(requests.iter().all(|count| count.value() > 0.0));
        lines.extend(requests.iter().map(Measured::line));
        runs.push(lines);
    }
    assert_eq!(
        runs[0].len(),
        15,
        "the memory and the 14 acts of the library"
    );
    assert_eq!(runs[0], runs[1]);
}

#[tokio::test]
async fn prf_8_4_the_heaviest_search_finds_the_word_of_the_most_items() {
    let data = small().await;
    let index = LibraryIndex::new();
    index.rebuild(data.store, data.server.forms).await.unwrap();
    let (word, found) = heaviest_word(&data, &index).unwrap();
    assert!(!word.is_empty() && found > 1, "{word} in {found}");
}

#[test]
fn prf_8_3_a_time_is_the_median_of_its_runs_and_every_run_is_printed() {
    let runs = [30, 10, 900, 20, 40].map(Duration::from_millis);
    assert_eq!(runs.len(), RUNS);
    let measured = Measured::times("act.move", &runs);
    let line = "act.move 30.000 ms runs 30.000 10.000 900.000 20.000 40.000";
    assert_eq!(measured.line(), line, "the slow run is not hidden");
    assert!(Measured::times("act.move", &[]).value().is_nan());
}

#[test]
fn prf_8_4_a_run_of_requests_is_its_95th_percentile() {
    let times: Vec<Duration> = (1..=100).rev().map(Duration::from_millis).collect();
    assert_eq!(percentile_95(times), Duration::from_millis(95));
    assert_eq!(
        percentile_95(vec![Duration::from_millis(7)]),
        Duration::from_millis(7)
    );
    assert_eq!(percentile_95(Vec::new()), Duration::ZERO);
}

#[test]
fn prf_8_3_the_fixed_work_is_the_slower_of_its_two_times() {
    let (fast, slow) = (Duration::from_millis(200), Duration::from_millis(300));
    assert_eq!(
        Measured::fixed_work(fast, slow).line(),
        "fixed_work 300.000 ms runs 200.000 300.000"
    );
    assert_eq!(
        Measured::fixed_work(slow, fast).line(),
        "fixed_work 300.000 ms runs 300.000 200.000"
    );
}
