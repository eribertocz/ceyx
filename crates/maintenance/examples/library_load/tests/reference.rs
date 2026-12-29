//! The start of the reference beside that of the new program, and the processor of the machine.

use std::time::Duration;

use super::run;
use crate::data::DataSize;
use crate::items::ItemSize;
use crate::library_rows::{measure_reference, write_data};
use crate::processor::{line_of, processor_line, processor_time, time_of};
use crate::reference::{AskedStart, Reference, StartTime};
use crate::report::Row;

/// The name of the object of a snapshot.
const SNAPSHOT: &str = "content/630dcd2966c4336691125448bbb25b4ff412a49c732db2c8abc1b8581bd710dd/0";

/// `words` as the arguments of the program.
fn arguments(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

/// The row of the start beside the reference `program`, or without one, on a little data.
async fn beside(program: Option<&str>) -> Row {
    let size = DataSize {
        people: 1,
        shared: 2,
        in_each: 1,
    };
    let reference = program.map(|program| Reference {
        program: program.into(),
        prefix: "load-invented".to_owned(),
    });
    let written = write_data(size, ItemSize::Reference).await;
    let rows = measure_reference(&run().beside(reference), written, 1).await;
    let named = |row: &Row| row.name == "STO-12.7 beside the reference";
    rows.into_iter().find(named).unwrap()
}

#[test]
fn sto_12_7_a_start_answers_one_line_that_is_read_back() {
    let time = StartTime {
        ready: Duration::from_millis(16_240),
        processor: Some(Duration::from_millis(38_120)),
    };
    let unknown = StartTime {
        processor: None,
        ..time
    };
    assert_eq!(time.line(), "start 16240 38120");
    assert_eq!(time.told(), "16.2 s, with 38.1 s of the processor");
    assert_eq!(unknown.line(), "start 16240 -");
    for time in [time, unknown] {
        assert_eq!(
            StartTime::of_answer(&format!("{}\n", time.line())),
            Some(time)
        );
    }
    for answer in [
        "",
        "start 1",
        "ok 1 2",
        "start 1 2 3",
        "start x 2",
        "start 1 x",
    ] {
        assert_eq!(StartTime::of_answer(answer), None, "{answer}");
    }
}

#[test]
fn sto_12_7_the_program_is_asked_for_one_start_by_its_arguments() {
    assert_eq!(AskedStart::of(&[]).unwrap(), None);
    let asked = AskedStart::of(&arguments(&["start", "load-invented", "library", SNAPSHOT]));
    assert_eq!(asked.unwrap().unwrap().prefix, "load-invented");
    let wrong: [&[&str]; 4] = [
        &["start"],
        &["other", "load-invented", "library", SNAPSHOT],
        &["start", "load-invented", "library", "content/63/0"],
        &["start", "load-invented", "library", "630dcd"],
    ];
    for words in wrong {
        assert!(AskedStart::of(&arguments(words)).is_err(), "{words:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn sto_12_7_prf_8_3_a_run_without_a_reference_says_so_and_one_that_does_not_start_fails() {
    let without = beside(None).await;
    assert!(without.failures.is_empty());
    assert_eq!(
        without.measured,
        "no reference: CEYX_LOAD_REFERENCE is not set"
    );
    let absent = beside(Some("/invented/reference")).await;
    assert_eq!(absent.failures, ["the reference starts"]);
}

#[test]
fn sto_12_7_the_processor_and_its_cores_are_told() {
    let processors = "processor\t: 0\nmodel name\t: Invented CPU @ 2.60GHz\ncache size\t: 1 KB\n";
    assert_eq!(
        line_of(processors, 4),
        "processor: Invented CPU @ 2.60GHz, 4 cores"
    );
    let unnamed = format!("processor: {}, 2 cores", std::env::consts::ARCH);
    assert_eq!(line_of("", 2), unnamed);
    assert!(processor_line().starts_with("processor: "));
}

#[test]
fn sto_12_7_the_time_of_the_processor_is_read_where_the_system_says_it() {
    let statistics = "7 (a (b) c) S 1 2 3 4 5 6 7 8 9 10 150 25 0 0 20 0 1 0 99";
    assert_eq!(time_of(statistics), Some(Duration::from_millis(1_750)));
    assert_eq!(time_of("7 (a) S 1"), None);
    assert_eq!(processor_time().is_some(), cfg!(target_os = "linux"));
}
