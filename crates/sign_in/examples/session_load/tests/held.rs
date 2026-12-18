//! The row STO-12.14: requests on held sessions, and first requests.

use super::{running_ports, servers};
use crate::delayed_store::Requests;
use crate::held_row::{HeldTally, measure_held, verdict_of_held};

/// A first request of one list and two reads.
const FIRST: Requests = Requests {
    creates: 0,
    reads: 2,
    lists: 1,
    deletes: 0,
};

#[tokio::test]
async fn sto_12_14_requests_on_held_sessions_make_no_storage_request_and_first_ones_at_most_3_reads()
 {
    let ports = running_ports();
    let servers = servers(&ports, 2);
    let tally = measure_held(&servers[0], &servers[1], (7, 10)).await;
    assert!(tally.failed.is_empty(), "{:?}", tally.failed);
    assert_eq!(tally.first.len(), 7);
    assert_eq!(tally.held.len(), 70);
    assert!(tally.held.iter().all(|requests| requests.total() == 0));
    assert!(tally.first.iter().all(|requests| requests.reading() <= 3));
    assert!(tally.first.iter().all(|requests| requests.creates == 0));
    let row = verdict_of_held(&tally, (7, 70));
    assert!(row.failures.is_empty(), "{row:?}");
}

#[test]
fn sto_12_14_no_storage_request_and_3_reads_pass() {
    let tally = HeldTally {
        first: vec![FIRST; 2],
        held: vec![Requests::default(); 20],
        failed: Vec::new(),
    };
    let row = verdict_of_held(&tally, (2, 20));
    assert_eq!(row.id, "STO-12.14");
    assert!(row.failures.is_empty());
    assert_eq!(
        row.measured,
        "STO-12.14 measured: 20 requests on held sessions, 0 storage requests; 2 first requests, at most 3 reads each (4 reads and 2 lists in all)"
    );
}

#[test]
fn sto_12_14_a_storage_request_on_a_held_session_fails() {
    let one_read = Requests {
        reads: 1,
        ..Requests::default()
    };
    let tally = HeldTally {
        first: vec![FIRST],
        held: vec![Requests::default(), one_read],
        failed: Vec::new(),
    };
    let row = verdict_of_held(&tally, (1, 2));
    assert_eq!(
        row.failures,
        ["1 requests on held sessions with a storage request"]
    );
}

#[test]
fn sto_12_14_a_first_request_of_4_reads_or_a_write_fails() {
    let four = Requests { reads: 3, ..FIRST };
    let write = Requests {
        creates: 1,
        reads: 1,
        lists: 1,
        deletes: 0,
    };
    let tally = HeldTally {
        first: vec![FIRST, four, write],
        held: Vec::new(),
        failed: Vec::new(),
    };
    let row = verdict_of_held(&tally, (3, 0));
    assert_eq!(
        row.failures,
        ["2 first requests with more than 3 reads or a write"]
    );
}

#[test]
fn sto_12_14_a_request_that_failed_or_is_missing_fails_with_its_code() {
    let tally = HeldTally {
        first: vec![FIRST],
        held: Vec::new(),
        failed: vec!["CYX_SIGN_REQUIRED".to_owned()],
    };
    let row = verdict_of_held(&tally, (1, 10));
    assert_eq!(
        row.failures,
        [
            "0 requests on held sessions measured, not 10",
            "1 requests failed"
        ]
    );
    assert_eq!(
        row.details,
        ["STO-12.14 failed: 1 requests with CYX_SIGN_REQUIRED"]
    );
}
