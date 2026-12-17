//! The row STO-12.12: two servers renewing one session at once; the claimant stopped.

use std::sync::Arc;
use std::time::Duration;

use super::{running_ports, servers};
use crate::installation::Installation;
use crate::renewal_cases::{AtOnce, Stopped};
use crate::renewal_row::{RenewalTally, measure_renewals, verdict_of_renewals};

/// A case at once with one renewal.
const ONE_RENEWAL: AtOnce = AtOnce {
    refreshes: 1,
    generation: Some(2),
};

/// A case stopped taken over after `seconds`.
const fn taken_over(seconds: u64) -> Stopped {
    Stopped {
        claimant_refreshes: 1,
        refreshes: 1,
        waited: Some(Duration::from_secs(seconds)),
        generation: Some(2),
    }
}

/// The tally of `at_once` and `stopped`.
fn tally(at_once: Vec<AtOnce>, stopped: Vec<Stopped>) -> RenewalTally {
    RenewalTally {
        at_once: at_once.into_iter().map(Ok).collect(),
        stopped: stopped.into_iter().map(Ok).collect(),
    }
}

#[tokio::test]
async fn sto_12_12_two_servers_renewing_one_session_at_once_give_one_renewal_each_time() {
    let ports = running_ports();
    let servers = servers(&ports, 2);
    let installation = Arc::new(Installation::new().unwrap());
    let tally = measure_renewals(&servers[0], &servers[1], &installation, (12, 0)).await;
    assert_eq!(tally.at_once.len(), 12);
    for case in &tally.at_once {
        assert_eq!(case, &Ok(ONE_RENEWAL));
    }
    let row = verdict_of_renewals(&tally, (12, 0));
    assert!(row.failures.is_empty(), "{row:?}");
}

#[tokio::test]
async fn sto_12_12_a_claimant_stopped_is_taken_over_by_the_other_server_after_30_seconds() {
    let ports = running_ports();
    let servers = servers(&ports, 2);
    let installation = Arc::new(Installation::new().unwrap());
    let tally = measure_renewals(&servers[0], &servers[1], &installation, (0, 3)).await;
    assert_eq!(tally.stopped.len(), 3);
    for case in &tally.stopped {
        let case = case.as_ref().unwrap();
        assert_eq!((case.claimant_refreshes, case.refreshes), (1, 1));
        assert_eq!(case.generation, Some(2));
        let waited = case.waited.unwrap();
        assert!(waited >= Duration::from_secs(30), "{waited:?}");
        assert!(waited < Duration::from_secs(32), "{waited:?}");
    }
    let row = verdict_of_renewals(&tally, (0, 3));
    assert!(row.failures.is_empty(), "{row:?}");
}

#[test]
fn sto_12_12_every_case_with_one_renewal_passes() {
    let row = verdict_of_renewals(&tally(vec![ONE_RENEWAL; 3], vec![taken_over(30)]), (3, 1));
    assert_eq!(row.id, "STO-12.12");
    assert!(row.failures.is_empty());
    assert_eq!(
        row.measured,
        "STO-12.12 measured: 3 at once, 3 with one renewal; 1 stopped, 1 taken over after 30000 to 30000 ms"
    );
}

#[test]
fn sto_12_12_two_renewals_at_once_fail() {
    let twice = AtOnce {
        refreshes: 2,
        generation: Some(3),
    };
    let row = verdict_of_renewals(&tally(vec![ONE_RENEWAL, twice], vec![]), (2, 0));
    assert_eq!(
        row.failures,
        ["1 cases at once without exactly one renewal"]
    );
}

#[test]
fn sto_12_12_a_session_ended_at_once_fails() {
    let ended = AtOnce {
        refreshes: 1,
        generation: None,
    };
    let row = verdict_of_renewals(&tally(vec![ended], vec![]), (1, 0));
    assert_eq!(
        row.failures,
        ["1 cases at once without exactly one renewal"]
    );
}

#[test]
fn sto_12_12_a_claim_taken_over_before_30_seconds_or_never_fails() {
    let never = Stopped {
        waited: None,
        refreshes: 0,
        generation: Some(1),
        ..taken_over(0)
    };
    let row = verdict_of_renewals(&tally(vec![], vec![taken_over(29), never]), (0, 2));
    assert_eq!(
        row.failures,
        ["2 cases stopped without one renewal by the other server after 30 s"]
    );
}

#[test]
fn sto_12_12_a_case_that_failed_or_is_missing_fails_with_its_code() {
    let mut tally = tally(vec![ONE_RENEWAL], vec![]);
    tally.at_once.push(Err("CYX_STO_UNAVAILABLE".to_owned()));
    let row = verdict_of_renewals(&tally, (3, 1));
    assert_eq!(
        row.failures,
        [
            "2 cases at once measured, not 3",
            "0 cases stopped measured, not 1",
            "1 cases at once without exactly one renewal",
        ]
    );
    assert_eq!(
        row.details,
        ["STO-12.12 failed: 1 cases with CYX_STO_UNAVAILABLE"]
    );
}
