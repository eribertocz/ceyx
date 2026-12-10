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
async fn adm_6_9_adm_6_13_a_log_record_and_its_resource() {
    let harness = Harness::logs(&[]);
    harness.emit(|| {
        error!(event = "storage_read_failed", request_id = %Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0001), code = "CYX_STO_UNAVAILABLE", neighbor_code = "NoSuchKey", neighbor_status = 503u16);
    });
    harness.advance_five_seconds().await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, "https://collector.test/v1/logs");
    let body = &calls[0].1;
    for text in [
        "storage_read_failed",
        "event",
        "request_id",
        "01900000-0000-7000-8000-000000000001",
        "code",
        "CYX_STO_UNAVAILABLE",
        "place",
        "neighbor_code",
        "NoSuchKey",
        "neighbor_status",
        "ERROR",
        "service.name",
        "ceyx",
        "service.version",
        "0.1.0",
    ] {
        assert!(holds(body, text.as_bytes()), "{text}");
    }
    for text in ["time", "level", "error\"", "host", "process"] {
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
    for text in ["MARKED", "token", "password", "message"] {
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

/// The start of a log record of level information without times: field 2 (severity number) 9,
/// then field 3 (severity text) `INFO`.
const INFO_WITHOUT_TIMES: &[u8] = &[0x10, 0x09, 0x1a, 0x04, b'I', b'N', b'F', b'O'];

#[tokio::test]
async fn adm_6_9_no_time_outside_its_years() {
    let harness = Harness::logs(&[]);
    harness.emit(|| info!(event = "inside"));
    harness.advance_five_seconds().await;
    harness
        .clock
        .set_wall_time(WallTime::from_unix_nanoseconds(-1));
    harness.emit(|| info!(event = "outside"));
    harness.advance_five_seconds().await;
    let calls = harness.calls();
    assert_eq!(calls.len(), 2);
    let time = u64::try_from(START_NANOSECONDS)
        .expect("time")
        .to_le_bytes();
    let mut time_field = vec![0x09];
    time_field.extend(time);
    let mut observed_time_field = vec![0x59];
    observed_time_field.extend(time);
    assert!(holds(&calls[0].1, &time_field));
    assert!(holds(&calls[0].1, &observed_time_field));
    let body = &calls[1].1;
    assert!(holds(body, b"outside"));
    assert!(!holds(body, &[0x59]));
    let position = body
        .windows(INFO_WITHOUT_TIMES.len())
        .position(|window| window == INFO_WITHOUT_TIMES)
        .expect("record");
    // The record begins with its severity: field 2 of the scope (`log_records`), its length,
    // then no time.
    assert_eq!(body[position - 2], 0x12);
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
