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

/// The bytes of a protobuf field of `tag` holding `value` as a length-delimited run.
fn field(tag: u8, value: &[u8]) -> Vec<u8> {
    let mut bytes = vec![tag, u8::try_from(value.len()).expect("short")];
    bytes.extend_from_slice(value);
    bytes
}

#[tokio::test]
async fn adm_6_15_kinds_parent_and_status_on_the_wire() {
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
    let body = &calls[0].1;
    let trace: Vec<u8> = (0x01..=0x10).collect();
    let request_span: Vec<u8> = (0x21..=0x28).collect();
    let call_span: Vec<u8> = (0x31..=0x38).collect();
    // The call span: field 1 trace id, field 2 its span id, field 4 the request's span id.
    let mut call_identifiers = field(0x0a, &trace);
    call_identifiers.extend(field(0x12, &call_span));
    call_identifiers.extend(field(0x22, &request_span));
    assert!(holds(body, &call_identifiers));
    // The request span has no parent: field 2 is followed by field 5, its name.
    let mut request_identifiers = field(0x0a, &trace);
    request_identifiers.extend(field(0x12, &request_span));
    request_identifiers.push(0x2a);
    assert!(holds(body, &request_identifiers));
    // Field 6, the kind, follows the name: 2 is `Server`, 3 is `Client`.
    let mut request_kind = field(0x2a, b"GET /folders/{folder}");
    request_kind.extend([0x30, 0x02]);
    assert!(holds(body, &request_kind));
    let mut call_kind = field(0x2a, b"storage read");
    call_kind.extend([0x30, 0x03]);
    assert!(holds(body, &call_kind));
    // Field 15, the status: code 2 (error) with no description, on the request span only; the
    // call span's status is unset (an empty status).
    assert_eq!(super::count(body, &[0x7a, 0x02, 0x18, 0x02]), 1);
    assert!(!holds(body, &[0x7a, 0x02, 0x18, 0x01]));
    let error_status = body
        .windows(4)
        .position(|window| window == [0x7a, 0x02, 0x18, 0x02])
        .expect("status");
    let request_name = body
        .windows(21)
        .position(|window| window == b"GET /folders/{folder}")
        .expect("name");
    let call_name = body
        .windows(12)
        .position(|window| window == b"storage read")
        .expect("name");
    // The status lies inside the request span: after its name, and before the call span when
    // that span comes next.
    assert!(error_status > request_name);
    if call_name > request_name {
        assert!(error_status < call_name);
    }
}
