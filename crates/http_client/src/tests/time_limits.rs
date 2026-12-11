//! The limit of a call counts on the given clock, to the last byte of the answer (PRF-4.6,
//! PRF-4.7, PRF-4.15, PRF-4.16), and every call has its row (PRF-4.13).

use std::time::Duration;

use super::neighbor::{Behavior, Neighbor, client, yield_a_few_times};
use crate::{Method, OutboundCall, OutboundFailure, OutboundRequest};

/// Sends `call` to a neighbor that behaves as `behavior`, advances the clock by `before` once
/// the neighbor has read the request, checks the call has not ended, advances by `after` and
/// gives the outcome.
async fn expire(
    call: OutboundCall,
    behavior: Behavior,
    before: Duration,
    after: Duration,
) -> Result<crate::OutboundAnswer, OutboundFailure> {
    let mut neighbor = Neighbor::start(behavior).await;
    let (clock, client) = client();
    let request = OutboundRequest::new(Method::Get, &format!("{}/key", neighbor.base), 1024)
        .expect("request");
    let call = tokio::spawn(async move { client.send(call, request).await });
    neighbor.next_request().await;
    clock.advance(before);
    yield_a_few_times().await;
    assert!(!call.is_finished());
    clock.advance(after);
    call.await.expect("task")
}

#[tokio::test]
async fn prf_4_6_a_read_without_answer_ends_at_five_seconds() {
    let outcome = expire(
        OutboundCall::StorageRead,
        Behavior::Silence,
        Duration::from_millis(4_999),
        Duration::from_millis(1),
    )
    .await;
    assert_eq!(outcome.err(), Some(OutboundFailure::TimedOut));
}

#[tokio::test]
async fn prf_4_7_a_list_without_answer_ends_at_ten_seconds() {
    let outcome = expire(
        OutboundCall::StorageList,
        Behavior::Silence,
        Duration::from_millis(9_999),
        Duration::from_millis(1),
    )
    .await;
    assert_eq!(outcome.err(), Some(OutboundFailure::TimedOut));
}

#[tokio::test]
async fn prf_4_6_the_limit_counts_to_the_last_byte_of_the_answer() {
    let outcome = expire(
        OutboundCall::StorageRead,
        Behavior::Part(b"HTTP/1.1 200 OK\r\ncontent-length: 10\r\n\r\n12345"),
        Duration::ZERO,
        Duration::from_secs(5),
    )
    .await;
    assert_eq!(outcome.err(), Some(OutboundFailure::TimedOut));
}

#[tokio::test]
async fn prf_4_15_the_token_service_without_answer_ends_at_five_seconds() {
    let outcome = expire(
        OutboundCall::StorageTokenService,
        Behavior::Silence,
        Duration::from_millis(4_999),
        Duration::from_millis(1),
    )
    .await;
    assert_eq!(outcome.err(), Some(OutboundFailure::TimedOut));
}

#[tokio::test]
async fn prf_4_16_the_role_endpoint_without_answer_ends_at_two_seconds() {
    let outcome = expire(
        OutboundCall::StorageRoleEndpoint,
        Behavior::Silence,
        Duration::from_millis(1_999),
        Duration::from_millis(1),
    )
    .await;
    assert_eq!(outcome.err(), Some(OutboundFailure::TimedOut));
}

#[test]
fn prf_4_13_the_two_calls_of_temporary_credentials_have_their_rows() {
    assert_eq!(OutboundCall::ALL.len(), 7);
    assert_eq!(
        OutboundCall::ALL[4..6],
        [
            OutboundCall::StorageTokenService,
            OutboundCall::StorageRoleEndpoint
        ]
    );
    assert_eq!(
        OutboundCall::StorageTokenService.time_limit(),
        Duration::from_secs(5)
    );
    assert_eq!(
        OutboundCall::StorageRoleEndpoint.time_limit(),
        Duration::from_secs(2)
    );
}
