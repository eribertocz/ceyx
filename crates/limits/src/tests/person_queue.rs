//! The queue of queries of each person (PRF-6.15, PRF-6.17, ADM-5.5, CON-9.13), on a clock the
//! test moves.

use std::num::NonZeroU32;
use std::pin::Pin;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, WallTime};
use ceyx_contracts::error::RetryAfterSeconds;

use crate::{
    DeclaredProgram, PersonKey, PersonQueues, QueryLimits, Requester, SentQuery, WaitingQuery,
};

/// The queues of a server of the tests.
struct Server {
    /// The queues.
    queues: PersonQueues,
    /// Their clock.
    clock: Arc<ManualClock>,
    /// The servers alive.
    alive: Arc<AtomicU32>,
    /// How many waited when each query joined.
    joined: Arc<Mutex<Vec<usize>>>,
}

/// A server alone, with no query yet.
fn server() -> Server {
    let clock = Arc::new(ManualClock::new(WallTime::from_unix_nanoseconds(0)));
    let alive = Arc::new(AtomicU32::new(1));
    let counted = Arc::clone(&alive);
    let joined = Arc::new(Mutex::new(Vec::new()));
    let told = Arc::clone(&joined);
    let queues = PersonQueues::new(
        Arc::clone(&clock) as _,
        move |_| NonZeroU32::new(counted.load(Ordering::SeqCst)).unwrap(),
        move |waiting| told.lock().unwrap().push(waiting),
    );
    Server {
        queues,
        clock,
        alive,
        joined,
    }
}

/// The person `subject`.
fn person(subject: &str) -> PersonKey {
    PersonKey::new("https://id.example.com", subject)
}

/// The limits Accipiter gives a person.
fn limits(requests_at_once: u32, requests_per_minute: u32) -> QueryLimits {
    QueryLimits {
        requests_at_once: NonZeroU32::new(requests_at_once).unwrap(),
        requests_per_minute: NonZeroU32::new(requests_per_minute).unwrap(),
    }
}

/// The wait of the turn of a query.
type Turn = Pin<Box<dyn Future<Output = SentQuery>>>;

/// The turn of `waiting`.
fn turn(waiting: WaitingQuery) -> Turn {
    Box::pin(waiting.turn())
}

/// `count` queries of `subject`, in their order.
fn join(server: &Server, subject: &str, limits: QueryLimits, count: usize) -> Vec<Turn> {
    (0..count)
        .map(|_| turn(server.queues.join(&person(subject), limits).unwrap()))
        .collect()
}

/// Those of `turns` whose turn came, taken from them, each with its place among them, asked once
/// from the last to the first, so that no order comes from the asking.
fn leave(turns: &mut Vec<Turn>) -> Vec<(usize, SentQuery)> {
    let mut left = Vec::new();
    let mut context = Context::from_waker(Waker::noop());
    loop {
        let found = (0..turns.len()).rev().find_map(|index| {
            match turns[index].as_mut().poll(&mut context) {
                Poll::Ready(sent) => Some((index, sent)),
                Poll::Pending => None,
            }
        });
        let Some((index, sent)) = found else {
            return left;
        };
        drop(turns.remove(index));
        left.push((index, sent));
    }
}

/// The wait of `seconds`.
fn wait(seconds: u32) -> RetryAfterSeconds {
    RetryAfterSeconds::new(seconds).unwrap()
}

#[test]
fn prf_6_15_test_case_31_of_50_queries_never_more_than_7_of_8_are_in_accipiter_at_once() {
    let server = server();
    let mut waiting = join(&server, "ana", limits(8, 1_000), 50);
    let mut answered = 0;
    while answered < 50 {
        let sent = leave(&mut waiting);
        assert_eq!(sent.len(), 7.min(50 - answered));
        assert!(leave(&mut waiting).is_empty(), "the others wait");
        answered += sent.len();
    }
    assert!(waiting.is_empty(), "all answered");
}

#[test]
fn prf_6_15_the_queries_leave_in_the_order_they_were_given() {
    let server = server();
    let mut waiting = join(&server, "ana", limits(2, 1_000), 10);
    for _ in 0..10 {
        let sent = leave(&mut waiting);
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].0, 0, "the first of those that wait");
    }
}

#[test]
fn adm_5_5_prf_6_15_test_case_32_no_query_passes_the_requests_per_minute() {
    let server = server();
    let mut first = join(&server, "ana", limits(121, 120), 60);
    assert_eq!(leave(&mut first).len(), 60);
    server.clock.advance(Duration::from_secs(20));
    let mut waiting = join(&server, "ana", limits(121, 120), 110);
    drop(leave(&mut waiting));
    assert_eq!(waiting.len(), 50, "120 left in the last 60 seconds");
    server.clock.advance(Duration::from_millis(39_999));
    assert!(leave(&mut waiting).is_empty());
    server.clock.advance(Duration::from_millis(1));
    assert_eq!(leave(&mut waiting).len(), 50);
}

#[test]
fn prf_6_15_a_person_whose_limit_is_1_at_once_still_asks() {
    let server = server();
    let mut waiting = join(&server, "ana", limits(1, 100), 3);
    assert_eq!(leave(&mut waiting).len(), 1);
}

#[test]
fn prf_6_15_500_queries_of_one_person_do_not_make_another_wait() {
    let server = server();
    let mut many = join(&server, "ana", limits(8, 60), 500);
    let _in_accipiter = leave(&mut many);
    let mut few = join(&server, "luis", limits(8, 60), 7);
    assert_eq!(leave(&mut few).len(), 7);
    assert_eq!(many.len(), 493);
}

#[test]
fn prf_6_15_the_place_of_a_cancelled_query_is_given_up_at_once() {
    let server = server();
    let mut waiting = join(&server, "ana", limits(3, 1_000), 6);
    let mut sent = leave(&mut waiting);
    assert_eq!(sent.len(), 2);
    drop(waiting.remove(0));
    drop(waiting.remove(1));
    assert_eq!(server.queues.waiting(&person("ana")), 2);
    drop(sent.pop());
    let next = leave(&mut waiting);
    assert_eq!(next.len(), 1);
    assert_eq!(next[0].0, 0, "the head was cancelled: the next one leaves");
}

#[tokio::test]
async fn prf_6_15_a_query_wakes_when_the_one_before_it_is_answered_or_cancelled() {
    let server = server();
    let ana = person("ana");
    let join = || server.queues.join(&ana, limits(2, 1_000)).unwrap();
    let (first, second, third) = (join(), join(), join());
    let first = first.turn().await;
    let third = tokio::spawn(third.turn());
    tokio::task::yield_now().await;
    drop(second);
    tokio::task::yield_now().await;
    assert!(!third.is_finished(), "the first is still in Accipiter");
    drop(first);
    drop(third.await.unwrap());
}

#[tokio::test]
async fn prf_6_15_a_query_wakes_when_the_minute_lets_it_leave() {
    let server = server();
    let ana = person("ana");
    let join = || server.queues.join(&ana, limits(8, 1)).unwrap();
    drop(join().turn().await);
    let second = tokio::spawn(join().turn());
    tokio::task::yield_now().await;
    server.clock.advance(Duration::from_secs(59));
    tokio::task::yield_now().await;
    assert!(!second.is_finished());
    server.clock.advance(Duration::from_secs(1));
    drop(second.await.unwrap());
}

#[test]
fn prf_6_15_a_rejected_query_is_first_again_after_the_wait_accipiter_gave() {
    let server = server();
    let mut waiting = join(&server, "ana", limits(3, 1_000), 4);
    let mut sent = leave(&mut waiting);
    // The turns are asked from the last to the first.
    let (_, first) = sent.pop().unwrap();
    let (_, second) = sent.pop().unwrap();
    // The later one is rejected first: the order the planner gave stays.
    let second = turn(second.rejected(wait(5)));
    let first = turn(first.rejected(wait(3)));
    waiting.insert(0, second);
    waiting.insert(0, first);
    server.clock.advance(Duration::from_millis(4_999));
    assert!(
        leave(&mut waiting).is_empty(),
        "none that would be rejected"
    );
    server.clock.advance(Duration::from_millis(1));
    let again = leave(&mut waiting);
    let places: Vec<_> = again.iter().map(|(index, _)| *index).collect();
    assert_eq!(places, [0, 0], "the two rejected, in their order");
    assert_eq!(waiting.len(), 2);
}

#[test]
fn prf_6_17_with_several_servers_the_queries_at_once_are_divided_down_never_below_1() {
    for (servers, at_once, expected) in [(1, 8, 7), (2, 8, 3), (3, 8, 2), (8, 8, 1), (20, 8, 1)] {
        let server = server();
        server.alive.store(servers, Ordering::SeqCst);
        let mut waiting = join(&server, "ana", limits(at_once, 1_000), 10);
        assert_eq!(leave(&mut waiting).len(), expected, "{servers} servers");
    }
}

#[test]
fn prf_6_17_with_several_servers_the_requests_per_minute_are_divided_up() {
    let server = server();
    server.alive.store(7, Ordering::SeqCst);
    let mut waiting = join(&server, "ana", limits(1_000, 300), 50);
    assert_eq!(leave(&mut waiting).len(), 43);
}

#[test]
fn con_9_13_test_case_28_the_query_501_that_waits_is_refused_with_its_wait() {
    let server = server();
    let ana = limits(8, 60);
    let mut waiting = join(&server, "ana", ana, 507);
    let refused = server.queues.join(&person("ana"), ana).unwrap_err();
    assert_eq!(refused.code_text(), "CYX_VIEW_QUEUE_FULL");
    assert_eq!(
        refused.retry_after_seconds().unwrap().get(),
        1,
        "7 are in Accipiter, and nobody knows until when"
    );
    while !leave(&mut waiting).is_empty() {}
    assert_eq!(waiting.len(), 447, "60 left in this minute");
    server.clock.advance(Duration::from_millis(20_500));
    waiting.extend(join(&server, "ana", ana, 53));
    let refused = server.queues.join(&person("ana"), ana).unwrap_err();
    assert_eq!(refused.retry_after_seconds().unwrap().get(), 40);
    drop(waiting.pop());
    assert!(server.queues.join(&person("ana"), ana).is_ok());
}

#[test]
fn prf_6_14_each_query_that_joins_tells_how_many_wait_then_and_0_when_it_leaves_at_once() {
    let server = server();
    let mut ana = join(&server, "ana", limits(3, 1_000), 5);
    let mut sent = leave(&mut ana);
    let _luis = join(&server, "luis", limits(3, 1_000), 1);
    assert_eq!(*server.joined.lock().unwrap(), [0, 0, 1, 2, 3, 0]);
    let (_, rejected) = sent.pop().unwrap();
    let _again = rejected.rejected(wait(1));
    drop(ana.pop());
    assert_eq!(server.joined.lock().unwrap().len(), 6, "it joined once");
}

#[test]
fn prf_6_15_a_person_who_stopped_asking_is_forgotten() {
    let server = server();
    for number in 0..100 {
        drop(leave(&mut join(
            &server,
            &number.to_string(),
            limits(8, 60),
            3,
        )));
    }
    server.queues.forget_idle();
    assert_eq!(server.queues.people(), 100, "they asked lately");
    let held = server.queues.join(&person("ana"), limits(8, 60)).unwrap();
    server.clock.advance(Duration::from_mins(1));
    server.queues.forget_idle();
    assert_eq!(server.queues.people(), 1, "one of theirs is in Accipiter");
    drop(held);
    server.queues.forget_idle();
    assert_eq!(server.queues.people(), 0);
    assert_eq!(format!("{:?}", server.queues), "PersonQueues");
}

#[tokio::test]
async fn adm_6_3_a_queue_and_its_queries_show_no_person_when_printed() {
    let server = server();
    let marked = person("marked-person");
    let waiting = server.queues.join(&marked, limits(8, 60)).unwrap();
    assert_eq!(format!("{waiting:?}"), "WaitingQuery");
    assert_eq!(format!("{:?}", waiting.turn().await), "SentQuery");
    let program = Requester::Program(marked, DeclaredProgram::new("marked-program"));
    let shown = format!("{program:?} {:?}", server.queues);
    assert!(!shown.contains("marked"), "{shown}");
}
