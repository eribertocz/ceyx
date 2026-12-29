//! The OTLP log record, the resource and the destinations (ADM-6.5, ADM-6.8, ADM-6.9, ADM-6.13,
//! ENG-4.2).

use ceyx_clock_and_randomness::WallTime;
use tracing::{error, info};
use uuid::Uuid;

use super::{Answer, Harness, START_NANOSECONDS, holds, settle};
use crate::OtlpDestinations;

#[tokio::test]
async fn adm_6_8_the_address_of_the_logs_path() {
    for (destination, expected) in [
        ("https://collector.test/", "https://collector.test/v1/logs"),
        ("https://collector.test", "https://collector.test/v1/logs"),
        (
            "https://collector.test/base",
            "https://collector.test/base/v1/logs",
        ),
    ] {
        let harness = Harness::start(
            OtlpDestinations {
                logs: Some(destination.to_owned()),
                traces: None,
                metrics: None,
            },
            &[],
            Vec::new(),
        );
        harness.emit(|| info!(event = "x"));
        harness.advance_five_seconds().await;
        let calls = harness.calls();
        assert_eq!(calls.len(), 1, "{destination}");
        assert_eq!(calls[0].0, expected);
    }
}

#[tokio::test]
async fn rel_4_6_adm_6_9_adm_6_13_a_log_record_and_its_resource() {
    let harness = Harness::logs(&[]);
    harness.emit(|| {
        error!(event = "storage_read_failed", request_id = %Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0001), code = "CYX_STO_UNAVAILABLE", neighbor_code = "NoSuchKey", neighbor_status = 503u16, neighbor_request_id = %Uuid::from_u128(2));
    });
    harness.advance_five_seconds().await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "https://collector.test/v1/logs");
    let body = &calls[0].1;
    for text in [
        "storage_read_failed",
        "message",
        "request_id",
        "01900000-0000-7000-8000-000000000001",
        "code",
        "CYX_STO_UNAVAILABLE",
        "place",
        "neighbor_code",
        "NoSuchKey",
        "neighbor_status",
        "neighbor_request_id",
        "00000000-0000-0000-0000-000000000002",
        "ERROR",
        "service.name",
        "ceyx",
        "service.version",
        "0.1.0",
    ] {
        assert!(holds(body, text.as_bytes()), "{text}");
    }
    for text in ["event", "time", "level", "error\"", "host", "process"] {
        assert!(!holds(body, text.as_bytes()), "{text}");
    }
}

#[tokio::test]
async fn adm_6_9_no_secret_reaches_a_log_record() {
    let harness = Harness::logs(&[]);
    harness.emit(|| {
        error!(event = "x", token = "MARKED-3", password = %"MARKED-4", "message MARKED-5 {}", "MARKED-6");
    });
    harness.advance_five_seconds().await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 1);
    for text in ["MARKED", "token", "password", "message MARKED"] {
        assert!(!holds(&calls[0].1, text.as_bytes()), "{text}");
    }
}

#[tokio::test]
async fn adm_6_9_eng_4_2_the_time_of_a_log_record_is_the_clock_s() {
    let harness = Harness::logs(&[]);
    harness.emit(|| info!(event = "x"));
    harness.advance_five_seconds().await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 1);
    let time = u64::try_from(START_NANOSECONDS)
        .expect("time")
        .to_le_bytes();
    assert_eq!(super::count(&calls[0].1, &time), 2);
}

/// The fields of the time (1) and the observed time (11) of a log record at `nanoseconds`.
fn time_fields(nanoseconds: u64) -> [Vec<u8>; 2] {
    [0x09, 0x59].map(|field| {
        let mut bytes = vec![field];
        bytes.extend(nanoseconds.to_le_bytes());
        bytes
    })
}

/// The latest time of a record: 64 bits of nanoseconds, down to the 100 nanoseconds in which
/// Windows counts, so that the four platforms send the same bytes (ENG-4.1).
const LATEST_NANOSECONDS: u64 = 18_446_744_073_709_551_600;

#[tokio::test]
async fn rel_4_6_the_times_of_a_record_are_those_of_its_line_as_far_as_otlp_holds_them() {
    let harness = Harness::logs(&[]);
    let start = u64::try_from(START_NANOSECONDS).expect("time");
    harness.emit(|| info!(event = "inside"));
    harness.advance_five_seconds().await;
    harness
        .clock
        .set_wall_time(WallTime::from_unix_nanoseconds(i128::MAX));
    harness.emit(|| info!(event = "after"));
    harness.advance_five_seconds().await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 2);
    for (call, time) in calls.iter().zip([start, LATEST_NANOSECONDS]) {
        for field in time_fields(time) {
            assert!(holds(&call.1, &field), "{time}");
        }
    }
}

#[tokio::test]
async fn adm_6_9_severities() {
    let harness = Harness::logs(&[]);
    harness.emit(|| {
        tracing::warn!(event = "a");
        info!(event = "b");
    });
    harness.advance_five_seconds().await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 1);
    assert!(holds(&calls[0].1, b"WARN"));
    assert!(holds(&calls[0].1, b"INFO"));
}

#[tokio::test]
async fn adm_6_5_nothing_is_sent_without_a_destination() {
    let harness = Harness::start(
        OtlpDestinations {
            logs: None,
            traces: None,
            metrics: None,
        },
        &[Answer::Status(200)],
        vec![0x11; 48],
    );
    assert!(harness.export.log_lines().is_none());
    let tracer = harness.export.request_tracer();
    let request = tracer.start_request("GET /folders/{folder}", Uuid::nil(), crate::Door::Web);
    request
        .start_call(crate::CallName::StorageRead)
        .end(crate::Outcome::Ok);
    request.end(crate::Outcome::Ok);
    harness.advance_five_seconds().await;
    settle().await;
    assert!(harness.calls().is_empty());
}
