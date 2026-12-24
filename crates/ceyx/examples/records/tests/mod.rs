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
use crate::day::{Before, DAY_CLOSE, close_day, printed_time};
use crate::heaviest::heaviest_word;
use crate::library_data::LibraryData;
use crate::measured::{Measured, REQUESTS, RUNS, measurer, median, percentile_95};
use crate::opened::{Ports, open_server};
use crate::programs::{Program, in_turns, programs, side_by_side};
use crate::starts::{STARTS, Starts, starts_of};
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

/// This program, and the reference.
fn both() -> [Program; 2] {
    [
        Program::Reference("/invented/reference".into()),
        Program::New("/invented/new".into()),
    ]
}

#[tokio::test]
async fn prf_1_15_the_day_of_the_data_is_closed_again_once_it_is_undone() {
    let data = small().await;
    let held = data.store.list("").await.unwrap();
    let before = Before::of(data.store).await.unwrap();
    for _ in 0..2 {
        before.restore(data.store).await.unwrap();
        let took = close_day(data.store, &SystemClock, &SystemRandomness).await;
        assert!(took.unwrap() > Duration::ZERO);
        assert_eq!(objects(&data, "activity/digests/").await, 1);
        assert_eq!(objects(&data, "work/day_close/").await, 1);
    }
    before.restore(data.store).await.unwrap();
    let left = data.store.list("").await.unwrap();
    // The contents of the joined day may stay: they are named by what they hold.
    let kept = left.iter().filter(|name| !held.contains(name));
    assert!(
        kept.clone()
            .all(|name| name.as_str().starts_with("content/")),
        "{:?}",
        kept.collect::<Vec<_>>()
    );
}

#[test]
fn prf_8_3_the_time_of_a_close_is_read_as_it_is_printed() {
    let time = Duration::from_micros(47_774_712);
    let [_, new] = both();
    let line = Measured::times(&new, DAY_CLOSE, &[time]).line();
    assert_eq!(printed_time(&format!("a word\n{line}\n")), Some(time));
    for wrong in [
        "",
        "records: CYX_STO_UNAVAILABLE",
        "activity.day_close NaN ms runs NaN",
        "activity.day_close 47 s runs 47",
        "act.move 47.000 ms runs 47.000",
    ] {
        assert_eq!(printed_time(wrong), None, "{wrong}");
    }
}

#[tokio::test]
async fn prf_8_3_the_reference_and_the_new_program_are_measured_in_turns() {
    let mut order = Vec::new();
    let programs = both();
    let measures = in_turns(&programs, RUNS, async |turn| {
        order.push(turn.program.prefix());
        Ok(turn.number)
    });
    let measures = measures.await.unwrap();
    let (reference, new) = ("reference.", "");
    assert_eq!(
        order,
        [
            reference, new, new, reference, reference, new, new, reference, reference, new
        ]
    );
    assert_eq!(measures, [[0, 3, 4, 7, 8], [1, 2, 5, 6, 9]]);
}

#[tokio::test]
async fn prf_8_3_a_reference_that_does_not_run_ends_the_measurement() {
    let pair = both();
    let measured = in_turns(&pair, RUNS, async |turn| match turn.program {
        Program::New(_) => Ok(()),
        Program::Reference(_) => Err("no server is ready".to_owned()),
    });
    let wrong = measured.await.unwrap_err();
    assert_eq!(wrong, "the reference: no server is ready");
    let folder = new_folder();
    assert!(programs(Some(folder.join("reference"))).is_err());
    let there = folder.join("built");
    std::fs::write(&there, "").unwrap();
    let found = programs(Some(there.clone())).unwrap();
    assert_eq!(found[0].executable(), there);
    assert_eq!(found.len(), 2);
    std::fs::remove_dir_all(folder).unwrap();
    let alone = programs(None).unwrap();
    assert!(matches!(alone.as_slice(), [Program::New(_)]), "{alone:?}");
}

#[test]
fn prf_8_3_a_time_of_the_reference_is_printed_under_its_own_name() {
    let [reference, new] = both();
    let runs = [Duration::from_millis(7)];
    assert_eq!(
        Measured::times(&reference, "act.move", &runs).line(),
        "reference.act.move 7.000 ms runs 7.000"
    );
    assert_eq!(
        Measured::times(&new, "act.move", &runs).line(),
        "act.move 7.000 ms runs 7.000"
    );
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
    let [_, new] = both();
    let measured = Measured::times(&new, "act.move", &runs);
    let line = "act.move 30.000 ms runs 30.000 10.000 900.000 20.000 40.000";
    assert_eq!(measured.line(), line, "the slow run is not hidden");
    assert!(Measured::times(&new, "act.move", &[]).value().is_nan());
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
fn prf_8_4_the_median_told_beside_a_run_is_the_one_of_its_starts() {
    let starts = [90, 40, 95, 41, 42].map(Duration::from_millis);
    assert_eq!(median(&starts), Duration::from_millis(42));
    assert_eq!(median(&[]), Duration::ZERO);
}

#[test]
fn prf_8_4_a_run_whose_requests_come_at_once_passes_no_limit_of_a_person() {
    use ceyx_clock_and_randomness::Clock;
    use ceyx_limits::{PersonKey, RequestLimiter, RequestLimits, Requester};
    // The limit of the configuration of the installation, and every server a whole run leaves on
    // one store, each taken for a running one: those of the two starts, of what is read and of what
    // is changed, the two that rest, and the last that closed the day.
    let limits = RequestLimits {
        person: 10_000,
        program: 1,
    };
    let servers = u32::try_from(4 * 2 * RUNS + 3).unwrap();
    let limiter = RequestLimiter::new(limits);
    let now = SystemClock.monotonic();
    for record in ["folder.first_page", "act.rename", "act.move", "act.share"] {
        let subject = measurer(record);
        assert!(!subject.contains('.'), "{subject}: no provider signs it in");
        let person = Requester::Person(PersonKey::new("invented", &subject));
        // An act reads the item first.
        for _ in 0..2 * REQUESTS {
            let servers = servers.try_into().unwrap();
            limiter.count(&person, now, servers).unwrap();
        }
    }
}

#[tokio::test]
async fn prf_8_3_no_program_starts_in_a_block_of_its_own() {
    let programs = both();
    let mut order = Vec::new();
    let starts = starts_of(&programs, async |turn| {
        order.push(turn.program.prefix());
        // A machine that is slow for a while: both programs must feel it.
        let slow = (40..60).contains(&turn.number);
        Ok(Duration::from_millis(if slow { 900 } else { 40 }))
    });
    let starts = starts.await.unwrap();
    assert_eq!(order.len(), 2 * RUNS * STARTS);
    for pair in order.chunks(2) {
        assert_ne!(pair[0], pair[1], "a start of one, then one of the other");
    }
    let (slow, fast) = (Duration::from_millis(900), Duration::from_millis(40));
    for of_one in &starts {
        assert_eq!(of_one.runs(), [fast, slow, fast, fast, fast]);
    }
}

#[test]
fn prf_8_3_the_starts_told_say_the_folder_and_the_first_and_the_last_ones() {
    let [reference, _] = both();
    let mut times = vec![Duration::from_millis(40); 2 * STARTS];
    times[4] = Duration::from_millis(700);
    let starts = Starts::from(times);
    assert_eq!(
        starts.told(&reference),
        "reference.start.empty in /invented: the medians of its runs 40 40 ms; its first 5 starts \
         700 ms, its last 5 40 ms"
    );
}

#[test]
fn prf_8_3_the_programs_are_measured_from_one_folder() {
    let folder = new_folder();
    let (here, there) = (folder.join("built"), folder.join("elsewhere"));
    std::fs::create_dir(&there).unwrap();
    std::fs::write(&here, "the new one").unwrap();
    std::fs::write(there.join("built"), "the reference").unwrap();
    let programs = vec![
        Program::Reference(there.join("built")),
        Program::New(here.clone()),
    ];
    let copies = side_by_side(programs, &folder.join("programs")).unwrap();
    let held = |program: &Program| std::fs::read_to_string(program.executable()).unwrap();
    assert_eq!(held(&copies[0]), "the reference");
    assert_eq!(held(&copies[1]), "the new one");
    assert!(matches!(
        copies[..],
        [Program::Reference(_), Program::New(_)]
    ));
    let parents: Vec<_> = copies
        .iter()
        .map(|copy| copy.executable().parent())
        .collect();
    assert_eq!(parents[0], parents[1]);
    let gone = vec![Program::New(folder.join("gone"))];
    assert!(side_by_side(gone, &folder.join("programs")).is_err());
    std::fs::remove_dir_all(folder).unwrap();
}
