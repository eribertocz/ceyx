//! The clock of the store (STO-4.5, STO-4.14).

use std::time::Duration;

use super::code_and_wait;
use super::s3_neighbor::{Neighbor, START, Script, keys, rig};

/// The outcome of `check_clock` against a neighbor that answers 404 with `headers`, the clock
/// `offset` after [`START`], with the path read.
async fn check(
    headers: Vec<(&'static str, &'static str)>,
    offset: Duration,
) -> (Result<Duration, (&'static str, Option<u32>)>, String) {
    let mut neighbor = Neighbor::start(vec![Script::Answer(404, headers, Vec::new())]).await;
    let start = START + i128::try_from(offset.as_nanos()).unwrap();
    let rig = rig(&neighbor, keys(), vec![3; 10], start);
    let outcome = rig
        .store
        .check_clock()
        .await
        .map_err(|failure| code_and_wait(&failure));
    (outcome, neighbor.next_request().await.path)
}

#[tokio::test]
async fn sto_4_5_sto_4_14_the_difference_of_the_clocks() {
    let date = vec![("date", "Thu, 10 Dec 2026 09:00:00 GMT")];
    let (outcome, path) = check(date.clone(), Duration::from_secs(4)).await;
    assert_eq!(outcome, Ok(Duration::from_secs(4)));
    assert!(path.starts_with("/ceyx/site/proof/"));
    assert!(path.ends_with("-absent"));
    assert_eq!(path.len(), "/ceyx/site/proof/".len() + 32 + "-absent".len());
    let (outcome, _) = check(date.clone(), Duration::from_secs(5)).await;
    assert_eq!(outcome, Ok(Duration::from_secs(5)));
    let (outcome, _) = check(date, Duration::from_secs(6)).await;
    assert_eq!(outcome, Err(("CYX_STO_CLOCK_SKEW", Some(60))));
}

#[tokio::test]
async fn sto_4_14_a_date_absent_or_not_imf_fixdate_is_not_supported() {
    for headers in [Vec::new(), vec![("date", "2026-12-10")]] {
        let (outcome, _) = check(headers, Duration::from_secs(4)).await;
        assert_eq!(outcome, Err(("CYX_STO_NOT_SUPPORTED", Some(60))));
    }
}

#[tokio::test]
async fn sto_4_5_a_store_ahead_counts_the_same() {
    let mut neighbor = Neighbor::start(vec![Script::Answer(
        404,
        vec![("date", "Thu, 10 Dec 2026 09:00:03 GMT")],
        Vec::new(),
    )])
    .await;
    let rig = rig(&neighbor, keys(), vec![3; 10], START);
    let outcome = rig.store.check_clock().await.ok();
    assert_eq!(outcome, Some(Duration::from_secs(3)));
    neighbor.next_request().await;
}
