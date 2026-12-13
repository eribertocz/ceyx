//! The limit of a call counts on the given clock, to the last byte of the answer (PRF-4.6,
//! PRF-4.7, PRF-4.9).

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
async fn prf_4_9_a_call_to_the_identity_provider_without_answer_ends_at_five_seconds() {
    let outcome = expire(
        OutboundCall::IdentityProvider,
        Behavior::Silence,
        Duration::from_millis(4_999),
        Duration::from_millis(1),
    )
    .await;
    assert_eq!(outcome.err(), Some(OutboundFailure::TimedOut));
}

#[tokio::test]
async fn prf_4_9_a_call_to_the_identity_provider_counts_to_the_last_byte_of_the_answer() {
    let outcome = expire(
        OutboundCall::IdentityProvider,
        Behavior::Part(b"HTTP/1.1 200 OK\r\ncontent-length: 10\r\n\r\n12345"),
        Duration::from_millis(4_999),
        Duration::from_millis(1),
    )
    .await;
    assert_eq!(outcome.err(), Some(OutboundFailure::TimedOut));
}
