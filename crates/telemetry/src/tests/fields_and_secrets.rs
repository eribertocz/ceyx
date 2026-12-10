//! Values outside their form, fields of other names and spans never reach a line (ADM-6.9,
//! ADM-6.3).

use tracing::{error, info, info_span};

use super::{lines_of, one_line};

/// Asserts that `line` is written without `member` and without any marked value.
fn assert_left_out(line: &str, member: &str) {
    assert!(!line.contains(&format!("\"{member}\"")), "{line}");
    assert!(!line.contains("MARKED"), "{line}");
    assert!(line.contains("\"event\":\"x\""), "{line}");
}

#[test]
fn adm_6_9_adm_6_3_request_id_outside_its_form() {
    assert_left_out(
        &one_line(|| info!(event = "x", request_id = "MARKED-1")),
        "request_id",
    );
    let uppercase = "01900000-0000-7000-8000-00000000000A";
    assert_left_out(
        &one_line(|| info!(event = "x", request_id = uppercase)),
        "request_id",
    );
}

#[test]
fn adm_6_9_adm_6_3_code_outside_the_registry() {
    assert_left_out(
        &one_line(|| info!(event = "x", code = concat!("CYX", "_NOT_A_CODE"))),
        "code",
    );
    assert_left_out(&one_line(|| info!(event = "x", code = "MARKED-2")), "code");
}

#[test]
fn adm_6_9_adm_6_3_neighbor_status_outside_its_form() {
    let status = "neighbor_status";
    assert_left_out(
        &one_line(|| info!(event = "x", neighbor_status = 99u16)),
        status,
    );
    assert_left_out(
        &one_line(|| info!(event = "x", neighbor_status = 600u16)),
        status,
    );
    assert_left_out(
        &one_line(|| info!(event = "x", neighbor_status = "503")),
        status,
    );
}

#[test]
fn adm_6_9_adm_6_3_neighbor_code_outside_its_form() {
    assert_left_out(
        &one_line(|| info!(event = "x", neighbor_code = "a b")),
        "neighbor_code",
    );
    assert_left_out(
        &one_line(|| info!(event = "x", neighbor_code = ?"quoted")),
        "neighbor_code",
    );
}

#[test]
fn adm_6_3_other_fields_and_message_dropped() {
    let line = one_line(|| {
        error!(event = "x", token = "MARKED-3", password = %"MARKED-4", "message MARKED-5 {}", "MARKED-6");
    });
    for word in ["MARKED", "token", "password", "message"] {
        assert!(!line.contains(word), "{line}");
    }
}

#[test]
fn adm_6_3_span_fields_never_reach_a_line() {
    let lines = lines_of(|| {
        info_span!("span", ticket = "MARKED-7").in_scope(|| info!(event = "x"));
    });
    assert_eq!(lines.len(), 1);
    assert!(!lines[0].contains("MARKED"), "{lines:?}");
}
