//! The verdicts of STO-12.3 and STO-12.4 on invented tallies (STO-12.2).

use std::time::Duration;

use crate::delayed_store::Requests;
use crate::verdict::{AuthorTally, LoadTally, SavedEdit, verdict_of_requests, verdict_of_saves};

/// An edit saved by an author on `server`, the `answer`-th answered there.
fn saved(key: &str, server: usize, answer: u64) -> SavedEdit {
    SavedEdit {
        key: key.to_owned(),
        server,
        answer,
    }
}

/// An author of draft `draft`, shared or not, with its saved edits.
fn author(number: usize, draft: usize, shared: bool, saved: Vec<SavedEdit>) -> AuthorTally {
    AuthorTally {
        number,
        draft,
        shared,
        saved,
        conflicts: 0,
        conflicts_after_lost: 0,
        failures: Vec::new(),
        save_times: vec![Duration::from_millis(80); 20],
        requests: Requests::default(),
    }
}

/// A run where everything holds: author 3 alone on draft 0; authors 46 and 47 share draft 1,
/// on servers 0 and 1, and author 47 met one conflict.
fn good_run() -> LoadTally {
    let mut sharing = author(47, 1, true, vec![saved("c", 1, 1)]);
    sharing.conflicts = 1;
    LoadTally {
        authors: vec![
            author(3, 0, false, vec![saved("a1", 2, 1), saved("a2", 2, 2)]),
            author(46, 1, true, vec![saved("b1", 0, 1), saved("b2", 0, 2)]),
            sharing,
        ],
        stored_keys: vec![
            vec!["a1".to_owned(), "a2".to_owned()],
            vec!["b1".to_owned(), "c".to_owned(), "b2".to_owned()],
        ],
        failures: Vec::new(),
    }
}

#[test]
fn sto_12_3_a_run_where_every_must_be_holds_passes() {
    let row = verdict_of_saves(&good_run());
    assert!(row.failures.is_empty(), "{:?}", row.failures);
    assert_eq!(
        row.measured,
        "STO-12.3 measured: 5 saves, 1 conflicts, 0 lost answers, p95 80 ms"
    );
}

#[test]
fn sto_12_3_an_edit_saved_but_missing_fails_the_row() {
    let mut run = good_run();
    run.stored_keys[0].pop();
    let row = verdict_of_saves(&run);
    assert_eq!(row.failures, ["no edit lost: 1 lost"]);
}

#[test]
fn sto_12_3_an_edit_saved_twice_fails_the_row() {
    let mut run = good_run();
    run.stored_keys[0].push("a2".to_owned());
    let row = verdict_of_saves(&run);
    assert_eq!(row.failures, ["none applied twice: 1 applied twice"]);
}

#[test]
fn sto_12_3_edits_out_of_the_order_of_their_answers_fail_the_row() {
    let mut run = good_run();
    run.stored_keys[1] = vec!["b2".to_owned(), "c".to_owned(), "b1".to_owned()];
    let row = verdict_of_saves(&run);
    assert_eq!(
        row.failures,
        ["every edit in the order it was answered on its server: 1 out of order"]
    );
}

#[test]
fn sto_12_3_an_edit_in_a_draft_without_its_answer_fails_the_row() {
    let mut run = good_run();
    run.stored_keys[1].push("never answered".to_owned());
    let row = verdict_of_saves(&run);
    assert_eq!(
        row.failures,
        ["no edit not answered saved in a draft: 1 found"]
    );
}

#[test]
fn sto_12_3_a_conflict_on_author_3_fails_the_row() {
    let mut run = good_run();
    run.authors[0].conflicts = 1;
    let row = verdict_of_saves(&run);
    assert_eq!(
        row.failures,
        ["conflict only on the shared draft: 1 on authors 1 to 45"]
    );
}

#[test]
fn sto_12_3_a_conflict_after_an_unclear_create_fails_the_row() {
    let mut run = good_run();
    run.authors[2].conflicts_after_lost = 1;
    let row = verdict_of_saves(&run);
    assert_eq!(
        row.failures,
        ["conflict never from a lost answer: 1 after a lost answer"]
    );
}

#[test]
fn sto_12_3_a_95th_percentile_of_201_ms_fails_the_row() {
    let mut run = good_run();
    run.authors[0].save_times = vec![Duration::from_millis(201); 60];
    let row = verdict_of_saves(&run);
    assert_eq!(
        row.failures,
        ["saving under 200 ms at the 95th percentile: 201 ms"]
    );
}

#[test]
fn sto_12_3_a_failure_of_the_store_fails_the_row_with_its_code() {
    let mut run = good_run();
    run.authors[1].failures = vec!["CYX_STO_UNAVAILABLE".to_owned()];
    let row = verdict_of_saves(&run);
    assert_eq!(
        row.failures,
        ["no failure of the store: 1 failed (CYX_STO_UNAVAILABLE)"]
    );
}

#[test]
fn sto_12_2_sto_12_3_every_must_be_that_does_not_hold_is_named() {
    let mut run = good_run();
    run.stored_keys[0] = vec!["a1".to_owned(), "a1".to_owned()];
    run.authors[0].conflicts = 2;
    run.authors[2].conflicts_after_lost = 1;
    run.authors[0].save_times = vec![Duration::from_millis(201); 60];
    let row = verdict_of_saves(&run);
    assert_eq!(
        row.failures,
        [
            "no edit lost: 1 lost",
            "none applied twice: 1 applied twice",
            "conflict only on the shared draft: 2 on authors 1 to 45",
            "conflict never from a lost answer: 1 after a lost answer",
            "saving under 200 ms at the 95th percentile: 201 ms",
        ]
    );
}

/// A run of 10 saved edits whose requests are `creates` "create" and `reads` "read".
fn run_with_requests(creates: u64, reads: u64) -> LoadTally {
    let mut run = good_run();
    let saved: Vec<SavedEdit> = (1..=10).map(|n| saved(&format!("k{n}"), 2, n)).collect();
    run.stored_keys = vec![saved.iter().map(|edit| edit.key.clone()).collect()];
    run.authors = vec![author(3, 0, false, saved)];
    run.authors[0].requests = Requests {
        creates,
        reads,
        bytes_sent: 1_000,
        bytes_received: 400,
        ..Requests::default()
    };
    run
}

#[test]
fn sto_12_4_12_requests_for_10_saved_edits_alone_on_a_draft_pass() {
    let row = verdict_of_requests(&run_with_requests(11, 1));
    assert!(row.failures.is_empty(), "{:?}", row.failures);
    assert_eq!(
        row.measured,
        "STO-12.4 measured: 12 requests, 10 saved edits, 1.20 per saved edit alone on a draft, \
         no per saved edit on the shared draft, 1000 bytes sent, 400 bytes received"
    );
    assert_eq!(
        row.details,
        [
            "STO-12.4 author 3 per hour: 132 create, 12 read, 0 list, 0 delete; \
          12000 bytes sent, 4800 bytes received"
        ]
    );
}

#[test]
fn sto_12_4_1_21_requests_per_saved_edit_alone_on_a_draft_fail() {
    let mut run = run_with_requests(110, 11);
    let saved: Vec<SavedEdit> = (1..=100).map(|n| saved(&format!("k{n}"), 2, n)).collect();
    run.stored_keys = vec![saved.iter().map(|edit| edit.key.clone()).collect()];
    run.authors[0].saved = saved;
    let row = verdict_of_requests(&run);
    assert_eq!(
        row.failures,
        ["at most 1.2 requests per saved edit for the authors alone on their draft: 1.21"]
    );
}

#[test]
fn sto_12_4_the_requests_of_the_shared_draft_are_reported_not_judged() {
    let mut run = run_with_requests(11, 1);
    let mut sharing = author(46, 1, true, vec![saved("s1", 0, 1), saved("s2", 0, 2)]);
    sharing.requests = Requests {
        creates: 4,
        reads: 6,
        ..Requests::default()
    };
    run.authors.push(sharing);
    run.stored_keys.push(vec!["s1".to_owned(), "s2".to_owned()]);
    let row = verdict_of_requests(&run);
    assert!(row.failures.is_empty(), "{:?}", row.failures);
    assert_eq!(
        row.measured,
        "STO-12.4 measured: 22 requests, 12 saved edits, 1.20 per saved edit alone on a draft, \
         5.00 per saved edit on the shared draft, 1000 bytes sent, 400 bytes received"
    );
    assert_eq!(row.details.len(), 2);
}

#[test]
fn sto_12_3_a_failure_of_the_store_outside_the_saves_fails_the_row() {
    let mut run = good_run();
    run.failures = vec!["CYX_STO_CORRUPT".to_owned()];
    let row = verdict_of_saves(&run);
    assert_eq!(
        row.failures,
        ["no failure of the store: 1 failed (CYX_STO_CORRUPT)"]
    );
}
