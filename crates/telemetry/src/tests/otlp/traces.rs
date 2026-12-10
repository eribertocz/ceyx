//! The spans of requests and of their calls (ADM-6.15, ENG-4.2).

use ceyx_contracts::error::ErrorClass;
use uuid::Uuid;

use super::{Harness, holds};
use crate::{CallName, Door, Outcome, RequestTracer};

/// The identifier of the request of the tests.
const REQUEST: Uuid = Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_00AB);

/// Randomness for one request span and one call span: a trace id, a span id, a span id.
fn random_for_two_spans() -> Vec<u8> {
    let mut bytes: Vec<u8> = (0x01..=0x10).collect();
    bytes.extend(0x21..=0x28);
    bytes.extend(0x31..=0x38);
    bytes
}

#[tokio::test]
async fn adm_6_15_a_request_span_and_its_call_span() {
    let harness = Harness::traces(random_for_two_spans());
    let request =
        harness
            .export
            .request_tracer()
            .start_request("GET /folders/{folder}", REQUEST, Door::Web);
    request.start_call(CallName::StorageRead).end(Outcome::Ok);
    request.end(Outcome::Error(ErrorClass::NotFound));
    harness.advance_five_seconds().await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "https://collector.test/v1/traces");
    let body = &calls[0].1;
    for text in [
        "GET /folders/{folder}",
        "storage read",
        "ceyx.request_id",
        "01900000-0000-7000-8000-0000000000ab",
        "ceyx.door",
        "web",
        "ceyx.outcome",
        "ok",
        "not_found",
        "service.name",
        "ceyx",
        "service.version",
        "0.1.0",
    ] {
        assert!(holds(body, text.as_bytes()), "{text}");
    }
    assert!(!holds(body, b"traceparent"));
}

#[tokio::test]
async fn eng_4_2_trace_and_span_identifiers_come_from_the_port() {
    let mut random: Vec<u8> = (0x01..=0x10).collect();
    random.extend(0x21..=0x28);
    let harness = Harness::traces(random);
    let request = harness
        .export
        .request_tracer()
        .start_request("GET /", REQUEST, Door::Program);
    request.end(Outcome::Ok);
    harness.advance_five_seconds().await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 1);
    let trace: Vec<u8> = (0x01..=0x10).collect();
    let span: Vec<u8> = (0x21..=0x28).collect();
    assert!(holds(&calls[0].1, &trace));
    assert!(holds(&calls[0].1, &span));
}

#[tokio::test]
async fn adm_6_15_an_identifier_of_zeros_ends_in_one() {
    let harness = Harness::traces(vec![0; 24]);
    let request = harness
        .export
        .request_tracer()
        .start_request("GET /", REQUEST, Door::Public);
    request.end(Outcome::Ok);
    harness.advance_five_seconds().await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 1);
    let mut trace = vec![0; 15];
    trace.push(1);
    let mut span = vec![0; 7];
    span.push(1);
    assert!(holds(&calls[0].1, &trace));
    assert!(holds(&calls[0].1, &span));
}

#[tokio::test]
async fn adm_6_15_a_span_dropped_without_end_is_not_sent() {
    let harness = Harness::traces(random_for_two_spans());
    let request = harness
        .export
        .request_tracer()
        .start_request("GET /", REQUEST, Door::Host);
    drop(request.start_call(CallName::AccipiterQuery));
    drop(request);
    harness.advance_five_seconds().await;
    assert!(harness.calls().is_empty());
}

#[tokio::test]
async fn adm_6_15_a_span_without_randomness_is_not_sent() {
    let harness = Harness::traces(vec![0x01; 10]);
    let request = harness
        .export
        .request_tracer()
        .start_request("GET /", REQUEST, Door::Web);
    request.start_call(CallName::StorageList).end(Outcome::Ok);
    request.end(Outcome::Ok);
    harness.advance_five_seconds().await;
    assert!(harness.calls().is_empty());
}

#[tokio::test]
async fn adm_6_15_the_names_of_doors_outcomes_and_calls() {
    assert_eq!(
        [Door::Web, Door::Program, Door::Public, Door::Host].map(Door::name),
        ["web", "program", "public", "host"]
    );
    assert_eq!(Outcome::Ok.name(), "ok");
    assert_eq!(Outcome::Error(ErrorClass::Timeout).name(), "timeout");
    assert_eq!(
        [
            CallName::StorageRead,
            CallName::StorageCreate,
            CallName::StorageList,
            CallName::StorageDelete,
            CallName::AccipiterQuery,
        ]
        .map(CallName::name),
        [
            "storage read",
            "storage create",
            "storage list",
            "storage delete",
            "accipiter query",
        ]
    );
}

#[tokio::test]
async fn adm_6_15_a_disabled_tracer_sends_nothing() {
    let harness = Harness::traces(random_for_two_spans());
    let request = RequestTracer::disabled().start_request("GET /", REQUEST, Door::Web);
    request.start_call(CallName::StorageRead).end(Outcome::Ok);
    request.end(Outcome::Ok);
    harness.advance_five_seconds().await;
    assert!(harness.calls().is_empty());
}
