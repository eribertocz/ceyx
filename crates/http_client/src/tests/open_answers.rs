//! The answer that is read as it arrives (PRF-4.1, PRF-4.4, PRF-4.5).

use std::time::Duration;

use ceyx_clock_and_randomness::ManualClock;

use super::neighbor::{Behavior, Neighbor, client, yield_a_few_times};
use crate::{Method, OpenAnswer, OutboundCall, OutboundFailure, OutboundRequest, ResultTimeLimit};

/// Half of an answer of ten bytes.
const HALF: Behavior =
    Behavior::Part(b"HTTP/1.1 200 OK\r\nx-one: 1\r\ncontent-length: 10\r\n\r\n12345");

/// A result whose lane runs it for 40 s after at most 10 s in its queue: 55 s in all.
const RESULT: OutboundCall = OutboundCall::AccipiterResult(ResultTimeLimit::of_lane(
    Duration::from_secs(40),
    Duration::from_secs(10),
));

/// The answer of a neighbor that behaves as `behavior` to a result of at most `maximum` bytes,
/// and its clock.
async fn opened(behavior: Behavior, maximum: u64) -> (OpenAnswer, ManualClock) {
    let neighbor = Neighbor::start(behavior).await;
    let (clock, client) = client();
    let request =
        OutboundRequest::new(Method::Get, &format!("{}/result", neighbor.base), maximum).unwrap();
    // The neighbor goes on when it is dropped: it only stops telling what it reads.
    std::mem::forget(neighbor);
    (client.open(RESULT, request).await.unwrap(), clock)
}

/// What the next bytes of `answer` are once `clock` advances by `time`, `None` when they are still
/// awaited.
async fn after(
    answer: &mut OpenAnswer,
    clock: &ManualClock,
    time: Duration,
) -> Option<Result<Option<Vec<u8>>, OutboundFailure>> {
    let mut next = Box::pin(answer.next());
    for advanced in [Duration::ZERO, time] {
        clock.advance(advanced);
        tokio::select! {
            biased;
            bytes = &mut next => return Some(bytes),
            () = yield_a_few_times() => {}
        }
    }
    None
}

#[tokio::test]
async fn prf_4_1_an_answer_is_given_with_its_headers_and_read_as_it_arrives() {
    let whole =
        Behavior::Answer(b"HTTP/1.1 201 Created\r\nX-One: 1\r\ncontent-length: 3\r\n\r\nabc");
    let (answer, _) = opened(whole.clone(), 3).await;
    assert_eq!(answer.status(), 201);
    assert_eq!(answer.header("x-one"), Some(b"1".as_slice()));
    assert_eq!(answer.header("x-two"), None);
    assert_eq!(format!("{answer:?}"), "OpenAnswer { status: 201, .. }");
    assert_eq!(answer.read_whole().await, Ok(b"abc".to_vec()));
    let (answer, _) = opened(whole, 2).await;
    let too_large = Err(OutboundFailure::AnswerTooLarge);
    assert_eq!(answer.read_whole().await, too_large);
}

#[tokio::test]
async fn prf_4_5_an_answer_without_a_byte_for_30_seconds_ends() {
    let (mut answer, clock) = opened(HALF, 10).await;
    clock.advance(Duration::from_secs(20));
    assert_eq!(answer.next().await, Ok(Some(b"12345".to_vec())));
    // The silence counts from the last byte, not from the start of the call.
    let almost = Duration::from_millis(29_999);
    assert_eq!(after(&mut answer, &clock, almost).await, None);
    let (mut answer, clock) = opened(HALF, 10).await;
    assert_eq!(answer.next().await, Ok(Some(b"12345".to_vec())));
    let ended = after(&mut answer, &clock, Duration::from_secs(30)).await;
    assert_eq!(ended, Some(Err(OutboundFailure::Silent)));
}

#[tokio::test]
async fn prf_4_4_the_limit_of_a_result_counts_from_its_start_to_its_last_byte() {
    let (mut answer, clock) = opened(HALF, 10).await;
    clock.advance(Duration::from_millis(54_999));
    assert_eq!(answer.next().await, Ok(Some(b"12345".to_vec())));
    let ended = after(&mut answer, &clock, Duration::from_millis(1)).await;
    assert_eq!(ended, Some(Err(OutboundFailure::TimedOut)));
    let mut neighbor = Neighbor::start(Behavior::Silence).await;
    let (clock, client) = client();
    let request = OutboundRequest::new(Method::Get, &neighbor.base, 10).unwrap();
    let call = tokio::spawn(async move { client.open(RESULT, request).await.err() });
    neighbor.next_request().await;
    // No answer is open yet: the 30 s of PRF-4.5 do not count.
    clock.advance(Duration::from_millis(54_999));
    yield_a_few_times().await;
    assert!(!call.is_finished());
    clock.advance(Duration::from_millis(1));
    assert_eq!(call.await.unwrap(), Some(OutboundFailure::TimedOut));
}

#[tokio::test]
async fn prf_4_1_an_answer_that_never_comes_or_is_cut_says_how_it_ended() {
    let (_, client) = client();
    let request = OutboundRequest::new(Method::Get, "http://127.0.0.1:1/", 1).unwrap();
    let failure = client.open(OutboundCall::Accipiter, request).await.err();
    assert_eq!(failure, Some(OutboundFailure::Unreachable));
    let neighbor = Neighbor::start(Behavior::Close).await;
    let request = OutboundRequest::new(Method::Get, &neighbor.base, 1).unwrap();
    let failure = client.open(OutboundCall::Accipiter, request).await.err();
    assert_eq!(failure, Some(OutboundFailure::Broken));
}
