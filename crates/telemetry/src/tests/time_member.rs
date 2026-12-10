//! The member `time` (ADM-6.9).

use tracing::info;

use super::lines_at;

/// The one line of `info!(event = "x")` at `nanoseconds`.
fn line_at(nanoseconds: i128) -> String {
    let lines = lines_at(nanoseconds, || info!(event = "x"));
    assert_eq!(lines.len(), 1, "{lines:?}");
    lines[0].clone()
}

#[test]
fn adm_6_9_time_left_out_outside_its_years() {
    for nanoseconds in [-1_000_000, 253_402_300_800_000_000_000] {
        let line = line_at(nanoseconds);
        assert!(line.starts_with("{\"level\":\"information\""), "{line}");
        assert!(!line.contains("\"time\""), "{line}");
    }
}

#[test]
fn adm_6_9_time_written_in_utc_with_milliseconds() {
    for (nanoseconds, time) in [
        (253_402_300_799_999_000_000, "9999-12-31T23:59:59.999Z"),
        (1_709_210_096_789_000_000, "2024-02-29T12:34:56.789Z"),
        (0, "1970-01-01T00:00:00.000Z"),
    ] {
        let line = line_at(nanoseconds);
        assert!(
            line.starts_with(&format!("{{\"time\":\"{time}\",")),
            "{line}"
        );
    }
}
