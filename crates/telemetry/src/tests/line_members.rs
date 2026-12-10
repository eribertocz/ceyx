//! The members of the line, their order, the levels and the form of `event` (ADM-6.9).

use tracing::{debug, error, info, trace, warn};
use uuid::Uuid;

use super::{lines_at, lines_of, one_line, place};

#[test]
fn adm_6_9_err_6_2_full_line_in_order() {
    let mut call_line = 0;
    let lines = lines_at(1_796_893_200_123_000_000, || {
        call_line = line!() + 1;
        error!(event = "storage_read_failed", request_id = %Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0001), code = "CYX_STO_UNAVAILABLE", neighbor_code = "NoSuchKey", neighbor_status = 503u16);
    });
    let expected = format!(
        "{{\"time\":\"2026-12-10T09:00:00.123Z\",\"level\":\"error\",\"event\":\"storage_read_failed\",\"request_id\":\"01900000-0000-7000-8000-000000000001\",\"code\":\"CYX_STO_UNAVAILABLE\",\"place\":\"{}\",\"neighbor_code\":\"NoSuchKey\",\"neighbor_status\":503}}",
        place(file!(), call_line)
    );
    assert_eq!(lines, vec![expected]);
}

#[test]
fn adm_6_9_warning_and_information_levels() {
    let lines = lines_of(|| {
        warn!(event = "a");
        info!(event = "b");
    });
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("\"level\":\"warning\",\"event\":\"a\""));
    assert!(lines[1].contains("\"level\":\"information\",\"event\":\"b\""));
}

#[test]
fn adm_6_9_no_line_for_debug_and_trace() {
    let lines = lines_of(|| {
        debug!(event = "c");
        trace!(event = "d");
    });
    assert!(lines.is_empty(), "{lines:?}");
}

#[test]
fn adm_6_9_absent_members_left_out() {
    let mut call_line = 0;
    let line = one_line(|| {
        call_line = line!() + 1;
        info!(event = "only");
    });
    let expected = format!(
        "{{\"time\":\"2026-12-10T09:00:00.000Z\",\"level\":\"information\",\"event\":\"only\",\"place\":\"{}\"}}",
        place(file!(), call_line)
    );
    assert_eq!(line, expected);
}

#[test]
fn adm_6_9_no_line_without_valid_event() {
    let long = "a".repeat(65);
    let lines = lines_of(|| {
        info!(code = "CYX_INTERNAL");
        info!(event = "9abc");
        info!(event = long.as_str());
    });
    assert!(lines.is_empty(), "{lines:?}");
}

#[test]
fn adm_6_9_event_forms_accepted() {
    let longest = "a".repeat(64);
    let lines = lines_of(|| {
        info!(event = longest.as_str());
        info!(event = "a.b-c_D9");
    });
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains(&format!("\"event\":\"{longest}\"")));
    assert!(lines[1].contains("\"event\":\"a.b-c_D9\""));
}

#[test]
fn adm_6_9_plain_code_written() {
    let line = one_line(|| info!(event = "x", code = "CYX_INTERNAL"));
    assert!(line.contains("\"code\":\"CYX_INTERNAL\""), "{line}");
}
