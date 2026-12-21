//! The limit of requests in the door (ADM-5.1, ADM-5.2, ADM-5.6; test cases 41 to 43 of ADM):
//! each request under `/api` is checked by its session once, then counted, before its role and
//! its body.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use ceyx_clock_and_randomness::{ManualClock, WallTime};
use ceyx_contracts::error::{ErrorCode, Failure, RetryAfterErrorCode, RetryAfterSeconds};
use ceyx_contracts::generated::Uuid;
use ceyx_http_server::{
    Handler, HttpMethod, InboundRequest, Reply, ReplyFuture, RequestBody, RequestHead,
};
use ceyx_limits::{PersonKey, RequestLimiter, RequestLimits, Requester, ServersAlive};
use ceyx_telemetry::Metrics;

use super::support::{Recorder, get, plain_door, reply_of, request};
use crate::{DoorLimit, GateFuture, RequestGate, WebDoor};

/// The cookie of a session the invented gate accepts.
const SESSION: (&str, &str) = ("Cookie", "__Host-Http-ceyx-session=ana");

/// The header of CON-29.1.
const REQUEST_HEADER: (&str, &str) = ("Ceyx-Request", "ui");

/// A gate that accepts the session of [`SESSION`] and counts its checks.
#[derive(Default)]
struct CountingGate {
    /// The checks made.
    checks: AtomicUsize,
}

impl RequestGate for CountingGate {
    fn accept<'request>(&'request self, head: &'request RequestHead) -> GateFuture<'request> {
        self.checks.fetch_add(1, Ordering::SeqCst);
        let signed_in = head
            .headers
            .iter()
            .any(|(name, value)| name == SESSION.0 && value == SESSION.1.as_bytes());
        Box::pin(std::future::ready(if signed_in {
            Ok(Requester::Person(PersonKey::new(
                "https://id.example.com",
                "ana",
            )))
        } else {
            Err(Failure::new(ErrorCode::SIGN_REQUIRED))
        }))
    }
}

/// A handler that refuses every request by its role, as a route does after the count.
struct RefusingHandler;

impl Handler for RefusingHandler {
    fn handle(&self, _request: InboundRequest) -> ReplyFuture<'_> {
        Box::pin(std::future::ready(Reply::failure(Failure::new(
            ErrorCode::HTTP_BODY_INVALID,
        ))))
    }
}

/// A door that counts with a limit of `limit` on the only server alive, its gate, its clock, and
/// the recorder of `GET /api/v1/capabilities` and `GET /api/v1/events`.
fn limited_door(limit: u32) -> (WebDoor, Arc<CountingGate>, ManualClock, Arc<Recorder>) {
    let gate = Arc::new(CountingGate::default());
    let clock = ManualClock::new(WallTime::from_unix_nanoseconds(0));
    let recorder = Recorder::shared();
    let limits = RequestLimits {
        person: limit,
        program: limit,
    };
    let limit = DoorLimit {
        gate: Arc::clone(&gate) as _,
        limiter: Arc::new(RequestLimiter::new(limits)),
        alive: Arc::new(ServersAlive::new(
            Uuid::parse("01938f2a-0000-7000-8000-000000000001").unwrap(),
        )),
        clock: Arc::new(clock.clone()),
        metrics: Metrics::disabled(),
    };
    let door = plain_door()
        .with_handler(
            HttpMethod::Get,
            "/api/v1/capabilities",
            Arc::clone(&recorder) as _,
        )
        .unwrap()
        .with_handler(
            HttpMethod::Get,
            "/api/v1/events",
            Arc::clone(&recorder) as _,
        )
        .unwrap()
        .with_handler(
            HttpMethod::Post,
            "/api/v1/entries",
            Arc::new(RefusingHandler),
        )
        .unwrap()
        .with_limit(limit);
    (door, gate, clock, recorder)
}

/// The reply of `door` to `method target` with a session.
fn signed_in(door: &WebDoor, method: &str, target: &str) -> Reply {
    reply_of(door, request(method, target, &[SESSION, REQUEST_HEADER]))
}

/// The refusal of the limit with the wait `seconds`.
fn too_many(seconds: u32) -> Reply {
    let wait = RetryAfterSeconds::new(seconds).unwrap();
    Reply::failure(Failure::retry_after(
        RetryAfterErrorCode::ADM_TOO_MANY_REQUESTS,
        wait,
    ))
}

#[test]
fn adm_5_6_adm_5_7_a_request_refused_by_its_body_is_counted_and_the_301st_waits_1_second() {
    let (door, _, clock, recorder) = limited_door(300);
    for request in 0..300 {
        if request > 0 {
            clock.advance(Duration::from_millis(200));
        }
        if request == 150 {
            let refused = signed_in(&door, "POST", "/api/v1/entries");
            assert_eq!(
                refused,
                Reply::failure(Failure::new(ErrorCode::HTTP_BODY_INVALID))
            );
        } else {
            signed_in(&door, "GET", "/api/v1/capabilities");
        }
    }
    clock.advance(Duration::from_millis(100));
    assert_eq!(signed_in(&door, "GET", "/api/v1/capabilities"), too_many(1));
    assert_eq!(recorder.seen().len(), 299);
}

#[test]
fn adm_5_2_over_the_limit_the_door_answers_the_wait_and_the_route_is_not_reached() {
    let (door, _, clock, recorder) = limited_door(30);
    for _ in 0..30 {
        signed_in(&door, "GET", "/api/v1/capabilities");
        clock.advance(Duration::from_secs(1));
    }
    clock.advance(Duration::from_millis(500));
    assert_eq!(
        signed_in(&door, "GET", "/api/v1/capabilities"),
        too_many(30)
    );
    assert_eq!(recorder.seen().len(), 30);
    clock.advance(Duration::from_millis(29_400));
    assert_eq!(signed_in(&door, "GET", "/api/v1/capabilities"), too_many(1));
    clock.advance(Duration::from_millis(100));
    signed_in(&door, "GET", "/api/v1/capabilities");
    assert_eq!(recorder.seen().len(), 31);
}

#[test]
fn adm_5_6_requests_without_a_session_and_files_of_the_application_are_not_counted() {
    let (door, gate, _, recorder) = limited_door(30);
    for _ in 0..40 {
        let refused = reply_of(
            &door,
            request("GET", "/api/v1/capabilities", &[REQUEST_HEADER]),
        );
        assert_eq!(
            refused,
            Reply::failure(Failure::new(ErrorCode::SIGN_REQUIRED))
        );
        get(&door, "/assets/none.js", &[SESSION]);
        get(&door, "/library", &[SESSION]);
        get(&door, "/installation", &[SESSION]);
    }
    assert_eq!(gate.checks.load(Ordering::SeqCst), 40);
    assert!(recorder.seen().is_empty());
    for _ in 0..30 {
        assert_ne!(
            signed_in(&door, "GET", "/api/v1/capabilities"),
            too_many(60)
        );
    }
    assert_eq!(
        signed_in(&door, "GET", "/api/v1/capabilities"),
        too_many(60)
    );
    assert_eq!(gate.checks.load(Ordering::SeqCst), 71);
}

#[test]
fn adm_5_6_a_request_refused_by_the_limit_is_not_counted() {
    let (door, _, clock, _) = limited_door(30);
    for _ in 0..30 {
        signed_in(&door, "GET", "/api/v1/capabilities");
    }
    clock.advance(Duration::from_secs(30));
    for _ in 0..100 {
        assert_eq!(
            signed_in(&door, "GET", "/api/v1/capabilities"),
            too_many(30)
        );
    }
    clock.advance(Duration::from_secs(30));
    for _ in 0..30 {
        assert_ne!(
            signed_in(&door, "GET", "/api/v1/capabilities"),
            too_many(60)
        );
    }
}

#[test]
fn adm_5_6_an_event_stream_counts_once_when_it_is_opened() {
    let (door, gate, _, recorder) = limited_door(30);
    signed_in(&door, "GET", "/api/v1/events");
    assert_eq!(gate.checks.load(Ordering::SeqCst), 1);
    assert_eq!(recorder.seen().len(), 1);
}

#[test]
fn adm_5_6_over_the_limit_a_request_whose_body_is_too_large_answers_the_limit() {
    let (door, _, _, _) = limited_door(30);
    for _ in 0..30 {
        signed_in(&door, "POST", "/api/v1/entries");
    }
    let mut large = request("POST", "/api/v1/entries", &[SESSION, REQUEST_HEADER]);
    large.body = RequestBody::from_bytes(vec![b' '; 5 * 1_024 * 1_024]);
    assert_eq!(reply_of(&door, large), too_many(60));
}
