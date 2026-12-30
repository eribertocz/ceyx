//! The members of the line, their order, the levels and the form of `event` (ADM-6.9).

use ceyx_clock_and_randomness::WallTime;
use tracing::{debug, error, info, trace, warn};
use uuid::Uuid;

use crate::{RecordLevel, panic_line, text_line};

use super::{lines_at, lines_of, one_line, place};

#[test]
fn rel_4_6_adm_6_9_err_6_2_full_line_in_order() {
    let mut call_line = 0;
    let lines = lines_at(1_796_893_200_123_000_000, || {
        call_line = line!() + 1;
        error!(event = "storage_read_failed", request_id = %Uuid::from_u128(0x0190_0000_0000_7000_8000_0000_0000_0001), code = "CYX_STO_UNAVAILABLE", neighbor_code = "NoSuchKey", neighbor_status = 503u16, neighbor_request_id = %Uuid::from_u128(2));
    });
    let expected = format!(
        "{{\"timestamp\":\"2026-12-10T09:00:00.123Z\",\"level\":\"error\",\"message\":\"storage_read_failed\",\"request_id\":\"01900000-0000-7000-8000-000000000001\",\"code\":\"CYX_STO_UNAVAILABLE\",\"place\":\"{}\",\"neighbor_code\":\"NoSuchKey\",\"neighbor_status\":503,\"neighbor_request_id\":\"00000000-0000-0000-0000-000000000002\"}}",
        place(file!(), call_line)
    );
    assert_eq!(lines, vec![expected]);
}

#[test]
fn rel_4_6_adm_6_9_warn_and_info_levels() {
    let lines = lines_of(|| {
        warn!(event = "a");
        info!(event = "b");
    });
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("\"level\":\"warn\",\"message\":\"a\""));
    assert!(lines[1].contains("\"level\":\"info\",\"message\":\"b\""));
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
        "{{\"timestamp\":\"2026-12-10T09:00:00.000Z\",\"level\":\"info\",\"message\":\"only\",\"place\":\"{}\"}}",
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
    assert!(lines[0].contains(&format!("\"message\":\"{longest}\"")));
    assert!(lines[1].contains("\"message\":\"a.b-c_D9\""));
}

#[test]
fn adm_6_9_plain_code_written() {
    let line = one_line(|| info!(event = "x", code = "CYX_INTERNAL"));
    assert!(line.contains("\"code\":\"CYX_INTERNAL\""), "{line}");
}

#[test]
fn adm_6_9_the_identifier_of_a_neighbor_is_a_lowercase_uuid_or_is_left_out() {
    let accepted = "01938f2a-0000-7000-8000-0000000000aa";
    let line = one_line(|| info!(event = "x", neighbor_request_id = accepted));
    let member = format!("\"neighbor_request_id\":\"{accepted}\"");
    assert!(line.contains(&member), "{line}");
    let capitals = accepted.to_uppercase();
    for refused in [capitals.as_str(), "", "marked-value"] {
        let line = one_line(|| info!(event = "x", neighbor_request_id = refused));
        assert!(!line.contains("neighbor_request_id"), "{line}");
    }
}

#[test]
fn sto_5_17_a_record_about_an_object_names_it_in_place() {
    let object = "feeds/01938f2a-0000-7000-8000-0000000000aa/000000000/000000000007";
    let line = one_line(|| warn!(event = "feed_not_followed", place = object));
    assert!(line.contains(&format!("\"place\":\"{object}\"")), "{line}");
    let mut call_line = 0;
    let line = one_line(|| {
        call_line = line!() + 1;
        warn!(event = "x", place = "two words");
    });
    let source = place(file!(), call_line);
    assert!(line.contains(&format!("\"place\":\"{source}\"")), "{line}");
}

#[test]
fn rel_4_7_the_line_of_a_text_has_three_members_and_escapes_every_character() {
    let time = WallTime::from_unix_nanoseconds(1_796_893_200_123_000_000);
    assert_eq!(
        text_line(time, RecordLevel::Info, "ok storage.proof"),
        "{\"timestamp\":\"2026-12-10T09:00:00.123Z\",\"level\":\"info\",\"message\":\"ok storage.proof\"}"
    );
    let line = text_line(time, RecordLevel::Error, "a\"b\\c\n\u{7f}\u{e9}\u{1f600}");
    assert!(line.contains("\"level\":\"error\""), "{line}");
    assert!(
        line.ends_with("\"message\":\"a\\\"b\\\\c\\u000a\\u007f\\u00e9\\ud83d\\ude00\"}"),
        "{line}"
    );
}

#[test]
fn rel_4_7_a_panic_is_one_record_with_its_source_line() {
    let time = WallTime::from_unix_nanoseconds(1_796_893_200_000_000_000);
    assert_eq!(
        panic_line(time, Some("crates\\ceyx\\src\\main.rs"), Some(7)),
        "{\"timestamp\":\"2026-12-10T09:00:00.000Z\",\"level\":\"error\",\"message\":\"panicked\",\"code\":\"CYX_INTERNAL\",\"place\":\"crates/ceyx/src/main.rs:7\"}"
    );
}
