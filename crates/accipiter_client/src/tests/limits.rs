//! The limits of time of PRF-4, on the clock of the tests, and the neighbor that cannot be reached.

use std::sync::Arc;
use std::time::Duration;

use super::laboratory::Laboratory;
use super::pki::{Files, trusting_client};
use super::support::{
    MONTHS, TestClock, ana, ask, assert_unavailable, client, of_ceyx, query, session, started,
};
use crate::{
    Accipiter, AccipiterClient, CallFailure, PersonCapabilities, QueryAnswer, ResultFormat,
    ResultStream, SessionTicket,
};

/// The result of [`MONTHS`] in `arrow`, as it arrives.
async fn arriving(
    client: &AccipiterClient,
    session: &(SessionTicket, PersonCapabilities),
) -> ResultStream {
    let question = query(MONTHS, ResultFormat::Arrow);
    let answered = client
        .query(&ana(), &session.0, &session.1, &question)
        .await;
    match answered.outcome.unwrap() {
        QueryAnswer::Arrow(stream) => stream,
        QueryAnswer::Json(result) => panic!("not in arrow: {result:?}"),
    }
}

/// Reads `stream` to its end or its failure. After its first bytes, `clock` moves by `step`
/// whenever it waits for more.
async fn read(
    mut stream: ResultStream,
    clock: &TestClock,
    step: Duration,
) -> (usize, Option<CallFailure>) {
    let mut read = 0;
    loop {
        let next = stream.bytes.next();
        let expiring = async {
            if read > 0 {
                clock.advance(step);
            }
        };
        // `next` is polled first: it already waits when the clock moves.
        match tokio::join!(next, expiring).0 {
            Ok(Some(bytes)) => read += bytes.len(),
            Ok(None) => return (read, None),
            Err(failure) => {
                // It says the same again.
                assert_eq!(stream.bytes.next().await, Err(failure.clone()));
                return (read, Some(failure));
            }
        }
    }
}

#[tokio::test]
async fn prf_4_3_a_call_ends_at_5_seconds() {
    let (laboratory, client, clock) = started();
    laboratory
        .fails("capabilities", r#"{"slow":3600000}"#)
        .await;
    let person = ana();
    let expiring = async {
        while laboratory.requests("capabilities").await == 0 {}
        clock.advance(Duration::from_secs(5));
    };
    let (called, ()) = tokio::join!(client.capabilities(&person), expiring);
    assert_eq!(called.report.waited, Duration::from_secs(5));
    assert_unavailable(&of_ceyx(called));
}

#[tokio::test]
async fn prf_4_8_the_receipt_keys_end_at_5_seconds() {
    let (laboratory, client, clock) = started();
    laboratory.fails("receiptKeys", r#"{"slow":3600000}"#).await;
    let expiring = async {
        while laboratory.requests("receiptKeys").await == 0 {}
        clock.advance(Duration::from_secs(5));
    };
    let (called, ()) = tokio::join!(client.receipt_keys(), expiring);
    assert_eq!(of_ceyx(called).code_text(), "CYX_RCT_KEYS_UNAVAILABLE");
}

#[tokio::test]
async fn prf_4_4_a_result_ends_at_the_times_of_its_lane_and_5_seconds() {
    let (laboratory, client, clock) = started();
    let session = session(&client, &ana()).await;
    laboratory.fails("query", r#"{"slow":3600000}"#).await;
    let expiring = async {
        laboratory.running().await;
        // 30 s to run and 10 s to wait, as its capabilities say, and 5 s.
        clock.advance(Duration::from_secs(45));
        laboratory.left(1).await;
    };
    let (called, ()) = tokio::join!(ask(&client, &session), expiring);
    assert_eq!(called.report.waited, Duration::from_secs(45));
    let failure = of_ceyx(called);
    assert_eq!(failure.code_text(), "CYX_ADM_CALL_TIMEOUT");
    assert_eq!(failure.retry_after_seconds(), None);
}

#[tokio::test]
async fn prf_4_5_test_case_19_a_result_that_goes_silent_for_30_seconds_ends_and_is_cancelled() {
    let (laboratory, client, clock) = started();
    let session = session(&client, &ana()).await;
    laboratory.fails("query", r#"{"silence":3600000}"#).await;
    let stream = arriving(&client, &session).await;
    let (bytes, failure) = read(stream, &clock, Duration::from_secs(30)).await;
    assert!(bytes > 0);
    let Some(CallFailure::Call(failure)) = failure else {
        panic!("{failure:?}");
    };
    assert_unavailable(&failure);
    laboratory.left(1).await;
}

#[tokio::test]
async fn prf_4_1_a_result_cut_in_the_middle_is_no_result() {
    let (laboratory, client, clock) = started();
    let session = session(&client, &ana()).await;
    laboratory.fails("query", r#""cut""#).await;
    assert_unavailable(&of_ceyx(ask(&client, &session).await));
    let stream = arriving(&client, &session).await;
    let request = stream.request_id.clone();
    let (bytes, failure) = read(stream, &clock, Duration::ZERO).await;
    assert!(bytes > 0);
    let Some(CallFailure::Call(failure)) = failure else {
        panic!("{failure:?}");
    };
    assert_unavailable(&failure);
    // It has no receipt, so it is never shown (Accipiter API-4.4).
    assert_eq!(client.receipt(&ana(), &request).await.outcome, Ok(None));
}

#[tokio::test]
async fn adm_4_3_an_accipiter_that_is_down_is_unavailable_and_then_comes_back() {
    let (laboratory, client, _) = started();
    laboratory.case(r#"{"stopped":true}"#).await;
    while client.ready().await.outcome.is_ok() {}
    assert_unavailable(&of_ceyx(client.capabilities(&ana()).await));
    laboratory.case(r#"{"stopped":false}"#).await;
    while client.ready().await.outcome.is_err() {}
    assert!(client.capabilities(&ana()).await.outcome.is_ok());
}

#[tokio::test]
async fn rel_3_3_a_certificate_that_is_not_trusted_is_never_talked_to() {
    let files = Files::write("untrusted");
    let laboratory = Laboratory::start(&files.arguments());
    assert!(laboratory.address.starts_with("https://"));
    let (stranger, _) = client(&laboratory.address);
    assert_unavailable(&of_ceyx(stranger.capabilities(&ana()).await));
    assert_eq!(laboratory.requests("capabilities").await, 0);
    // The same one answers a client that trusts its authority.
    let friend = trusting_client(&laboratory.address);
    assert!(friend.capabilities(&ana()).await.outcome.is_ok());
}

#[tokio::test]
async fn con_9_5_a_call_over_tls_that_is_left_is_cancelled_in_accipiter() {
    let files = Files::write("left");
    let laboratory = Laboratory::start(&files.arguments());
    let client = Arc::new(trusting_client(&laboratory.address));
    let session = session(&client, &ana()).await;
    laboratory.fails("query", r#"{"slow":3600000}"#).await;
    let calling = Arc::clone(&client);
    let call = tokio::spawn(async move { ask(&calling, &session).await });
    laboratory.running().await;
    call.abort();
    laboratory.left(1).await;
}
